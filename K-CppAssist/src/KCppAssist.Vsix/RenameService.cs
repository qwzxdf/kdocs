using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Text;
using System.Threading.Tasks;
using EnvDTE;
using Microsoft.VisualStudio;
using Microsoft.VisualStudio.Editor;
using Microsoft.VisualStudio.Shell;
using Microsoft.VisualStudio.Shell.Interop;
using Microsoft.VisualStudio.Text;
using Microsoft.VisualStudio.Text.Operations;

namespace KCppAssist
{
    /// <summary>
    /// ヘッダーか cpp の名前を変えたとき、相手のファイルの名前、ソリューション中の #include、CMake の書き方を、新しい名前にそろえる。
    /// エディターで開いているファイルは、エディターの文字を書き換える(Undo できる。保存はしない)。開いていないファイルは、文字コードを保って直接書く。
    /// </summary>
    internal static class RenameService
    {
        public const string EditTag = "K-CppAssist.Rename";

        /// <summary>自分で名前を変えている間は、名前変更の監視を止める(相手の名前変更で、また動かないように)。</summary>
        public static volatile bool Busy;

        internal static OptionsPage Options { get { return IncludeService.Options; } }

        /// <summary>
        /// first(すでに名前が変わった 1 つ目)に続けて、相手の名前、#include、ビルド ファイルを直す。結果を 1 行の文にして返す。
        /// UI スレッドから呼ぶ。
        /// </summary>
        public static async Task<string> FollowAsync(KCppAssistPackage pkg, RenameSync.Move first, IVsEditorAdaptersFactoryService adapters, ITextUndoHistoryRegistry undo)
        {
            await ThreadHelper.JoinableTaskFactory.SwitchToMainThreadAsync();
            var opt = Options;
            RenameHub.Remember(first);
            var moves = new List<RenameSync.Move> { first };
            var notes = new List<string>();

            // 1. 相手のファイル(Foo.h → Foo.cpp)
            if (opt.RenamePair)
            {
                var pair = RenameSync.PairOf(first.Old, first.New, File.Exists);
                if (pair != null)
                {
                    RenameHub.Remember(pair);
                    string err = RenameFile(pair.Old, pair.New);
                    if (err == null) { moves.Add(pair); notes.Add(L.F("相手 {0} → {1}", Path.GetFileName(pair.Old), Path.GetFileName(pair.New))); }
                    else notes.Add(L.F("相手 {0} は、名前を変えられませんでした ({1})", Path.GetFileName(pair.Old), err));
                }
            }

            return await RewriteForMovesAsync(moves, notes, Path.GetFileName(first.Old) + " → " + Path.GetFileName(first.New), adapters, undo);
        }

        /// <summary>
        /// 範囲選択でまとめて名前を変えた(動かした)ファイルの、相手の名前・#include・CMake を直す。pairs は、あわせて名前を変える相手(null なら変えない)。
        /// UI スレッドから呼ぶ。
        /// </summary>
        public static async Task<string> FollowManyAsync(List<RenameSync.Move> moves, List<RenameSync.Move> pairs, IVsEditorAdaptersFactoryService adapters, ITextUndoHistoryRegistry undo)
        {
            await ThreadHelper.JoinableTaskFactory.SwitchToMainThreadAsync();
            var all = new List<RenameSync.Move>(moves);
            var notes = new List<string>();
            foreach (var m in moves) RenameHub.Remember(m);
            if (pairs != null)
                foreach (var p in pairs)
                {
                    RenameHub.Remember(p);
                    string err = RenameFile(p.Old, p.New);
                    if (err == null) all.Add(p);
                    else notes.Add(L.F("相手 {0} は、名前を変えられませんでした ({1})", Path.GetFileName(p.Old), err));
                }
            if (pairs != null && pairs.Count > 0) notes.Insert(0, L.F("相手 {0} 個", (all.Count - moves.Count)));
            return await RewriteForMovesAsync(all, notes, L.F("{0} 個のファイル", moves.Count), adapters, undo);
        }

