using System;
using System.Collections.Generic;
using System.ComponentModel.Design;
using System.IO;
using System.Linq;
using System.Text;
using System.Text.RegularExpressions;
using System.Windows;
using EnvDTE;
using Microsoft.VisualStudio.ComponentModelHost;
using Microsoft.VisualStudio.Editor;
using Microsoft.VisualStudio.Shell;
using Microsoft.VisualStudio.Text;
using Microsoft.VisualStudio.Text.Editor;
using Microsoft.VisualStudio.Text.Operations;
using Microsoft.VisualStudio.TextManager.Interop;
using Task = System.Threading.Tasks.Task;

namespace KCppAssist
{
    /// <summary>
    /// #include の整理(プロジェクト全体・いまのファイル)、使っていない #include の削除、#include を前方宣言にする。
    /// 計算は IncludeTidy と ForwardDecl。ここは、ファイルの集め方と読み書き(VS とのつなぎ)。
    /// </summary>
    public sealed partial class KCppAssistPackage
    {
        internal const int CmdTidyProject = 0x010A;
        internal const int CmdUnusedProject = 0x010B;
        internal const int CmdForward = 0x010C;
        internal const int CmdTidyFile = 0x010D;

        private static readonly string[] CodeExt = { ".h", ".hpp", ".hh", ".hxx", ".cpp", ".cc", ".cxx", ".c++" };

        private void RegisterTidyCommands(OleMenuCommandService commands)
        {
            AddCmd(commands, CmdTidyProject, () => RunTidy(false, false));
            AddCmd(commands, CmdUnusedProject, () => RunTidy(true, false));
            AddCmd(commands, CmdForward, () => RunForward());
            AddCmd(commands, CmdTidyFile, () => RunTidy(false, true));
        }

        // ---- ファイルの読み書き(エンコードと BOM を保つ) ----

        private sealed class SourceFile
        {
            public string Path;
            public string Text;
            public Encoding Encoding;
            public ITextBuffer Buffer;      // エディターで開いているときは、こちらを書き換える
        }

        /// <summary>
        /// ファイルを読む。開いている文書は、エディターの文字(保存前の編集を含む)。開いているのに文字を取れない文書は null(触らない)。
        /// 閉じているファイルは、文字コードを保って読む(RenameSync.ReadKeepingEncoding)。
        /// </summary>
        private static SourceFile ReadSource(string path, Microsoft.VisualStudio.Editor.IVsEditorAdaptersFactoryService adapters)
        {
            ThreadHelper.ThrowIfNotOnUIThread();
            ITextBuffer buf;
            if (SymbolService.FindOpen(path, adapters, out buf))
                return buf == null ? null : new SourceFile { Path = path, Text = buf.CurrentSnapshot.GetText(), Buffer = buf };
            try
            {
                Encoding enc;
                string text = RenameSync.ReadKeepingEncoding(path, out enc);
                return new SourceFile { Path = path, Text = text, Encoding = enc };
            }
            catch (Exception) { return null; }
        }

        private static bool WriteSource(SourceFile f, string newText, ITextUndoHistoryRegistry undo, string description)
        {
            ThreadHelper.ThrowIfNotOnUIThread();
            if (f.Buffer != null)
            {
                SyncService.ApplyEdits(f.Buffer, SyncService.Diff(f.Buffer.CurrentSnapshot.GetText(), newText), undo, description);
                return true;
            }
            try
            {
                RenameSync.WriteKeepingEncoding(f.Path, newText, f.Encoding);
                return true;
            }
            catch (Exception ex) { Log("write failed: " + f.Path + " " + ex.Message); return false; }
        }

        // ---- 対象のファイルを集める ----

        private static IEnumerable<string> ProjectFiles(DTE dte, bool wholeSolution)
        {
            ThreadHelper.ThrowIfNotOnUIThread();
            var projects = new List<Project>();
            if (!wholeSolution)
            {
                try
                {
                    foreach (SelectedItem si in dte.SelectedItems)
                    {
                        if (si.Project != null) projects.Add(si.Project);
                        else if (si.ProjectItem != null && si.ProjectItem.ContainingProject != null) projects.Add(si.ProjectItem.ContainingProject);
                    }
                }
                catch (Exception swallowed) { Safe.Ignore(swallowed); }
            }
            if (projects.Count == 0 && dte.Solution != null) foreach (Project p in dte.Solution.Projects) projects.Add(p);

            var seen = new HashSet<string>(StringComparer.OrdinalIgnoreCase);
            foreach (var p in projects) foreach (string f in Walk(p, seen)) yield return f;
        }

