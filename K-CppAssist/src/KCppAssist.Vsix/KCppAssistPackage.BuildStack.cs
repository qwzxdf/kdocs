using System;
using System.Collections.Generic;
using System.ComponentModel.Design;
using System.IO;
using System.Text;
using EnvDTE;
using Microsoft.VisualStudio;
using Microsoft.VisualStudio.Shell;
using Microsoft.VisualStudio.Shell.Interop;
using Microsoft.VisualStudio.TextManager.Interop;
using KCppAssist.BuildStack;
using Task = System.Threading.Tasks.Task;

namespace KCppAssist
{
    /// <summary>ビルドが終わるたびに出力を読んで、コンパイル エラーの呼び出し履歴の窓に出す。</summary>
    public sealed partial class KCppAssistPackage
    {
        internal const int CmdBuildStack = 0x0118;

        private BuildEvents buildEvents;            // 持っていないと、回収されて届かなくなる
        private CommandEvents compileEvents;
        private BuildStackView stackView;
        private List<CompileTrace.Error> stackErrors;
        private int stackRead;                      // 読んでいる途中に次のビルドが始まったら、古い結果を捨てる
        private Dictionary<string, string[]> stackLines = new Dictionary<string, string[]>(StringComparer.OrdinalIgnoreCase);

        private void RegisterBuildStackCommand(OleMenuCommandService commands)
        {
            AddCmd(commands, CmdBuildStack, () => ShowBuildStack());
        }

        private void InitBuildStack()
        {
            ThreadHelper.ThrowIfNotOnUIThread();
            try
            {
                buildEvents = _dte.Events.BuildEvents;
                buildEvents.OnBuildBegin += (scope, action) =>
                {
                    stackRead++;
                    if (stackView != null) stackView.Show(null, true);
                };
                buildEvents.OnBuildDone += (scope, action) => ReadBuildOutput();
                // パッケージの初期化が終わる前に窓を作ると、VS がこのパッケージの読み込みを待って、互いに止まる
                _ = JoinableTaskFactory.RunAsync(async () =>
                {
                    await Task.Delay(3000);
                    await JoinableTaskFactory.SwitchToMainThreadAsync(DisposalToken);
                    try { PlaceBuildStackTab(); }
                    catch (Exception ex) { Log("build stack tab failed: " + ex.Message); }
                });
            }
            catch (Exception ex) { Log("build stack init failed: " + ex.Message); }
        }

        /// <summary>
        /// 初めて使うときだけ、下の欄に自分のタブを足す(足さないと、メニューから開くまで選べない)。
        /// 足すと自分が前に出てしまうので、それまで見えていたタブを前に戻す。
        /// </summary>
        private void PlaceBuildStackTab()
        {
            ThreadHelper.ThrowIfNotOnUIThread();
            var page = (OptionsPage)GetDialogPage(typeof(OptionsPage));
            if (page.BuildStackPlaced) return;
            var shell = GetService(typeof(SVsUIShell)) as IVsUIShell;
            if (shell == null) return;
            var shown = new List<IVsWindowFrame>();
            IEnumWindowFrames all;
            if (ErrorHandler.Succeeded(shell.GetToolWindowEnum(out all)) && all != null)
            {
                var one = new IVsWindowFrame[1];
                uint got;
                while (all.Next(1, one, out got) == VSConstants.S_OK && got == 1)
                {
                    int on;
                    if (ErrorHandler.Succeeded(one[0].IsOnScreen(out on)) && on != 0) shown.Add(one[0]);
                }
            }
            var window = FindToolWindow(typeof(BuildStackWindow), 0, true);
            if (window == null || window.Frame == null) return;
            ((IVsWindowFrame)window.Frame).ShowNoActivate();
            foreach (IVsWindowFrame f in shown)
            {
                int on;
                if (ErrorHandler.Succeeded(f.IsOnScreen(out on)) && on == 0) f.ShowNoActivate();
            }
            page.BuildStackPlaced = true;
            page.SaveSettingsToStorage();
            Log("build stack tab placed");
        }