        /// <summary>
        /// フォルダーの名前が変わった(か、別の場所に移った)とき、その中のコード ファイルを、古いパス → 新しいパスの一覧にする。
        /// 中のファイルは、もう新しいフォルダーにある。多すぎる(2000 を超える)ときは、先頭の 2000 だけ。
        /// </summary>
        public static List<RenameSync.Move> MovesInFolder(string oldDir, string newDir)
        {
            var list = new List<RenameSync.Move>();
            try
            {
                foreach (string f in Directory.EnumerateFiles(newDir, "*", SearchOption.AllDirectories))
                {
                    if (!(RenameSync.IsCode(f))) continue;
                    string rel = f.Substring(newDir.TrimEnd('\\').Length).TrimStart('\\');
                    list.Add(new RenameSync.Move { Old = Path.Combine(oldDir, rel), New = f });
                    if (list.Count >= 2000) break;
                }
            }
            catch (Exception ex) { KCppAssistPackage.Log("rename folder: list failed: " + ex.Message); }
            return list;
        }

        /// <summary>フォルダーの名前の変更(移動)に合わせて、#include と CMake を直す。結果を 1 行の文にして返す。UI スレッドから呼ぶ。</summary>
        public static async Task<string> FollowFolderAsync(string oldDir, string newDir, List<RenameSync.Move> moves, IVsEditorAdaptersFactoryService adapters, ITextUndoHistoryRegistry undo)
        {
            await ThreadHelper.JoinableTaskFactory.SwitchToMainThreadAsync();
            foreach (var m in moves) RenameHub.Remember(m);
            return await RewriteForMovesAsync(moves, new List<string>(), FolderLabel(oldDir, newDir), adapters, undo);
        }

        /// <summary>「Render → Draw」(名前だけ変わった)か「Game\\Render → Engine\\Render」(場所が変わった)。</summary>
        public static string FolderLabel(string oldDir, string newDir)
        {
            string op = Path.GetDirectoryName(oldDir.TrimEnd('\\')), np = Path.GetDirectoryName(newDir.TrimEnd('\\'));
            if (string.Equals(op, np, StringComparison.OrdinalIgnoreCase)) return Path.GetFileName(oldDir.TrimEnd('\\')) + " → " + Path.GetFileName(newDir.TrimEnd('\\'));
            Func<string, string> tail2 = d => { string t = d.TrimEnd('\\'); string p = Path.GetFileName(Path.GetDirectoryName(t) ?? ""); return (p.Length > 0 ? p + "\\" : "") + Path.GetFileName(t); };
            return tail2(oldDir) + " → " + tail2(newDir);
        }

        /// <summary>
        /// path を含むプロジェクト(上のフォルダーへさかのぼって最初の .vcxproj)の「追加のインクルード ディレクトリ」を、絶対パスにしたもの。
        /// $(ProjectDir)・$(SolutionDir)・$(MSBuildProjectDirectory) だけを置き換える。ほかのマクロを含むものと、ないフォルダーは除く。
        /// </summary>
        public static List<string> ProjectIncludeDirs(string path)
        {
            var list = new List<string>();
            try
            {
                string dir = Path.GetDirectoryName(path);
                for (int i = 0; i < 8 && !string.IsNullOrEmpty(dir); i++, dir = Path.GetDirectoryName(dir))
                {
                    if (!Directory.Exists(dir)) continue;          // 移動の前のパス(もうないフォルダー)は、上へ
                    string proj = Directory.GetFiles(dir, "*.vcxproj").FirstOrDefault();
                    if (proj == null) continue;
                    string projDir = Path.GetDirectoryName(proj) + "\\";
                    string sln = null;
                    for (string d = Path.GetDirectoryName(proj); d != null && sln == null; d = Path.GetDirectoryName(d))
                        try { sln = Directory.GetFiles(d, "*.sln").Concat(Directory.GetFiles(d, "*.slnx")).Select(Path.GetDirectoryName).FirstOrDefault(); } catch (Exception) { break; }
                    string xml = File.ReadAllText(proj);
                    foreach (System.Text.RegularExpressions.Match m in System.Text.RegularExpressions.Regex.Matches(xml, @"<AdditionalIncludeDirectories>([^<]*)</AdditionalIncludeDirectories>"))
                        foreach (string raw in m.Groups[1].Value.Split(';'))
                        {
                            string t = raw.Trim().Replace("$(ProjectDir)", projDir).Replace("$(MSBuildProjectDirectory)", projDir.TrimEnd('\\'));
                            if (sln != null) t = t.Replace("$(SolutionDir)", sln + "\\");
                            if (t.Length == 0 || t.Contains("$(") || t.Contains("%(")) continue;
                            if (!Path.IsPathRooted(t)) t = Path.Combine(projDir, t);
                            string full = Path.GetFullPath(t).TrimEnd('\\');
                            if (Directory.Exists(full) && !list.Contains(full, StringComparer.OrdinalIgnoreCase)) list.Add(full);
                        }
                    break;
                }
            }
            catch (Exception ex) { KCppAssistPackage.Log("rename: read include dirs failed: " + ex.Message); }
            return list;
        }

