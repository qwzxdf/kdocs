using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.Text;
using System.Threading;

namespace KCppAssist
{
    /// <summary>
    /// ツールバーの「コミット」「コミットしてプッシュ」が使う git の操作。VS に依存しない(単体テストは tests\GitTests.cs)。
    /// どのメソッドも、git が終わるまで戻らないので、UI スレッドの外で呼ぶ。
    /// </summary>
    internal static class GitCommit
    {
        internal sealed class Result
        {
            public int ExitCode = -1;
            public string Output = "";
            public string Error = "";
            public bool TimedOut;

            public bool Ok { get { return !TimedOut && ExitCode == 0; } }

            /// <summary>画面に出す、git の出力(エラーを先に)。</summary>
            public string Message
            {
                get
                {
                    var parts = new List<string>();
                    if (Error.Trim().Length > 0) parts.Add(Error.Trim());
                    if (Output.Trim().Length > 0) parts.Add(Output.Trim());
                    return string.Join("\n", parts).Replace("\r\n", "\n");
                }
            }
        }

        internal sealed class Changes
        {
            /// <summary>ステージ済みのファイルの数。</summary>
            public int Staged;
            /// <summary>変更のあるファイルの数(ステージ済み・未ステージ・追跡していないファイルを合わせて、1 ファイルは 1)。</summary>
            public int Total;
            /// <summary>解決していない競合の数。</summary>
            public int Conflicts;
        }

        internal enum Plan { Conflict, Nothing, StagedOnly, StageAll, Merge }

        internal sealed class State
        {
            public string Root;
            public string Branch;       // ブランチにいないときは null
            public bool Merging;
            public Changes Changes;

            public Plan Plan { get { return Decide(Changes, Merging); } }
        }

        internal const int QuickTimeout = 60 * 1000;
        internal const int CommitTimeout = 3 * 60 * 1000;
        internal const int PushTimeout = 5 * 60 * 1000;    // 認証の画面で、人が操作する時間を含む

        internal static Plan Decide(Changes c, bool merging)
        {
            if (c.Conflicts > 0) return Plan.Conflict;
            if (c.Staged > 0) return Plan.StagedOnly;
            if (c.Total > 0) return Plan.StageAll;
            return merging ? Plan.Merge : Plan.Nothing;
        }

        /// <summary>「git status --porcelain=v1 -z」の出力を数える。</summary>
        internal static Changes ParseStatus(string porcelainZ)
        {
            var c = new Changes();
            var items = (porcelainZ ?? "").Split('\0');
            for (int i = 0; i < items.Length; i++)
            {
                string e = items[i];
                if (e.Length < 4 || e[2] != ' ') continue;
                char x = e[0], y = e[1];
                if (x == '!') continue;
                // 名前の変更とコピーは、元の名前が次の項目に来る
                if (x == 'R' || x == 'C' || y == 'R' || y == 'C') i++;
                c.Total++;
                if (x == 'U' || y == 'U' || (x == 'A' && y == 'A') || (x == 'D' && y == 'D')) c.Conflicts++;
                else if (x != ' ' && x != '?') c.Staged++;
            }
            return c;
        }

        /// <summary>
        /// git を 1 回動かす。端末での入力は求めさせず(資格情報マネージャーの画面は出る)、時間がかかりすぎたら子プロセスごと止める。
        /// </summary>
        internal static Result Run(string git, string workDir, string arguments, int timeoutMs)
        {
            var r = new Result();
            var psi = new ProcessStartInfo(git, "-c core.quotepath=false -c color.ui=false " + arguments)
            {
                WorkingDirectory = workDir,
                UseShellExecute = false,
                CreateNoWindow = true,
                RedirectStandardInput = true,
                RedirectStandardOutput = true,
                RedirectStandardError = true,
                StandardOutputEncoding = Encoding.UTF8,
                StandardErrorEncoding = Encoding.UTF8,
            };
            psi.EnvironmentVariables["GIT_TERMINAL_PROMPT"] = "0";
            try
            {
                using (var p = new Process { StartInfo = psi })
                {
                    p.Start();
                    p.StandardInput.Close();
                    var output = new StringBuilder();
                    var error = new StringBuilder();
                    var t1 = Drain(p.StandardOutput, output);
                    var t2 = Drain(p.StandardError, error);
                    if (!p.WaitForExit(timeoutMs))
                    {
                        r.TimedOut = true;
                        KillTree(p);
                        p.WaitForExit(5000);
                    }
                    else r.ExitCode = p.ExitCode;
                    // git が残したプロセス(資格情報のキャッシュなど)が出力を開いたままでも、ここで止まらないようにする
                    t1.Join(3000);
                    t2.Join(3000);
                    lock (output) r.Output = output.ToString();
                    lock (error) r.Error = error.ToString();
                }
            }
            catch (Exception ex) { r.ExitCode = -1; r.Error = ex.Message; }
            return r;
        }