        private static IEnumerable<string> Walk(Project p, HashSet<string> seen)
        {
            ThreadHelper.ThrowIfNotOnUIThread();
            ProjectItems items = null;
            try { items = p.ProjectItems; } catch (Exception swallowed) { Safe.Ignore(swallowed); }
            if (items == null) yield break;
            // ソリューション フォルダーの中のプロジェクトも辿る
            foreach (string f in Walk(items, seen)) yield return f;
        }

        private static IEnumerable<string> Walk(ProjectItems items, HashSet<string> seen)
        {
            ThreadHelper.ThrowIfNotOnUIThread();
            if (items == null) yield break;
            foreach (ProjectItem it in items)
            {
                string file = null;
                try { if (it.FileCount > 0) file = it.FileNames[1]; } catch (Exception swallowed) { Safe.Ignore(swallowed); }
                if (!string.IsNullOrEmpty(file) && File.Exists(file) && CodeExt.Contains(Path.GetExtension(file).ToLowerInvariant()) && seen.Add(file)) yield return file;
                ProjectItems sub = null;
                try { sub = it.ProjectItems; } catch (Exception swallowed) { Safe.Ignore(swallowed); }
                if (sub != null) foreach (string f in Walk(sub, seen)) yield return f;
                Project subProject = null;
                try { subProject = it.SubProject; } catch (Exception swallowed) { Safe.Ignore(swallowed); }
                if (subProject != null) foreach (string f in Walk(subProject, seen)) yield return f;
            }
        }

        // ---- include の整理・使っていない include ----

        internal void RunTidy(bool unused, bool currentFileOnly)
        {
            _ = JoinableTaskFactory.RunAsync(async () =>
            {
                try { await RunTidyAsync(unused, currentFileOnly); }
                catch (Exception ex) { await ReportAsync(L.F("例外: {0}", ex.Message), true); Log(ex.ToString()); }
            });
        }

