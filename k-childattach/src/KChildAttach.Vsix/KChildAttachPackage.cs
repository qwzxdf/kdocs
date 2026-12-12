using System;
using System.Collections.Generic;
using System.ComponentModel.Design;
using System.Runtime.InteropServices;
using System.Threading;
using EnvDTE;
using EnvDTE80;
using Microsoft.VisualStudio;
using Microsoft.VisualStudio.Shell;
using Microsoft.VisualStudio.Shell.Interop;
using Task = System.Threading.Tasks.Task;

namespace KChildAttach
{
    /// <summary>
    /// デバッグ中のプロセスが起動した子プロセス(たとえば C# から起動した C++ の exe)に、自動でデバッガーをアタッチする。
    /// デバッグの開始・終了は IVsDebuggerEvents で知り、子プロセスの検出は ChildWatcher が行う。
    /// </summary>
    [PackageRegistration(UseManagedResourcesOnly = true, AllowsBackgroundLoading = true)]
    [InstalledProductRegistration("K-ChildAttach", "デバッグ中のプロセスが起動した子プロセスに、自動でアタッチする", "0.1.1")]
    [ProvideMenuResource("Menus.ctmenu", 1)]
    [ProvideOptionPage(typeof(OptionsPage), "K-ChildAttach", "全般", 0, 0, true)]
    [ProvideAutoLoad(VSConstants.UICONTEXT.SolutionExists_string, PackageAutoLoadFlags.BackgroundLoad)]
    [ProvideAutoLoad(VSConstants.UICONTEXT.NoSolution_string, PackageAutoLoadFlags.BackgroundLoad)]
    [Guid(PackageGuid)]
    public sealed class KChildAttachPackage : AsyncPackage, IVsDebuggerEvents
    {
        public const string PackageGuid = "54f4a3b2-d92b-4aa1-bef4-4f4dded41bdd";
        private const string CmdSetGuid = "59638230-4fe7-4e8b-9daa-d6dbb798954f";
        private const int CmdToggle = 0x0100;
        private const int CmdSettings = 0x0101;
        private static readonly Guid PaneGuid = new Guid("6c0b8d3e-2a54-4f7b-9c1e-5d7a3b9e0f21");

        private DTE2 _dte;
        private IVsDebugger _debugger;
        private uint _cookie;
        private IVsOutputWindowPane _pane;
        private ChildWatcher _watcher;
        private volatile bool _logOn = true;

        protected override async Task InitializeAsync(CancellationToken cancellationToken, IProgress<ServiceProgressData> progress)
        {
            await JoinableTaskFactory.SwitchToMainThreadAsync(cancellationToken);

            _dte = (DTE2)await GetServiceAsync(typeof(DTE));
            _watcher = new ChildWatcher(this);

            var output = await GetServiceAsync(typeof(SVsOutputWindow)) as IVsOutputWindow;
            if (output != null)
            {
                Guid g = PaneGuid;
                output.CreatePane(ref g, "K-ChildAttach", 1, 0);
                output.GetPane(ref g, out _pane);
            }

            var commands = await GetServiceAsync(typeof(IMenuCommandService)) as OleMenuCommandService;
            if (commands != null)
            {
                var set = new Guid(CmdSetGuid);
                var toggle = new OleMenuCommand((s, e) =>
                {
                    ThreadHelper.ThrowIfNotOnUIThread();
                    var page = (OptionsPage)GetDialogPage(typeof(OptionsPage));
                    page.Enabled = !page.Enabled;
                    page.SaveSettingsToStorage();
                    Log(page.Enabled ? "子プロセスへの自動アタッチを、オンにしました。" : "子プロセスへの自動アタッチを、オフにしました。");
                }, new CommandID(set, CmdToggle));
                toggle.BeforeQueryStatus += (s, e) =>
                {
                    ThreadHelper.ThrowIfNotOnUIThread();
                    var c = (OleMenuCommand)s;
                    c.Checked = ((OptionsPage)GetDialogPage(typeof(OptionsPage))).Enabled;
                };
                commands.AddCommand(toggle);

                commands.AddCommand(new MenuCommand((s, e) =>
                {
                    ThreadHelper.ThrowIfNotOnUIThread();
                    ShowOptionPage(typeof(OptionsPage));
                }, new CommandID(set, CmdSettings)));
            }

            _debugger = await GetServiceAsync(typeof(SVsShellDebugger)) as IVsDebugger;
            if (_debugger != null) _debugger.AdviseDebuggerEvents(this, out _cookie);
        }