        private static Thread Drain(StreamReader reader, StringBuilder into)
        {
            var t = new Thread(() =>
            {
                try
                {
                    var buffer = new char[4096];
                    int n;
                    while ((n = reader.Read(buffer, 0, buffer.Length)) > 0)
                        lock (into) into.Append(buffer, 0, n);
                }
                catch (Exception swallowed) { Safe.Ignore(swallowed); }
            }) { IsBackground = true };
            t.Start();
            return t;
        }

        private static void KillTree(Process p)
        {
            try
            {
                var psi = new ProcessStartInfo("taskkill", "/PID " + p.Id + " /T /F") { CreateNoWindow = true, UseShellExecute = false };
                using (var k = Process.Start(psi)) k.WaitForExit(5000);
                if (!p.HasExited) p.Kill();
            }
            catch (Exception swallowed) { Safe.Ignore(swallowed); }
        }

        /// <summary>dir を含むリポジトリの状態を読む。読めなければ null で、failure に git の結果が入る。</summary>
        internal static State Read(string git, string dir, out Result failure)
        {
            failure = null;
            var top = Run(git, dir, "rev-parse --show-toplevel", QuickTimeout);
            if (!top.Ok) { failure = top; return null; }
            string root = Path.GetFullPath(top.Output.Trim());

            var status = Run(git, root, "status --porcelain=v1 -z --untracked-files=all", QuickTimeout);
            if (!status.Ok) { failure = status; return null; }

            var branch = Run(git, root, "symbolic-ref --short -q HEAD", QuickTimeout);
            return new State
            {
                Root = root,
                Branch = branch.Ok ? branch.Output.Trim() : null,
                Merging = Run(git, root, "rev-parse -q --verify MERGE_HEAD", QuickTimeout).Ok,
                Changes = ParseStatus(status.Output),
            };
        }

        internal static Result StageAll(string git, string root)
        {
            return Run(git, root, "add -A", CommitTimeout);
        }

        internal static Result Commit(string git, string root, string message)
        {
            // 引数の引用符や文字コードに左右されないように、メッセージはファイル(UTF-8、BOM なし)で渡す
            string file = Path.Combine(Path.GetTempPath(), "kcpp-commit-" + Guid.NewGuid().ToString("N") + ".txt");
            try
            {
                File.WriteAllText(file, message, new UTF8Encoding(false));
                return Run(git, root, "commit -F \"" + file + "\"", CommitTimeout);
            }
            catch (Exception ex) { return new Result { Error = ex.Message }; }
            finally
            {
                try { File.Delete(file); } catch (Exception swallowed) { Safe.Ignore(swallowed); }
            }
        }

        /// <summary>まだプッシュしていないコミットの数。上流がなければ、どのリモートにもないコミットを数える。分からなければ 0。</summary>
        internal static int Unpushed(string git, string root)
        {
            var r = Run(git, root, "rev-list --count @{u}..HEAD", QuickTimeout);
            if (!r.Ok) r = Run(git, root, "rev-list --count HEAD --not --remotes", QuickTimeout);
            int n;
            return r.Ok && int.TryParse(r.Output.Trim(), out n) ? n : 0;
        }

        /// <summary>普通の push だけをする(--force も pull もしない)。</summary>
        internal static Result Push(string git, string root)
        {
            return Run(git, root, "push", PushTimeout);
        }
    }
}
