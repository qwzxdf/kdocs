using System;
using System.ComponentModel.Design;
using System.IO;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Media;
using KCppAssist.Vcpkg;
using Microsoft.VisualStudio.Shell;
using Microsoft.VisualStudio.Shell.Interop;
using Task = System.Threading.Tasks.Task;

namespace KCppAssist
{
    /// <summary>ツールバー「K-Cpp Git」の「コミット」と「コミットしてプッシュ」。</summary>
    public sealed partial class KCppAssistPackage
    {
        internal const int CmdGitCommit = 0x0120;
        internal const int CmdGitCommitPush = 0x0121;
        private const string DefaultCommitMessage = "Commit";

        // コマンドを受けてから終わるまで true。二重に始めないためと、ボタンを押せなくするため
        private bool _gitBusy;
        private OleMenuCommandService _gitCommands;

        private void RegisterGitCommands(OleMenuCommandService commands)
        {
            _gitCommands = commands;
            AddCmd(commands, CmdGitCommit, () => RunGitCommit(false));
            AddCmd(commands, CmdGitCommitPush, () => RunGitCommit(true));
            foreach (int id in new[] { CmdGitCommit, CmdGitCommitPush })
            {
                var cmd = commands.FindCommand(new CommandID(CmdSet, id)) as OleMenuCommand;
                if (cmd != null) cmd.BeforeQueryStatus += (s, e) => { var c = s as OleMenuCommand; if (c != null) c.Enabled = !_gitBusy; };
            }
        }

        private void SetGitBusy(bool busy)
        {
            ThreadHelper.ThrowIfNotOnUIThread();
            _gitBusy = busy;
            if (_gitCommands == null) return;
            foreach (int id in new[] { CmdGitCommit, CmdGitCommitPush })
            {
                var cmd = _gitCommands.FindCommand(new CommandID(CmdSet, id)) as OleMenuCommand;
                if (cmd != null) cmd.Enabled = !busy;
            }
            var shell = Package.GetGlobalService(typeof(SVsUIShell)) as IVsUIShell;
            if (shell != null) shell.UpdateCommandUI(0);
        }

        private void RunGitCommit(bool push)
        {
            ThreadHelper.ThrowIfNotOnUIThread();
            if (_gitBusy) return;
            SetGitBusy(true);
            _ = JoinableTaskFactory.RunAsync(async () =>
            {
                try { await GitCommitAsync(push); }
                catch (Exception ex)
                {
                    Log("git failed: " + ex);
                    await JoinableTaskFactory.SwitchToMainThreadAsync();
                    ShowGitError(L.T("git の操作に失敗しました。"), ex.Message);
                }
                finally
                {
                    await JoinableTaskFactory.SwitchToMainThreadAsync();
                    SetGitBusy(false);
                }
            });
        }

        private async Task GitCommitAsync(bool push)
        {
            await JoinableTaskFactory.SwitchToMainThreadAsync();

            // 開いているソリューション、またはフォルダー(「フォルダーを開く」でも、ここに入る)
            string dir = null, file, options;
            var solution = await GetServiceAsync(typeof(SVsSolution)) as IVsSolution;
            if (solution == null || solution.GetSolutionInfo(out dir, out file, out options) != 0 || string.IsNullOrEmpty(dir) || !Directory.Exists(dir))
            { ShowGitNotice(L.T("ソリューションもフォルダーも開いていません。")); return; }

            string git = FindGitForCommit();
            if (git == null) { ShowGitNotice(L.T("git が見つかりません。Git を入れてください。")); return; }

            try { _dte.ExecuteCommand("File.SaveAll"); }
            catch (Exception ex) { ShowGitError(L.T("開いているファイルを保存できなかったので中止しました。"), ex.Message); return; }

            GitCommit.Result failure = null;
            GitCommit.State state = await Task.Run(() => GitCommit.Read(git, dir, out failure));
            await JoinableTaskFactory.SwitchToMainThreadAsync();
            if (state == null) { ShowGitError(L.F("git のリポジトリを読めませんでした: {0}", dir), GitText(failure)); return; }

            var plan = state.Plan;
            if (plan == GitCommit.Plan.Conflict)
            { ShowGitNotice(L.F("解決していない競合が {0} 件あります。解決してからコミットしてください。", state.Changes.Conflicts)); return; }

            if (plan == GitCommit.Plan.Nothing)
            {
                if (!push) { ShowGitNotice(L.T("コミットする変更はありません。")); return; }
                int ahead = await Task.Run(() => GitCommit.Unpushed(git, state.Root));
                await JoinableTaskFactory.SwitchToMainThreadAsync();
                if (ahead == 0) { ShowGitNotice(L.T("コミットする変更もプッシュするコミットもありません。")); return; }
                if (!KDialog.Confirm("コミットしてプッシュ", L.F("コミットする変更はありません。まだプッシュしていないコミットが {0} 件あります。プッシュしますか？", ahead), state.Root, "プッシュする")) return;
                await PushAsync(git, state.Root, false);
                return;
            }

            string message = AskCommitMessage(state, plan, push);
            if (message == null) return;

            var ring = GitProgressRing.Show(L.T("コミット中..."));
            try
            {
                await GitStatusAsync(L.T("コミット中..."));
                GitCommit.Result result = null;
                bool staging = plan == GitCommit.Plan.StageAll;
                if (staging) result = await Task.Run(() => GitCommit.StageAll(git, state.Root));
                string what = L.T("ステージに失敗しました。");
                if (result == null || result.Ok)
                {
                    what = L.T("コミットに失敗しました。");
                    result = await Task.Run(() => GitCommit.Commit(git, state.Root, message));
                }
                await JoinableTaskFactory.SwitchToMainThreadAsync();
                Log("git commit exit=" + result.ExitCode + " " + result.Message);
                if (!result.Ok)
                {
                    ring?.Close();
                    await GitStatusAsync(what);
                    ShowGitError(what, GitText(result));
                    return;
                }
                if (!push) { await GitStatusAsync(L.T("コミットしました")); return; }
                if (ring != null) ring.Text = L.T("プッシュ中...");
                await PushAsync(git, state.Root, true, ring);
            }
            finally
            {
                await JoinableTaskFactory.SwitchToMainThreadAsync();
                ring?.Close();
            }
        }