        private void ShowBuildStack()
        {
            ThreadHelper.ThrowIfNotOnUIThread();
            var window = FindToolWindow(typeof(BuildStackWindow), 0, true);
            if (window == null || window.Frame == null) return;
            ErrorHandler.ThrowOnFailure(((IVsWindowFrame)window.Frame).Show());
        }

        internal void AttachBuildStack(BuildStackView view)
        {
            stackView = view;
            view.Open = (file, line, column) => OpenAt(file, line, column);
            view.SourceLine = StackSourceLine;
            view.Show(stackErrors, false);
        }

        private void ReadBuildOutput()
        {
            int mine = ++stackRead;
            _ = JoinableTaskFactory.RunAsync(async () =>
            {
                try
                {
                    await Task.Delay(150);      // 出力の最後の行が、欄に書かれるのを待つ
                    await JoinableTaskFactory.SwitchToMainThreadAsync();
                    string text = BuildOutput();
                    if (text == null) return;
                    var watch = System.Diagnostics.Stopwatch.StartNew();
                    var cache = new Dictionary<string, string[]>(StringComparer.OrdinalIgnoreCase);
                    List<CompileTrace.Error> list = await Task.Run(() =>
                    {
                        var r = CompileTrace.Parse(text);
                        CompileTrace.Resolve(r, ReadSource);
                        foreach (var e in r)
                            foreach (var f in e.Frames)
                                if (!f.External && !cache.ContainsKey(f.File)) cache[f.File] = (ReadSource(f.File) ?? "").Split('\n');
                        return r;
                    });
                    await JoinableTaskFactory.SwitchToMainThreadAsync();
                    if (mine != stackRead) return;
                    stackErrors = list;
                    stackLines = cache;
                    if (stackView != null) stackView.Show(list, false);
                    Log("build stack: " + list.Count + " errors, " + text.Length + " chars, " + watch.ElapsedMilliseconds + " ms");
                }
                catch (Exception ex) { Log("build stack failed: " + ex); }
            });
        }

        /// <summary>「出力」の「ビルド」の欄の全文。</summary>
        private string BuildOutput()
        {
            ThreadHelper.ThrowIfNotOnUIThread();
            var want = VSConstants.OutputWindowPaneGuid.BuildOutputPane_guid;
            foreach (OutputWindowPane pane in _dte.ToolWindows.OutputWindow.OutputWindowPanes)
            {
                Guid id;
                if (!Guid.TryParse(pane.Guid, out id) || id != want) continue;
                TextDocument doc = pane.TextDocument;
                return doc.StartPoint.CreateEditPoint().GetText(doc.EndPoint);
            }
            return null;
        }

        private static string ReadSource(string path)
        {
            try
            {
                Encoding used;
                return File.Exists(path) ? RenameSync.ReadKeepingEncoding(path, out used) : null;
            }
            catch (Exception swallowed) { Safe.Ignore(swallowed); return null; }
        }

        private string StackSourceLine(string file, int line)
        {
            string[] lines;
            return stackLines.TryGetValue(file, out lines) && line > 0 && line <= lines.Length ? lines[line - 1].Trim() : null;
        }

        /// <summary>file を開いて、line 行目(1 から)の column 文字目(1 から。0 なら行の頭)へ動かす。</summary>
        private void OpenAt(string file, int line, int column)
        {
            ThreadHelper.ThrowIfNotOnUIThread();
            try
            {
                if (!File.Exists(file)) { _ = ReportAsync(L.F("{0} を開けませんでした", Path.GetFileName(file)), true); return; }
                IVsUIHierarchy hier; uint item; IVsWindowFrame frame;
                VsShellUtilities.OpenDocument(this, file, Guid.Empty, out hier, out item, out frame);
                IVsTextView view = frame == null ? null : VsShellUtilities.GetTextView(frame);
                if (view == null) return;
                IVsTextLines buffer; int count, length = 0;
                view.GetBuffer(out buffer);
                buffer.GetLineCount(out count);
                int at = Math.Max(0, Math.Min(line - 1, count - 1));
                buffer.GetLengthOfLine(at, out length);
                view.SetCaretPos(at, Math.Max(0, Math.Min(column - 1, length)));
                view.CenterLines(at, 1);
                view.SendExplicitFocus();
            }
            catch (Exception ex) { Log("open failed: " + ex.Message); }
        }
    }
}