        /// <summary>moves(古いパス → 新しいパス)に合わせて、#include と CMake を直す。notes は先に書く補足。UI スレッドから呼ぶ。</summary>
        private static async Task<string> RewriteForMovesAsync(List<RenameSync.Move> moves, List<string> notes, string head, IVsEditorAdaptersFactoryService adapters, ITextUndoHistoryRegistry undo)
        {
            var opt = Options;
            var first = moves[0];
            // 2. #include と CMake
            string root = IncludeService.RootFor(first.New);
            var skip = IncludeService.SkipDirs(opt);
            await Task.Run(() => IncludeService.Index.Refresh(root, skip, false));
            await ThreadHelper.JoinableTaskFactory.SwitchToMainThreadAsync();
            var roots = IncludeService.Index.IncludeRoots();
            // 既存の #include から学んだ基準に、プロジェクト(.vcxproj)の「追加のインクルード ディレクトリ」を足す。
            // <Prest/Network/TCPServer.h> のような、基準からの書き方を直すのに要る(学んだ基準は、移動のあとは古いパスを指して数えられない)
            foreach (var m in moves)
                foreach (string d in ProjectIncludeDirs(m.Old).Concat(ProjectIncludeDirs(m.New)))
                    if (!roots.Contains(d, StringComparer.OrdinalIgnoreCase)) roots.Add(d);

            var openPaths = OpenDocumentPaths();
            bool buildFiles = opt.RenameBuildFiles;
            bool includes = opt.RenameUpdateIncludes;
            // フォルダーが変わった #include は、設定の書き方にする。見つけたときの基準があれば、それを先に使う
            IncludeStyle style = opt.IncludeStyle;
            Func<string, string, string, string> spell = (dir, header, baseDir) => IncludeSpelling.Spell(header, dir,
                (string.Equals(baseDir, dir, StringComparison.OrdinalIgnoreCase) ? roots : new[] { baseDir }.Concat(roots)).ToList(), style);
            var counts = await Task.Run(() => RewriteDiskFiles(root, skip, moves, roots, openPaths, includes, buildFiles, spell));
            int sites = counts.IncludeSites, files = counts.IncludeFiles, build = counts.BuildSites;

            // 開いているファイルは、エディターの文字を書き換える
            foreach (string path in openPaths)
            {
                if (!((includes && RenameSync.IsCode(path)) || (buildFiles && RenameSync.IsBuildFile(path)))) continue;
                ITextBuffer buf;
                SymbolService.FindOpen(path, adapters, out buf);
                if (buf == null)
                {
                    // 開いているのに文字を取れない(閉じられた、まだ読み込んでいない)。ディスクの文字で、直す所があるかだけ調べて知らせる
                    try
                    {
                        Encoding enc;
                        string disk = RenameSync.ReadKeepingEncoding(path, out enc);
                        var need = RenameSync.IsBuildFile(path)
                            ? RenameSync.RewriteBuildFile(disk, Path.GetDirectoryName(path), moves)
                            : RenameSync.RewriteIncludes(disk, Path.GetDirectoryName(path), moves, roots, File.Exists, spell);
                        if (need.Count > 0) notes.Add(L.F("{0} は開いているのに書き換えられませんでした (手で直してください)", Path.GetFileName(path)));
                    }
                    catch (Exception swallowed) { Safe.Ignore(swallowed); }
                    continue;
                }
                string text = buf.CurrentSnapshot.GetText();
                var edits = RenameSync.IsBuildFile(path)
                    ? RenameSync.RewriteBuildFile(text, Path.GetDirectoryName(path), moves)
                    : RenameSync.RewriteIncludes(text, Path.GetDirectoryName(path), moves, roots, File.Exists, spell);
                if (edits.Count == 0) continue;
                ApplyToBuffer(buf, edits, undo);
                if (RenameSync.IsBuildFile(path)) build += edits.Count; else { sites += edits.Count; files++; }
                KCppAssistPackage.Log("rename: edited open document " + path + " (" + edits.Count + ")");
            }

            var parts = new List<string>(notes);
            if (sites > 0) parts.Add(L.F("#include {0} か所 ({1} ファイル)", sites, files));
            if (build > 0) parts.Add(L.F("CMake {0} か所 (保存したあと、CMake を再構成してください)", build));
            if (parts.Count == 0) parts.Add(L.T("ほかに直す所はありませんでした"));
            string msg = head + ": " + string.Join("、", parts);
            if (openPaths.Count > 0 && (sites > 0 || build > 0)) msg += L.T("。開いているファイルは、保存していません");
            return msg;
        }