        /// <summary>プッシュする。ring が null なら、ここで輪を出して閉じる。</summary>
        private async Task PushAsync(string git, string root, bool committed, GitProgressRing ring = null)
        {
            await JoinableTaskFactory.SwitchToMainThreadAsync();
            var shown = ring ?? GitProgressRing.Show(L.T("プッシュ中..."));
            try
            {
                await GitStatusAsync(L.T("プッシュ中..."));
                var result = await Task.Run(() => GitCommit.Push(git, root));
                await JoinableTaskFactory.SwitchToMainThreadAsync();
                shown?.Close();
                Log("git push exit=" + result.ExitCode + " " + result.Message);
                if (!result.Ok)
                {
                    string what = L.T(committed ? "コミットはできましたがプッシュに失敗しました。" : "プッシュに失敗しました。");
                    await GitStatusAsync(what);
                    ShowGitError(what, GitText(result));
                    return;
                }
                await GitStatusAsync(L.T(committed ? "コミットしてプッシュしました" : "プッシュしました"));
            }
            finally
            {
                await JoinableTaskFactory.SwitchToMainThreadAsync();
                if (ring == null) shown?.Close();
            }
        }

        /// <summary>コミット メッセージを聞く。何がコミットされるかも見せる。キャンセルなら null。</summary>
        private string AskCommitMessage(GitCommit.State state, GitCommit.Plan plan, bool push)
        {
            string text;
            if (plan == GitCommit.Plan.StagedOnly) text = L.F("ステージ済みの {0} 件だけをコミットします。", state.Changes.Staged);
            else if (plan == GitCommit.Plan.StageAll) text = L.F("ステージした変更がないので すべての変更 {0} 件をステージしてコミットします。", state.Changes.Total);
            else text = L.T("マージを完了するコミットをします。");
            if (push) text += "\n" + L.T("コミットのあとにプッシュします。");
            text += "\n\n" + L.F("ブランチ: {0}", state.Branch ?? L.T("(ブランチなし)")) + "\n" + state.Root;

            string initial = DefaultCommitMessage;
            while (true)
            {
                string message = KDialog.Input(push ? "コミットしてプッシュ" : "コミット", text, initial, push ? "コミットしてプッシュ" : "コミット");
                if (message == null) return null;
                if (message.Trim().Length > 0) return message.Trim();
                initial = DefaultCommitMessage;     // 空のままでは、コミットできないので聞き直す
            }
        }

        private string FindGitForCommit()
        {
            string git = VcpkgSetup.FindGit();
            if (git != null) return git;
            try
            {
                // Visual Studio に付いてくる git
                string ide = Path.GetDirectoryName(System.Diagnostics.Process.GetCurrentProcess().MainModule.FileName);
                string bundled = Path.Combine(ide, @"CommonExtensions\Microsoft\TeamFoundation\Team Explorer\Git\cmd\git.exe");
                return File.Exists(bundled) ? bundled : null;
            }
            catch (Exception swallowed) { Safe.Ignore(swallowed); return null; }
        }

        private static string GitText(GitCommit.Result result)
        {
            if (result == null) return "";
            if (!result.TimedOut) return result.Message;
            return (L.T("時間がかかりすぎたので git を止めました。") + "\n" + result.Message).Trim();
        }

        /// <summary>ステータス バーに出す。押した操作の結果なので、「メッセージを出さない」設定でも出す。</summary>
        private async Task GitStatusAsync(string message)
        {
            await JoinableTaskFactory.SwitchToMainThreadAsync();
            var bar = await GetServiceAsync(typeof(SVsStatusbar)) as IVsStatusbar;
            if (bar != null) bar.SetText("K-Cpp: " + message);
        }

        private void ShowGitNotice(string message)
        {
            ThreadHelper.ThrowIfNotOnUIThread();
            var f = KDialog.Create("コミット", null);
            f.Body.Children.Add(f.Text(message, 13, 0.85));
            f.AddButton(L.T("閉じる"), true, true, true, () => f.Window.Close());
            f.Show();
        }

        /// <summary>失敗したことと、git の出力(選んでコピーできる)を出す。</summary>
        private void ShowGitError(string message, string output)
        {
            ThreadHelper.ThrowIfNotOnUIThread();
            Log("FAIL " + message + " " + output);
            var f = KDialog.Create("git のエラー", null, 620);
            f.Body.Children.Add(f.Text(message, 13, 0.9));
            if (!string.IsNullOrEmpty(output))
            {
                f.Body.Children.Add(new TextBox
                {
                    Text = output,
                    IsReadOnly = true,
                    Style = (Style)f.Res["KText"],
                    FontFamily = new FontFamily("Cascadia Mono, Consolas"),
                    FontSize = 12,
                    TextWrapping = TextWrapping.Wrap,
                    MaxHeight = 320,
                    VerticalScrollBarVisibility = ScrollBarVisibility.Auto,
                    Margin = new Thickness(0, 12, 0, 0),
                });
            }
            f.AddButton(L.T("閉じる"), true, true, true, () => f.Window.Close());
            f.Show();
        }
    }
}