        protected override void Dispose(bool disposing)
        {
            if (disposing)
            {
                ThreadHelper.ThrowIfNotOnUIThread();
                if (_watcher != null) _watcher.Stop();
                if (_debugger != null && _cookie != 0) _debugger.UnadviseDebuggerEvents(_cookie);
            }
            base.Dispose(disposing);
        }

        /// <summary>デバッグの状態が変わった。実行中・中断中は監視し、デザイン モード(デバッグしていない)に戻ったら止める。</summary>
        public int OnModeChange(DBGMODE mode)
        {
            DBGMODE m = mode & ~DBGMODE.DBGMODE_EncMask;
            if (m == DBGMODE.DBGMODE_Run || m == DBGMODE.DBGMODE_Break) _watcher.Start();
            else if (m == DBGMODE.DBGMODE_Design) _watcher.Stop();
            return VSConstants.S_OK;
        }

        internal sealed class SeedResult
        {
            public Settings Settings;
            public List<int> Pids = new List<int>();
        }

        /// <summary>UI スレッドで、設定と、いまデバッグ中のプロセスの PID を読む。</summary>
        internal async System.Threading.Tasks.Task<SeedResult> SeedAsync()
        {
            await JoinableTaskFactory.SwitchToMainThreadAsync();
            try
            {
                var r = new SeedResult { Settings = Settings.From((OptionsPage)GetDialogPage(typeof(OptionsPage))) };
                _logOn = r.Settings.Log;
                foreach (EnvDTE.Process p in _dte.Debugger.DebuggedProcesses) r.Pids.Add(p.ProcessID);
                return r;
            }
            catch (Exception ex)
            {
                // 状態の切り替わり中など、DTE が答えられないとき。次の周回でやり直す
                Log("デバッグ中のプロセスを読めませんでした: " + ex.Message);
                return null;
            }
        }

        /// <summary>指定した PID のプロセスにアタッチする。成功したら null、失敗したら理由の文字列。</summary>
        internal async System.Threading.Tasks.Task<string> AttachAsync(int pid, bool managed)
        {
            await JoinableTaskFactory.SwitchToMainThreadAsync();
            try
            {
                foreach (EnvDTE.Process p in _dte.Debugger.LocalProcesses)
                {
                    if (p.ProcessID != pid) continue;
                    // ネイティブは「Native」だけを指定する(自動選択だと、親と同じ .NET のデバッガーを選ぶことがある)。
                    // .NET のプロセスは、VS に自動で選ばせる
                    if (managed) { p.Attach(); return null; }

                    // エンジン名は VS の表示言語で変わることがある(日本語版は「ネイティブ」)。
                    // "Native" が「値が有効な範囲にありません」で失敗したので、名前を順に試し、最後は VS の自動選択にする
                    var errors = new List<string>();
                    foreach (string engine in new[] { "Native", "ネイティブ", "Native Code" })
                    {
                        try { ((EnvDTE80.Process2)p).Attach2(new object[] { engine }); Log("エンジン「" + engine + "」でアタッチしました。"); return null; }
                        catch (Exception ex) { errors.Add(engine + ": " + ex.Message); }
                    }
                    try { p.Attach(); Log("エンジンを自動選択してアタッチしました。(" + string.Join(" / ", errors) + ")"); return null; }
                    catch (Exception ex) { errors.Add("自動選択: " + ex.Message); }
                    return string.Join(" / ", errors);
                }
                return "プロセスの一覧に見つかりません(すでに終了した可能性)";
            }
            catch (Exception ex) { return ex.Message; }
        }

        internal void Log(string text)
        {
            if (!_logOn) return;
            var pane = _pane;
            if (pane != null) pane.OutputStringThreadSafe("[" + DateTime.Now.ToString("HH:mm:ss.fff") + "] " + text + "\r\n");
        }
    }
}