        private sealed class Counts { public int IncludeSites, IncludeFiles, BuildSites; }

        /// <summary>エディターで開いていないファイルの #include とビルド ファイルを、直接書き換える(別のスレッドで呼ぶ)。</summary>
        private static Counts RewriteDiskFiles(string root, ISet<string> skip, List<RenameSync.Move> moves, List<string> roots, HashSet<string> open, bool includes, bool buildFiles,
            Func<string, string, string, string> spell)
        {
            var c = new Counts();
            var edited = RewriteClosedFiles(root, skip, open,
                f => (includes && RenameSync.IsCode(f)) || (buildFiles && RenameSync.IsBuildFile(f)),
                (f, text) => RenameSync.IsBuildFile(f)
                    ? RenameSync.RewriteBuildFile(text, Path.GetDirectoryName(f), moves)
                    : RenameSync.RewriteIncludes(text, Path.GetDirectoryName(f), moves, roots, File.Exists, spell),
                "rename");
            foreach (var kv in edited)
            {
                if (RenameSync.IsBuildFile(kv.Key)) c.BuildSites += kv.Value;
                else { c.IncludeSites += kv.Value; c.IncludeFiles++; }
            }
            return c;
        }

        /// <summary>
        /// root の下の、want に合うファイルのうち、エディターで開いていないもの(open にないもの)を、plan の編集で書き換える。
        /// 文字コードと BOM は元のまま。書き換えたファイルと、編集の数を返す。skip のフォルダーと cmake-build* は見ない。
        /// 別のスレッドで呼ぶ。数えるファイルは 30000 まで(巨大なフォルダーで止まらないように)。
        /// </summary>
        private static Dictionary<string, int> RewriteClosedFiles(string root, ISet<string> skip, HashSet<string> open,
            Func<string, bool> want, Func<string, string, List<RenameSync.TextEdit>> plan, string logTag)
        {
            var edited = new Dictionary<string, int>(StringComparer.OrdinalIgnoreCase);
            if (string.IsNullOrEmpty(root) || !Directory.Exists(root)) return edited;
            var stack = new Stack<string>();
            stack.Push(root);
            int seen = 0;
            while (stack.Count > 0 && seen < 30000)
            {
                string dir = stack.Pop();
                try
                {
                    foreach (string f in Directory.GetFiles(dir))
                    {
                        if (!want(f)) continue;
                        seen++;
                        if (open.Contains(f) || new FileInfo(f).Length > 4 * 1024 * 1024) continue;
                        Encoding enc;
                        string text;
                        try { text = RenameSync.ReadKeepingEncoding(f, out enc); } catch (Exception) { continue; }
                        var edits = plan(f, text);
                        if (edits.Count == 0) continue;
                        try { RenameSync.WriteKeepingEncoding(f, RenameSync.Apply(text, edits), enc); }
                        catch (Exception ex) { KCppAssistPackage.Log(logTag + ": write failed " + f + ": " + ex.Message); continue; }
                        edited[f] = edits.Count;
                        KCppAssistPackage.Log(logTag + ": edited " + f + " (" + edits.Count + ")");
                    }
                    foreach (string d in Directory.GetDirectories(dir))
                    {
                        string leaf = Path.GetFileName(d);
                        if (!skip.Contains(leaf) && !leaf.StartsWith("cmake-build", StringComparison.OrdinalIgnoreCase)) stack.Push(d);
                    }
                }
                catch (Exception swallowed) { Safe.Ignore(swallowed); }
            }
            return edited;
        }