        private async Task RunTidyAsync(bool unused, bool currentFileOnly)
        {
            await JoinableTaskFactory.SwitchToMainThreadAsync();
            var model = (IComponentModel)await GetServiceAsync(typeof(SComponentModel));
            var adapters = model.GetService<IVsEditorAdaptersFactoryService>();
            var undo = model.GetService<ITextUndoHistoryRegistry>();
            var dte = (DTE)await GetServiceAsync(typeof(DTE));
            var opt = SyncService.Options;

            List<string> files;
            if (currentFileOnly)
            {
                string cur = dte.ActiveDocument != null ? dte.ActiveDocument.FullName : null;
                if (cur == null || !CodeExt.Contains(Path.GetExtension(cur).ToLowerInvariant())) { await ReportAsync(L.T("C++ のファイルを開いてから実行してください"), true); return; }
                files = new List<string> { cur };
            }
            else files = ProjectFiles(dte, false).ToList();
            if (files.Count == 0) { await ReportAsync(L.T("対象のファイルが見つかりません (プロジェクトを右クリックして実行してください)"), true); return; }

            bool headersToo = opt != null && opt.RemoveUnusedInHeaders;
            var provider = new ProvidedCache(opt);
            var changes = new List<Tuple<SourceFile, string, string>>();   // (ファイル, 新しい文字, 説明)
            int skipped = 0;
            var details = new List<string>();
            foreach (string path in files)
            {
                var src = ReadSource(path, adapters);
                if (src == null) { skipped++; Log("tidy: skipped (read/encoding) " + path); continue; }
                string eol = CppText.Eol(src.Text);
                bool header = IncludeService.IsHeader(path);
                string stem = header ? null : Path.GetFileNameWithoutExtension(path);
                string text = src.Text;
                string root = IncludeService.RootFor(path);

                if (unused)
                {
                    if (header && !headersToo) continue;
                    var list = IncludeTidy.Unused(text, stem, it => provider.For(it, path, root), IncludeService.ProjectHeaders(path, root, IncludeService.SkipDirs(opt)));
                    if (list.Count == 0) continue;
                    text = IncludeTidy.Remove(text, list);
                    foreach (var it in list) details.Add(Path.GetFileName(path) + ": " + it.Token);
                }
                else
                {
                    string organized = IncludeTidy.Organize(text, stem, eol, IncludeService.ProjectHeaders(path, root, IncludeService.SkipDirs(opt)));
                    if (organized == null) continue;
                    text = organized;
                }
                if (text != src.Text) changes.Add(Tuple.Create(src, text, Path.GetFileName(path)));
            }

            if (changes.Count == 0)
            {
                await ReportAsync(L.F("{0} ({1} ファイル{2})", (unused ? L.T("使っていない #include は、見つかりませんでした") : L.T("#include は、すでに整っています")), files.Count, (skipped > 0 ? L.T("、読めなかったもの ") + skipped : "")), false);
                return;
            }

            if (!unused && !currentFileOnly)
            {
                // プロジェクト全体の整理は、閉じているファイルも保存するので、Ctrl+Z で戻せない。先に聞く
                string names = string.Join("\n", changes.Take(20).Select(c => c.Item3)) + (changes.Count > 20 ? L.F("\n… ほか {0} 個", changes.Count - 20) : "");
                if (!KDialog.Confirm("#include を整理する", L.F("次の {0} 個のファイルの #include を並べ替えます。開いていないファイルは、そのまま保存します (Ctrl+Z では戻せません)。", changes.Count), names, "並べ替える"))
                { await ReportAsync(L.T("やめました"), false); return; }
            }

            if (unused)
            {
                string preview = string.Join("\n", details.Take(25)) + (details.Count > 25 ? L.F("\n… ほか {0} 件", details.Count - 25) : "");
                if (!KDialog.Confirm("使っていない #include を消す", L.F("次の {0} 件の #include を消します。名前の使われ方から調べているので、マクロや、他のヘッダー経由の使い方は見ていません。消したあと、ビルドして確かめてください。", details.Count), preview, "消す"))
                { await ReportAsync(L.T("やめました"), false); return; }
            }

            int written = 0;
            foreach (var c in changes)
                if (WriteSource(c.Item1, c.Item2, undo, unused ? L.T("K-Cpp: 使っていない #include を消す") : L.T("K-Cpp: #include を整理"))) written++;
            Log("tidy: " + (unused ? "unused" : "organize") + " files=" + files.Count + " changed=" + written + " skipped=" + skipped);
            await ReportAsync(L.F("{0} ({1} / {2} ファイル{3})。エディターで開いていないファイルは、保存済みです", (unused ? L.T("使っていない #include を ") + details.Count + L.T(" 件消しました") : L.T("#include を整理しました")), written, files.Count, (skipped > 0 ? L.T("、読めなかったもの ") + skipped : "")), false);
        }

        /// <summary>#include 先のヘッダーが(間接に include するものも含めて)定義している名前。結果は、1 回の実行の間だけ覚える。</summary>
        internal sealed class ProvidedCache
        {
            private readonly OptionsPage opt;

            public ProvidedCache(OptionsPage opt) { this.opt = opt; }

            public static string Resolve(IncludeTidy.Item it, string curPath, string root)
            {
                string rel = it.Path.Replace('/', Path.DirectorySeparatorChar);
                var dirs = new List<string>();
                if (!it.Angle) dirs.Add(Path.GetDirectoryName(curPath));
                if (!string.IsNullOrEmpty(root)) dirs.Add(root);
                dirs.AddRange(IncludeService.Index.IncludeRoots());
                dirs.AddRange(RenameService.ProjectIncludeDirs(curPath));      // .vcxproj の「追加のインクルード ディレクトリ」
                foreach (string d in dirs)
                {
                    try { string full = Path.GetFullPath(Path.Combine(d, rel)); if (File.Exists(full)) return full; } catch (Exception swallowed) { Safe.Ignore(swallowed); }
                }
                return null;
            }

            public ISet<string> For(IncludeTidy.Item it, string curPath, string root)
            {
                string file = Resolve(it, curPath, root);
                if (file == null)
                {
                    return it.Angle ? StdHeaders.NamesFor(it.Token.ToLowerInvariant()) : null;     // 読めない相手は、残す
                }
                var set = new HashSet<string>(StringComparer.Ordinal);
                bool complete = true;
                Collect(file, root, set, new HashSet<string>(StringComparer.OrdinalIgnoreCase), 0, ref complete);
                // 中身を読めないヘッダー(windows.h、d3d12.h など)を間に通して名前を渡していると、その名前は数えられない。
                // そういうヘッダー(pch.h や、まとめて include する Common.h)は、使っていないと決められないので、残す
                return complete ? set : null;
            }

