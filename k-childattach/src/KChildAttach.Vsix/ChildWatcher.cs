using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Linq;
using System.Text.RegularExpressions;
using System.Threading;
using System.Threading.Tasks;

namespace KChildAttach
{
    /// <summary>オプションの値を、別のスレッドから読めるように写したもの。</summary>
    internal sealed class Settings
    {
        public bool Enabled = true;
        public bool AttachManaged;
        public bool Suspend = true;
        public bool Log = true;
        public int PollMs = 15;
        public Regex[] Include = Compile("*");
        public Regex[] Exclude = new Regex[0];

        public static Settings From(OptionsPage p)
        {
            return new Settings
            {
                Enabled = p.Enabled,
                AttachManaged = p.AttachManaged,
                Suspend = p.SuspendUntilAttached,
                Log = p.Log,
                PollMs = Math.Max(5, Math.Min(1000, p.PollIntervalMs)),
                Include = Compile(string.IsNullOrWhiteSpace(p.IncludeNames) ? "*" : p.IncludeNames),
                Exclude = Compile(p.ExcludeNames),
            };
        }

        /// <summary>「A*.exe;B.exe」の形の文字列を、正規表現の配列にする(大文字小文字は区別しない)。</summary>
        private static Regex[] Compile(string list)
        {
            return (list ?? "").Split(new[] { ';', ',', '\r', '\n' }, StringSplitOptions.RemoveEmptyEntries)
                .Select(s => s.Trim())
                .Where(s => s.Length > 0)
                .Select(s => new Regex("^" + Regex.Escape(s).Replace("\\*", ".*").Replace("\\?", ".") + "$",
                    RegexOptions.IgnoreCase | RegexOptions.CultureInvariant))
                .ToArray();
        }

        public bool Matches(string exeName)
        {
            return Include.Any(r => r.IsMatch(exeName)) && !Exclude.Any(r => r.IsMatch(exeName));
        }
    }

    /// <summary>
    /// デバッグ中に、デバッグ対象の子孫のプロセスを見つけて、デバッガーをアタッチする。
    /// プロセスの一覧を短い間隔で調べ、親が「デバッグ中のプロセス」か「すでに見つけた子孫」のものを、新しい子プロセスとみなす。
    /// </summary>
    internal sealed class ChildWatcher
    {
        private readonly KChildAttachPackage _pkg;
        private CancellationTokenSource _cts;

        public ChildWatcher(KChildAttachPackage pkg) { _pkg = pkg; }

        public void Start()
        {
            if (_cts != null) return;
            _cts = new CancellationTokenSource();
            var token = _cts.Token;
            _pkg.Log("デバッグの開始を検知。子プロセスの監視を始めます。");
            Task.Run(() => Loop(token));
        }

        public void Stop()
        {
            if (_cts == null) return;
            _cts.Cancel();
            _cts = null;
            _pkg.Log("デバッグの終了を検知。監視を止めました。");
        }

        private async Task Loop(CancellationToken ct)
        {
            var tracked = new Dictionary<int, long>();   // 見つけた子孫(とデバッグ中のプロセス) → 作成時刻
            var sw = Stopwatch.StartNew();
            long lastSeed = long.MinValue;
            var st = new Settings();

            while (!ct.IsCancellationRequested)
            {
                try
                {
                    // デバッグ中のプロセスの一覧と設定を、UI スレッドから読む。
                    // 子孫がまだ 1 つも見つかっていない(デバッグ対象の起動直後)間は、速く読み直す
                    long every = tracked.Count == 0 ? 100 : 1000;
                    if (lastSeed == long.MinValue || sw.ElapsedMilliseconds - lastSeed >= every)
                    {
                        lastSeed = sw.ElapsedMilliseconds;
                        var seed = await _pkg.SeedAsync();
                        if (seed != null)
                        {
                            st = seed.Settings;
                            foreach (int pid in seed.Pids)
                            {
                                if (!tracked.ContainsKey(pid)) tracked[pid] = Native.GetCreationTime(pid);
                            }
                        }
                    }

                    if (st.Enabled && tracked.Count > 0) await ScanAsync(tracked, st);
                }
                catch (OperationCanceledException) { break; }
                catch (Exception ex) { _pkg.Log("エラー: " + ex.Message); }

                try { await Task.Delay(st.PollMs, ct); }
                catch (OperationCanceledException) { break; }
            }
        }

        private async Task ScanAsync(Dictionary<int, long> tracked, Settings st)
        {
            var snap = Native.Snapshot();
            var alive = new HashSet<int>(snap.Select(e => e.Pid));
            foreach (int pid in tracked.Keys.Where(p => !alive.Contains(p)).ToList()) tracked.Remove(pid);

            // 子の子も、同じ一覧から見つける(親が先に見つかると、同じ周回で子も拾える)
            var found = new List<Native.Entry>();
            bool changed;
            do
            {
                changed = false;
                foreach (var e in snap)
                {
                    long parentTime;
                    if (e.Pid == e.ParentPid || tracked.ContainsKey(e.Pid) || !tracked.TryGetValue(e.ParentPid, out parentTime)) continue;
                    long time = Native.GetCreationTime(e.Pid);
                    if (time != 0 && parentTime != 0 && time < parentTime) continue;   // 親の PID が使い回されたもの
                    tracked[e.Pid] = time;
                    changed = true;
                    if (st.Matches(e.Name)) found.Add(e);
                }
            } while (changed);

            if (found.Count > 0) await AttachAllAsync(found, st);
        }

        private async Task AttachAllAsync(List<Native.Entry> found, Settings st)
        {
            // 先に全部を止めてから、1 つずつアタッチする(アタッチを待つあいだに、子が先へ進まないように)
            var targets = new List<Tuple<Native.Entry, string, bool, IntPtr>>();
            try
            {
                foreach (var e in found)
                {
                    string path = Native.GetImagePath(e.Pid);
                    bool managed = path != null && Native.IsManaged(path);
                    if (managed && !st.AttachManaged)
                    {
                        _pkg.Log(e.Name + " (PID " + e.Pid + "): .NET のプロセスなので、アタッチしません。");
                        continue;
                    }
                    IntPtr h = st.Suspend ? Native.Suspend(e.Pid) : IntPtr.Zero;
                    _pkg.Log("子プロセスを検知: " + e.Name + " (PID " + e.Pid + ", 親 " + e.ParentPid + ")" +
                             (st.Suspend && h == IntPtr.Zero ? "  ※一時停止できませんでした(権限が足りない可能性)" : ""));
                    targets.Add(Tuple.Create(e, path, managed, h));
                }

                foreach (var t in targets)
                {
                    string err = await _pkg.AttachAsync(t.Item1.Pid, t.Item3);
                    _pkg.Log(err == null
                        ? "アタッチしました: " + t.Item1.Name + " (PID " + t.Item1.Pid + ")"
                        : "アタッチに失敗: " + t.Item1.Name + " (PID " + t.Item1.Pid + ") " + err);
                }
            }
            finally
            {
                foreach (var t in targets) Native.Resume(t.Item4);
            }
        }
    }
}