        /// <summary>
        /// プロジェクトのコード(.h .cpp など)で、識別子 oldName を単語の単位で newName に書き換える。
        /// 開いているファイルはエディターの文字を、閉じているファイルはディスクを書き換える。書き換えた数を返す。UI スレッドから呼ぶ。
        /// </summary>
        public static async Task<int> ReplaceWordAsync(string oldName, string newName, string root, ISet<string> skip, IVsEditorAdaptersFactoryService adapters, ITextUndoHistoryRegistry undo)
        {
            await ThreadHelper.JoinableTaskFactory.SwitchToMainThreadAsync();
            var open = OpenDocumentPaths();
            int total = 0;
            foreach (string path in open)
            {
                if (!RenameSync.IsCode(path)) continue;
                ITextBuffer buf;
                SymbolService.FindOpen(path, adapters, out buf);
                if (buf == null) continue;
                var edits = RenameSync.ReplaceWord(buf.CurrentSnapshot.GetText(), oldName, newName);
                if (edits.Count == 0) continue;
                ApplyToBuffer(buf, edits, undo);
                total += edits.Count;
            }
            var disk = await Task.Run(() => RewriteClosedFiles(root, skip, open, RenameSync.IsCode, (f, text) => RenameSync.ReplaceWord(text, oldName, newName), "rename class"));
            return total + disk.Values.Sum();
        }

        /// <summary>ヘッダー(か、その相手)の文字を、開いていればエディターから、なければディスクから読む。</summary>
        public static string ReadAny(string path, IVsEditorAdaptersFactoryService adapters)
        {
            ThreadHelper.ThrowIfNotOnUIThread();
            try
            {
                ITextBuffer buf;
                SymbolService.FindOpen(path, adapters, out buf);
                if (buf != null) return buf.CurrentSnapshot.GetText();
                Encoding enc;
                return RenameSync.ReadKeepingEncoding(path, out enc);
            }
            catch (Exception) { return null; }
        }

        private static HashSet<string> OpenDocumentPaths()
        {
            ThreadHelper.ThrowIfNotOnUIThread();
            var set = new HashSet<string>(StringComparer.OrdinalIgnoreCase);
            try
            {
                var dte = (DTE)Package.GetGlobalService(typeof(DTE));
                foreach (Document d in dte.Documents)
                {
                    try { if (!string.IsNullOrEmpty(d.FullName)) set.Add(d.FullName); } catch (Exception swallowed) { Safe.Ignore(swallowed); }
                }
            }
            catch (Exception ex) { KCppAssistPackage.Log("rename: list documents failed: " + ex.Message); }
            return set;
        }

        private static void ApplyToBuffer(ITextBuffer buffer, List<RenameSync.TextEdit> edits, ITextUndoHistoryRegistry undo)
        {
            ITextUndoHistory history = null;
            if (undo != null) { try { undo.TryGetHistory(buffer, out history); } catch (Exception swallowed) { Safe.Ignore(swallowed); } }
            using (var tx = history == null ? null : history.CreateTransaction(L.T("K-Cpp: ファイル名の変更を反映")))
            {
                using (var edit = buffer.CreateEdit(EditOptions.None, null, EditTag))
                {
                    foreach (var e in edits.OrderBy(x => x.Start))
                        edit.Replace(e.Start, e.Length, e.Text);
                    edit.Apply();
                }
                if (tx != null) tx.Complete();
            }
        }

        /// <summary>ファイルの名前を変える。プロジェクトに入っていれば、プロジェクトごと(Solution Explorer の名前変更と同じ)。成功なら null、失敗なら理由。</summary>
        public static string RenameFile(string oldPath, string newPath)
        {
            ThreadHelper.ThrowIfNotOnUIThread();
            bool was = Busy;
            Busy = true;
            try
            {
                if (File.Exists(newPath)) return L.T("同じ名前のファイルがあります");
                try
                {
                    var dte = (DTE)Package.GetGlobalService(typeof(DTE));
                    ProjectItem item = dte.Solution.FindProjectItem(oldPath);
                    if (item != null)
                    {
                        item.Name = Path.GetFileName(newPath);
                        if (File.Exists(newPath)) return null;
                    }
                }
                catch (Exception ex) { KCppAssistPackage.Log("rename: project item rename failed: " + ex.Message); }
                if (!File.Exists(oldPath)) return File.Exists(newPath) ? null : L.T("元のファイルがありません");
                File.Move(oldPath, newPath);
                return null;
            }
            catch (Exception ex) { return ex.Message; }
            finally { Busy = was; }
        }
    }

    /// <summary>Solution Explorer での名前変更を見て、相手・#include・CMake を直す。</summary>
    internal sealed class RenameWatcher : IVsTrackProjectDocumentsEvents2
    {
        private readonly KCppAssistPackage package;

        public RenameWatcher(KCppAssistPackage package) { this.package = package; }