            private sealed class Parsed { public HashSet<string> Own; public List<IncludeTidy.Item> Includes; }

            private readonly Dictionary<string, Parsed> parsed = new Dictionary<string, Parsed>(StringComparer.OrdinalIgnoreCase);

            private void Collect(string file, string root, HashSet<string> into, HashSet<string> visited, int depth, ref bool complete)
            {
                if (depth > 6) { complete = false; return; }
                if (!visited.Add(file)) return;
                Parsed p;
                if (!parsed.TryGetValue(file, out p))
                {
                    string text = null;
                    try { Encoding enc; text = RenameSync.ReadKeepingEncoding(file, out enc); } catch (Exception swallowed) { Safe.Ignore(swallowed); }
                    p = text == null
                        ? new Parsed { Own = new HashSet<string>(), Includes = new List<IncludeTidy.Item>() }
                        : new Parsed { Own = IncludeTidy.Provided(text), Includes = IncludeTidy.Parse(text) };
                    if (text == null) complete = false;
                    parsed[file] = p;
                }
                into.UnionWith(p.Own);
                foreach (var inc in p.Includes)
                {
                    string next = Resolve(inc, file, root);
                    if (next != null) { Collect(next, root, into, visited, depth + 1, ref complete); continue; }
                    var std = inc.Angle ? StdHeaders.NamesFor(inc.Token.ToLowerInvariant()) : null;
                    if (std != null) into.UnionWith(std);
                    else complete = false;
                }
            }
        }

        // ---- #include を前方宣言にする ----

        /// <summary>
        /// typeName を渡すと、その型を定義している #include だけを前方宣言にする(メンバー変数の行の電球から)。
        /// addFrom も渡すと、まだ #include していない型 typeName(addFrom のヘッダーにある)の前方宣言を足して、cpp に #include を足す。
        /// addAll を渡すと、その型をまとめて前方宣言にする。前方宣言では足りない型は、このヘッダーに #include を足す。
        /// </summary>
        internal void RunForward(string typeName = null, string addFrom = null, List<MissingIncludes.Item> addAll = null)
        {
            _ = JoinableTaskFactory.RunAsync(async () =>
            {
                try { await RunForwardAsync(typeName, addFrom, addAll); }
                catch (Exception ex) { await ReportAsync(L.F("例外: {0}", ex.Message), true); Log(ex.ToString()); }
            });
        }

        /// <summary>足りない #include をまとめて足す(1 回の Ctrl+Z で戻る)。</summary>
        internal void RunIncludeAll(List<MissingIncludes.Item> items)
        {
            _ = JoinableTaskFactory.RunAsync(async () =>
            {
                try
                {
                    await JoinableTaskFactory.SwitchToMainThreadAsync();
                    var model = (IComponentModel)await GetServiceAsync(typeof(SComponentModel));
                    var adapters = model.GetService<IVsEditorAdaptersFactoryService>();
                    var manager = (IVsTextManager)await GetServiceAsync(typeof(SVsTextManager));
                    var dte = (DTE)await GetServiceAsync(typeof(DTE));
                    IVsTextView vsView;
                    manager.GetActiveView(1, null, out vsView);
                    IWpfTextView view = vsView == null ? null : adapters.GetWpfTextView(vsView);
                    string path = dte.ActiveDocument != null ? dte.ActiveDocument.FullName : null;
                    if (view == null || path == null) { await ReportAsync(L.T("アクティブなエディターがありません"), true); return; }

                    string text = view.TextSnapshot.GetText(), current = text, eol = CppText.Eol(text);
                    string root = IncludeService.RootFor(path);
                    var isProject = IncludeService.ProjectHeaders(path, root, IncludeService.SkipDirs(SyncService.Options));
                    string stem = IncludeService.IsHeader(path) ? null : Path.GetFileNameWithoutExtension(path);
                    var added = new List<string>();
                    foreach (var it in items)
                    {
                        var e = it.Cycle ? null : IncludeEditor.Plan(current, it.Token, stem, eol, isProject);
                        if (e == null) continue;
                        current = current.Substring(0, e.Position) + e.Text + current.Substring(e.Position);
                        added.Add(it.Token);
                    }
                    if (added.Count == 0) { await ReportAsync(L.T("足りない #include はありません"), false); return; }
                    SyncService.ApplyEdits(view.TextBuffer, SyncService.Diff(text, current), model.GetService<ITextUndoHistoryRegistry>(), L.T("K-Cpp: #include を追加"));
                    await ReportAsync(L.F("{0} を追加しました", string.Join("、", added)), false);
                }
                catch (Exception ex) { await ReportAsync(L.F("例外: {0}", ex.Message), true); Log(ex.ToString()); }
            });
        }