        public int OnAfterRenameFiles(int cProjects, int cFiles, IVsProject[] rgpProjects, int[] rgFirstIndices, string[] rgszMkOldNames, string[] rgszMkNewNames, VSRENAMEFILEFLAGS[] rgFlags)
        {
            try
            {
                if (RenameService.Busy || rgszMkOldNames == null || rgszMkNewNames == null) return VSConstants.S_OK;
                var opt = RenameService.Options;
                if (opt == null || opt.RenameMode != RenameMode.Auto) return VSConstants.S_OK;
                for (int i = 0; i < Math.Min(cFiles, rgszMkOldNames.Length); i++)
                {
                    string oldName = rgszMkOldNames[i], newName = rgszMkNewNames[i];
                    if (string.IsNullOrEmpty(oldName) || string.IsNullOrEmpty(newName)) continue;
                    if (!(RenameSync.IsHeader(oldName) || RenameSync.IsSource(oldName))) continue;
                    var move = new RenameSync.Move { Old = oldName, New = newName };
                    if (!RenameHub.IsOwn(move)) package.OnFileRenamed(move);
                }
            }
            catch (Exception ex) { KCppAssistPackage.Log("rename watcher failed: " + ex.Message); }
            return VSConstants.S_OK;
        }

        // 以下は、使わない通知
        public int OnQueryAddFiles(IVsProject pProject, int cFiles, string[] rgpszMkDocuments, VSQUERYADDFILEFLAGS[] rgFlags, VSQUERYADDFILERESULTS[] pSummaryResult, VSQUERYADDFILERESULTS[] rgResults) { return VSConstants.S_OK; }
        public int OnAfterAddFilesEx(int cProjects, int cFiles, IVsProject[] rgpProjects, int[] rgFirstIndices, string[] rgpszMkDocuments, VSADDFILEFLAGS[] rgFlags) { return VSConstants.S_OK; }
        public int OnAfterAddDirectoriesEx(int cProjects, int cDirectories, IVsProject[] rgpProjects, int[] rgFirstIndices, string[] rgpszMkDocuments, VSADDDIRECTORYFLAGS[] rgFlags) { return VSConstants.S_OK; }
        public int OnAfterRemoveFiles(int cProjects, int cFiles, IVsProject[] rgpProjects, int[] rgFirstIndices, string[] rgpszMkDocuments, VSREMOVEFILEFLAGS[] rgFlags) { return VSConstants.S_OK; }
        public int OnAfterRemoveDirectories(int cProjects, int cDirectories, IVsProject[] rgpProjects, int[] rgFirstIndices, string[] rgpszMkDocuments, VSREMOVEDIRECTORYFLAGS[] rgFlags) { return VSConstants.S_OK; }
        public int OnQueryRenameFiles(IVsProject pProject, int cFiles, string[] rgszMkOldNames, string[] rgszMkNewNames, VSQUERYRENAMEFILEFLAGS[] rgFlags, VSQUERYRENAMEFILERESULTS[] pSummaryResult, VSQUERYRENAMEFILERESULTS[] rgResults) { return VSConstants.S_OK; }
        public int OnQueryRenameDirectories(IVsProject pProject, int cDirs, string[] rgszMkOldNames, string[] rgszMkNewNames, VSQUERYRENAMEDIRECTORYFLAGS[] rgFlags, VSQUERYRENAMEDIRECTORYRESULTS[] pSummaryResult, VSQUERYRENAMEDIRECTORYRESULTS[] rgResults) { return VSConstants.S_OK; }
        public int OnAfterRenameDirectories(int cProjects, int cDirs, IVsProject[] rgpProjects, int[] rgFirstIndices, string[] rgszMkOldNames, string[] rgszMkNewNames, VSRENAMEDIRECTORYFLAGS[] rgFlags)
        {
            try
            {
                // C++ のプロジェクトの「フィルター」はディスクのフォルダーではないので、ディスクにあるフォルダーの変更だけを見る
                if (RenameService.Busy || rgszMkOldNames == null || rgszMkNewNames == null) return VSConstants.S_OK;
                var opt = RenameService.Options;
                if (opt == null || opt.RenameMode != RenameMode.Auto) return VSConstants.S_OK;
                for (int i = 0; i < Math.Min(cDirs, rgszMkOldNames.Length); i++)
                {
                    string o = rgszMkOldNames[i], n = rgszMkNewNames[i];
                    if (string.IsNullOrEmpty(o) || string.IsNullOrEmpty(n) || !Directory.Exists(n)) continue;
                    var move = new RenameSync.Move { Old = o.TrimEnd('\\'), New = n.TrimEnd('\\') };
                    if (!RenameHub.IsOwn(move)) package.OnFolderRenamed(move.Old, move.New);
                }
            }
            catch (Exception ex) { KCppAssistPackage.Log("rename watcher (folder) failed: " + ex.Message); }
            return VSConstants.S_OK;
        }
        public int OnQueryAddDirectories(IVsProject pProject, int cDirectories, string[] rgpszMkDocuments, VSQUERYADDDIRECTORYFLAGS[] rgFlags, VSQUERYADDDIRECTORYRESULTS[] pSummaryResult, VSQUERYADDDIRECTORYRESULTS[] rgResults) { return VSConstants.S_OK; }
        public int OnQueryRemoveFiles(IVsProject pProject, int cFiles, string[] rgpszMkDocuments, VSQUERYREMOVEFILEFLAGS[] rgFlags, VSQUERYREMOVEFILERESULTS[] pSummaryResult, VSQUERYREMOVEFILERESULTS[] rgResults) { return VSConstants.S_OK; }
        public int OnQueryRemoveDirectories(IVsProject pProject, int cDirectories, string[] rgpszMkDocuments, VSQUERYREMOVEDIRECTORYFLAGS[] rgFlags, VSQUERYREMOVEDIRECTORYRESULTS[] pSummaryResult, VSQUERYREMOVEDIRECTORYRESULTS[] rgResults) { return VSConstants.S_OK; }
        public int OnAfterSccStatusChanged(int cProjects, int cFiles, IVsProject[] rgpProjects, int[] rgFirstIndices, string[] rgpszMkDocuments, uint[] rgdwSccStatus) { return VSConstants.S_OK; }
    }

    /// <summary>自分で変えた名前を覚えておき、そのあとに来る同じ変更の通知を除く。</summary>
    internal static class RenameHub
    {
        private static readonly object Gate = new object();
        private static readonly Dictionary<string, DateTime> Own = new Dictionary<string, DateTime>(StringComparer.OrdinalIgnoreCase);

        private static string Key(RenameSync.Move m) { return m.Old + "|" + m.New; }

        public static void Remember(RenameSync.Move m)
        {
            lock (Gate) Own[Key(m)] = DateTime.UtcNow;
        }

        /// <summary>自分で変えたもの(30 秒以内)なら true。別のスレッドからも呼べる。</summary>
        public static bool IsOwn(RenameSync.Move m)
        {
            lock (Gate)
            {
                DateTime now = DateTime.UtcNow;
                foreach (string k in Own.Where(kv => (now - kv.Value).TotalSeconds > 30).Select(kv => kv.Key).ToList()) Own.Remove(k);
                return Own.ContainsKey(Key(m));
            }
        }
    }

    /// <summary>
    /// 「フォルダーを開く」のフォルダー ビューでの名前変更を見つける。フォルダー ビューは、プロジェクトと違って名前変更を VS に知らせない。
    /// そこで「名前の変更」のコマンド(F2、右クリック)が実行されたときに、選ばれている 1 つだけを待つ。
    /// ディスクをいつも見張ることはしないので、VS の外(エクスプローラー、git、別のツール)での変更には反応しない。
    /// </summary>
    internal sealed class FolderViewRename
    {
        private static readonly TimeSpan EditTimeout = TimeSpan.FromMinutes(2);     // 名前を打ち終えるまで待つ長さ

        private readonly KCppAssistPackage package;
        private CommandEvents renameCommand;        // イベントを保つ(参照を持たないと、回収される)
        private FileSystemWatcher waiting;
        private int run;

        public FolderViewRename(KCppAssistPackage package) { this.package = package; }

        public void Hook(DTE dte)
        {
            ThreadHelper.ThrowIfNotOnUIThread();
            renameCommand = dte.Events.get_CommandEvents(VSConstants.GUID_VSStandardCommandSet97.ToString("B"), (int)VSConstants.VSStd97CmdID.Rename);
            renameCommand.BeforeExecute += (string g, int id, object ci, object co, ref bool cancel) =>
            {
                ThreadHelper.ThrowIfNotOnUIThread();
                try { Begin(); }
                catch (Exception ex) { KCppAssistPackage.Log("rename (folder view): " + ex.Message); }
            };
        }