        /// <summary>ヘッダー file にある、前方宣言できる型 name。開いているファイルは、保存前の文字を読む。なければ null。</summary>
        internal static ForwardDecl.TypeInfo ForwardableType(string file, string name)
        {
            string text = CallCheckHub.OpenText(file) ?? SymbolService.ReadText(file);
            return string.IsNullOrEmpty(text) ? null : ForwardDecl.Types(text).FirstOrDefault(t => t.Name == name);
        }

        private async Task RunForwardAsync(string typeName, string addFrom, List<MissingIncludes.Item> addAll)
        {
            await JoinableTaskFactory.SwitchToMainThreadAsync();
            var model = (IComponentModel)await GetServiceAsync(typeof(SComponentModel));
            var adapters = model.GetService<IVsEditorAdaptersFactoryService>();
            var undo = model.GetService<ITextUndoHistoryRegistry>();
            var manager = (IVsTextManager)await GetServiceAsync(typeof(SVsTextManager));
            var dte = (DTE)await GetServiceAsync(typeof(DTE));
            var opt = SyncService.Options;

            IVsTextView vsView;
            manager.GetActiveView(1, null, out vsView);
            IWpfTextView view = vsView == null ? null : adapters.GetWpfTextView(vsView);
            if (view == null) { await ReportAsync(L.T("アクティブなエディターがありません"), true); return; }
            string path = dte.ActiveDocument != null ? dte.ActiveDocument.FullName : null;
            if (path == null || !IncludeService.IsHeader(path)) { await ReportAsync(L.T("前方宣言にするのは、ヘッダーで押してください"), true); return; }

            string text = view.TextSnapshot.GetText();
            string eol = CppText.Eol(text);
            int caret = view.Caret.Position.BufferPosition.Position;
            // <Prest/...> のような <> の書き方のプロジェクトのヘッダーも対象にする
            string root = IncludeService.RootFor(path);
            var skip = IncludeService.SkipDirs(opt);
            var isProject = IncludeService.ProjectHeaders(path, root, skip);
            var includes = IncludeTidy.Parse(text).Where(i => i.Depth == 0 && (!i.Angle || typeName != null || isProject(i.Path))).ToList();
            if (addFrom != null || addAll != null) includes.Clear();      // いまの #include は変えない
            else if (includes.Count == 0) { await ReportAsync(L.T("このヘッダーに、\"...\" の #include がありません"), true); return; }
            var onLine = typeName != null ? null : includes.FirstOrDefault(i => caret >= i.Start && caret < i.End);
            var targets = onLine != null ? new List<IncludeTidy.Item> { onLine } : includes;

            var cache = new ProvidedCache(opt);
            var cppTokens = new List<Tuple<string, string>>();      // (元の書き方, ヘッダーのファイル)
            var fwdNames = new List<string>();       // 前方宣言にした型の名前
            var done = new List<string>();
            var why = new List<string>();
            string current = text;
            if (addFrom != null)
            {
                var type = ForwardableType(addFrom, typeName);
                string reason = null;
                string added = type == null ? null : ForwardDecl.Add(text, type, eol, opt.NewFileNamespaceComment, out reason);
                if (added == null) { await ReportAsync(L.F("{0} の前方宣言を足せません。{1}", typeName, reason ?? ""), true); return; }
                current = added;
                cppTokens.Add(Tuple.Create(IncludeService.Token(addFrom, path, opt), addFrom));
                done.Add(typeName);
                fwdNames.Add(typeName);
            }
            var here = new List<string>();      // 前方宣言では足りず、このヘッダーに足した #include
            if (addAll != null)
            {
                foreach (var it in addAll.Where(i => !MissingIncludes.ByForward(i, addAll) && !i.Cycle))
                {
                    var e = IncludeEditor.Plan(current, it.Token, null, eol, isProject);
                    if (e == null) continue;
                    current = current.Substring(0, e.Position) + e.Text + current.Substring(e.Position);
                    here.Add(it.Token);
                }
                foreach (var it in addAll.Where(i => MissingIncludes.ByForward(i, addAll)))
                {
                    string reason;
                    string added = ForwardDecl.Add(current, it.Forward, eol, opt.NewFileNamespaceComment, out reason);
                    if (added == null) { why.Add(it.Name + ": " + reason); continue; }
                    current = added;
                    if (!cppTokens.Any(t => t.Item2 == it.File)) cppTokens.Add(Tuple.Create(it.Token, it.File));
                    done.Add(it.Name);
                    fwdNames.Add(it.Name);
                }
            }
            foreach (var inc0 in targets)
            {
                // 前の置き換えで位置が動くので、毎回、文字から探し直す
                var inc = IncludeTidy.Parse(current).FirstOrDefault(i => i.Depth == 0 && i.Angle == inc0.Angle && i.Path == inc0.Path);
                if (inc != null && inc.Angle && typeName == null && !isProject(inc.Path)) continue;
                if (inc == null) continue;
                string file = ProvidedCache.Resolve(inc, path, root);
                if (file == null) { why.Add(L.F("{0}: ファイルを探せません", inc.Path)); continue; }
                string incText;
                try { incText = File.ReadAllText(file); } catch (Exception) { why.Add(L.F("{0}: 読めません", inc.Path)); continue; }
                var types = ForwardDecl.Types(incText);
                if (typeName != null && !types.Any(t => t.Name == typeName)) continue;     // その型を定義しているヘッダーではない
                if (types.Count == 0) { why.Add(L.F("{0}: 前方宣言できる class / struct がありません", inc.Path)); continue; }
                var transitive = new HashSet<string>(StringComparer.Ordinal);
                var provided = cache.For(inc, path, root);
                if (provided != null) transitive.UnionWith(provided);
                string reason;
                var r = ForwardDecl.Make(current, inc, types, transitive, eol, out reason, opt.NewFileNamespaceComment);
                if (r == null) { why.Add(inc.Path + ": " + reason); continue; }
                current = r.NewText;
                cppTokens.Add(Tuple.Create(r.CppToken, file));
                done.Add(inc.Path + " → " + string.Join(", ", r.Names));
                fwdNames.AddRange(r.Names);
            }

            if (done.Count == 0)
            {
                await ReportAsync((typeName != null && why.Count == 0 ? typeName + L.T(" を定義している #include が見つかりません。") : L.T("前方宣言にできる #include がありません。")) + (why.Count > 0 ? why[0] : ""), true);
                Log("forward: " + string.Join(" / ", why));
                return;
            }

            // cpp 側に #include を足す(すでにあれば足さない)
            string stem = Path.GetFileNameWithoutExtension(path);
            var cpps = await Task.Run(() => SyncService.Candidates(path, null, root, true, opt).Where(f => !IncludeService.IsHeader(f)).ToList());
            await JoinableTaskFactory.SwitchToMainThreadAsync();

            // unique_ptr<前方宣言した型> を持つクラスは、コンストラクター・デストラクター・ムーブを cpp に移す(ヘッダーでは中身の型が不完全なため)。
            // cpp がないと定義の置き場がない(リンクできなくなる)ので、そのときは移さない
            List<string> movedSpecials = new List<string>();
            if (cpps.Count > 0)
            {
                List<string> mv;
                string moved = ForwardDecl.MoveSpecialsOut(current, fwdNames, eol, out mv);
                if (mv.Count > 0) { current = moved; movedSpecials = mv; }
            }

            var addedTo = new List<string>();
            bool defsDone = movedSpecials.Count == 0;
            foreach (string cpp in cpps)
            {
                ITextBuffer buf = SyncService.OpenForEdit(cpp, adapters);
                if (buf == null) continue;
                string cppText = buf.CurrentSnapshot.GetText();
                string cppEol = CppText.Eol(cppText, eol);
                var edits = new List<Tuple<int, int, string>>();
                string work = cppText;
                var cppProject = IncludeService.ProjectHeaders(cpp, root, skip);
                foreach (var added in cppTokens)
                {
                    // プロジェクトのヘッダーは、cpp から見た書き方にする。外部のヘッダーは、元の書き方のまま
                    string token = IncludeService.IsProjectFile(added.Item2, root, skip) ? IncludeService.Token(added.Item2, cpp, IncludeService.Options) : added.Item1;
                    var e = IncludeEditor.Plan(work, token, Path.GetFileNameWithoutExtension(cpp), cppEol, cppProject);
                    if (e == null) continue;
                    edits.Add(Tuple.Create(e.Position, 0, e.Text));
                    work = work.Substring(0, e.Position) + e.Text + work.Substring(e.Position);
                }
                // 宣言だけにしたコンストラクター・デストラクター・ムーブの定義を、最初の cpp に「= default;」で作る
                if (!defsDone)
                {
                    defsDone = true;
                    foreach (var decl in FunctionScan.Scan(current).Where(d => !d.HasBody && d.Class != null && movedSpecials.Any(ms => ms.StartsWith(d.Class + "::", StringComparison.Ordinal)) && (d.Name == d.Class || d.Name == "~" + d.Class || d.Name.StartsWith("operator", StringComparison.Ordinal))).ToList())
                    {
                        if (decl.Name.StartsWith("operator", StringComparison.Ordinal) && !decl.Inner(current).Contains("&&")) continue;     // ムーブ代入だけ
                        if (decl.Name == decl.Class && decl.Inner(current).Trim().Length > 0 && !decl.Inner(current).Contains("&&")) continue;   // 引数のあるコンストラクターは対象外
                        if (FunctionScan.Scan(work).Any(d => d.HasBody && d.Name == decl.Name && SyncPlan.Counterpart(d, decl, true) > 0)) continue;     // すでに定義がある
                        string why2;
                        var de = DefinitionGen.PlanDefinition(current, decl, work, cppEol, out why2);
                        if (de == null) continue;
                        string t = ForwardDecl.AsDefaulted(de.Text, cppEol);
                        work = work.Substring(0, de.Position) + t + work.Substring(de.Position);
                        edits.Add(Tuple.Create(de.Position, 0, t));
                    }
                    // デストラクターとムーブ代入は FunctionScan で見つからないので、別に作る
                    foreach (string label in movedSpecials)
                    {
                        string cn = label.Substring(0, label.IndexOf("::", StringComparison.Ordinal));
                        string after = null;
                        if (label == cn + "::~" + cn) after = ForwardDecl.AddOutOfClassDef(current, work, cn, "dtor", false, cppEol);
                        else if (label == cn + "::operator=(&&)")
                            after = ForwardDecl.AddOutOfClassDef(current, work, cn, "moveassign", System.Text.RegularExpressions.Regex.IsMatch(current, System.Text.RegularExpressions.Regex.Escape(cn) + @"&\s*operator\s*=\s*\(\s*" + System.Text.RegularExpressions.Regex.Escape(cn) + @"\s*&&\s*\)\s*noexcept"), cppEol);
                        if (after != null && after != work) work = after;
                    }
                    edits = SyncService.Diff(cppText, work);
                }
                if (edits.Count == 0) continue;
                // Plan は、足すたびの文字列に対する位置なので、まとめて 1 回で置き換える
                SyncService.ApplyEdits(buf, SyncService.Diff(cppText, work), undo, L.T("K-Cpp: #include を cpp に移す"));
                addedTo.Add(Path.GetFileName(cpp));
            }
            SyncService.ApplyEdits(view.TextBuffer, SyncService.Diff(text, current), undo, L.T("K-Cpp: #include を前方宣言にする"));
            Log("forward: " + string.Join(" / ", done));
            await ReportAsync(L.F("{0} を前方宣言にしました{1}{2}", string.Join("、", done), (addedTo.Count > 0 ? L.T("。#include は ") + string.Join(L.T("・"), addedTo) + L.T(" に足しました") : cpps.Count > 0 ? L.T("。#include は cpp にもうあります") : L.T("。cpp が見つからないので、#include は移していません")), (movedSpecials.Count > 0 ? L.T("。unique_ptr のため、") + string.Join(L.T("・"), movedSpecials.Select(x => x.Substring(x.IndexOf("::") + 2))) + L.T(" を cpp に = default で定義しました") : "")) + (here.Count > 0 ? L.F("。このヘッダーには {0} を足しました", string.Join("、", here)) : ""), false);
        }
    }
}