        /// <summary>名前の変更が始まった。選ばれているファイル(フォルダー)の名前が変わるのを待つ。</summary>
        private void Begin()
        {
            ThreadHelper.ThrowIfNotOnUIThread();
            Stop();
            var opt = RenameService.Options;
            if (opt == null || opt.RenameMode != RenameMode.Auto || !opt.RenameWatchFiles || !IsFolderOpen()) return;
            string path = SelectedPath();
            if (path == null) { KCppAssistPackage.Log("rename (folder view): the selected item has no path"); return; }
            bool isDir = Directory.Exists(path);
            if (!isDir && !(File.Exists(path) && (RenameSync.IsHeader(path) || RenameSync.IsSource(path)))) return;

            int mine = run;
            var w = new FileSystemWatcher(Path.GetDirectoryName(path)) { NotifyFilter = isDir ? NotifyFilters.DirectoryName : NotifyFilters.FileName };
            w.Renamed += (s, e) =>
            {
                if (string.Equals(e.OldFullPath, path, StringComparison.OrdinalIgnoreCase)) OnRenamed(mine, path, e.FullPath, isDir);
            };
            w.EnableRaisingEvents = true;
            waiting = w;
            KCppAssistPackage.Log("rename (folder view): waiting for " + path);
            _ = package.JoinableTaskFactory.RunAsync(async () =>
            {
                await System.Threading.Tasks.Task.Delay(EditTimeout);
                await package.JoinableTaskFactory.SwitchToMainThreadAsync();
                if (mine == run) Stop();
            });
        }

        private void Stop()
        {
            ThreadHelper.ThrowIfNotOnUIThread();
            run++;
            if (waiting != null) { waiting.Dispose(); waiting = null; }
        }

        /// <summary>待っていたものの名前が変わった(監視のスレッドから呼ばれる)。</summary>
        private void OnRenamed(int mine, string oldPath, string newPath, bool isDir)
        {
            _ = package.JoinableTaskFactory.RunAsync(async () =>
            {
                try
                {
                    await package.JoinableTaskFactory.SwitchToMainThreadAsync();
                    if (mine != run) return;
                    Stop();
                    var move = new RenameSync.Move { Old = oldPath, New = newPath };
                    if (RenameService.Busy || RenameHub.IsOwn(move)) return;
                    if (isDir) package.OnFolderRenamed(oldPath, newPath);
                    else if (RenameSync.IsHeader(newPath) || RenameSync.IsSource(newPath)) package.OnFileRenamed(move);
                }
                catch (Exception ex) { KCppAssistPackage.Log("rename (folder view) failed: " + ex.Message); }
            });
        }

        private static bool IsFolderOpen()
        {
            ThreadHelper.ThrowIfNotOnUIThread();
            var sol = Package.GetGlobalService(typeof(SVsSolution)) as IVsSolution;
            object mode;
            return sol != null && ErrorHandler.Succeeded(sol.GetProperty((int)__VSPROPID7.VSPROPID_IsInOpenFolderMode, out mode)) && mode is bool && (bool)mode;
        }

        /// <summary>選ばれている 1 つの、ディスクのパス。取れなければ null。</summary>
        private static string SelectedPath()
        {
            ThreadHelper.ThrowIfNotOnUIThread();
            var sel = Package.GetGlobalService(typeof(SVsShellMonitorSelection)) as IVsMonitorSelection;
            if (sel == null) return null;
            IntPtr hierPtr = IntPtr.Zero, containerPtr = IntPtr.Zero;
            try
            {
                uint item;
                IVsMultiItemSelect multi;
                if (ErrorHandler.Failed(sel.GetCurrentSelection(out hierPtr, out item, out multi, out containerPtr)) || hierPtr == IntPtr.Zero) return null;
                var hier = System.Runtime.InteropServices.Marshal.GetObjectForIUnknown(hierPtr) as IVsHierarchy;
                string name;
                if (hier == null || ErrorHandler.Failed(hier.GetCanonicalName(item, out name)) || string.IsNullOrEmpty(name)) return null;
                name = name.TrimEnd('\\');
                return Path.IsPathRooted(name) && (File.Exists(name) || Directory.Exists(name)) ? name : null;
            }
            finally
            {
                if (hierPtr != IntPtr.Zero) System.Runtime.InteropServices.Marshal.Release(hierPtr);
                if (containerPtr != IntPtr.Zero) System.Runtime.InteropServices.Marshal.Release(containerPtr);
            }
        }
    }
}
