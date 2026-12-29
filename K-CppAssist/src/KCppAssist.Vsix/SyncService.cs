using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Text.RegularExpressions;
using EnvDTE;
using Microsoft.VisualStudio;
using Microsoft.VisualStudio.Editor;
using Microsoft.VisualStudio.Language.Intellisense.AsyncCompletion;
using Microsoft.VisualStudio.Shell;
using Microsoft.VisualStudio.Shell.Interop;
using Microsoft.VisualStudio.Text;
using Microsoft.VisualStudio.Text.Editor;
using Microsoft.VisualStudio.Text.Operations;
using Microsoft.VisualStudio.TextManager.Interop;

namespace KCppAssist
{
    /// <summary>ヘッダーの宣言と cpp の定義で、引数を合わせる仕事のうち、Alt+G と自動で共通の部分(相手のファイル探し、編集の適用)。</summary>
    internal static class SyncService
    {
        public const string EditTag = "K-CppAssist.Sync";

        private static readonly string[] SourceExt = { ".cpp", ".cc", ".cxx", ".c++" };
        private static readonly string[] HeaderExt = { ".h", ".hpp", ".hh", ".hxx" };

        public sealed class Target
        {
            public string File;
            public string Text;
            public FunctionScan.Sig Sig;
            public int Score;               // SyncPlan.Counterpart の点(0 は相手になれない)
            public ITextBuffer Buffer;      // エディターで開いているとき。閉じていれば null
            public string Inner { get { return Sig.Inner(Text); } }
        }

        internal static OptionsPage Options { get { return IncludeService.Options; } }

        /// <summary>wantDefinition が true なら cpp(か、同じヘッダー)の定義、false ならヘッダーの宣言になりそうなファイルの一覧。ファイルの中身は読まない。</summary>
        public static List<string> Candidates(string path, string cls, string root, bool wantDefinition, OptionsPage opt)
        {
            var files = new List<string>();
            string dir = Path.GetDirectoryName(path);
            string stem = Path.GetFileNameWithoutExtension(path);
            if (wantDefinition)
            {
                if (IncludeService.IsHeader(path)) files.Add(path);
                var same = SourceExt.Select(e => Path.Combine(dir, stem + e)).Where(File.Exists).ToList();
                files.AddRange(same);
                if (same.Count == 0 && cls != null) files.AddRange(FindSources(root, cls, IncludeService.SkipDirs(opt)));
            }
            else
            {
                if (IncludeService.IsHeader(path)) files.Add(path);
                files.AddRange(HeaderExt.Select(e => Path.Combine(dir, stem + e)).Where(File.Exists));
                if (cls != null) files.AddRange(IncludeService.Index.Lookup(cls));
            }
            return files.Distinct(StringComparer.OrdinalIgnoreCase).ToList();
        }

        private static readonly object findGate = new object();
        private static readonly Dictionary<string, Tuple<DateTime, List<string>>> findCache = new Dictionary<string, Tuple<DateTime, List<string>>>(StringComparer.OrdinalIgnoreCase);

        /// <summary>
        /// root の下の cpp から、「cls::」を含むものを探す(最大 5000 ファイルまで読む)。
        /// 引数の自動合わせは打つたびに呼ぶので、結果を 20 秒だけ覚える(見つからなかったときも覚える)。
        /// </summary>
        private static List<string> FindSources(string root, string cls, ISet<string> skip)
        {
            string key = root + "|" + cls;
            lock (findGate)
            {
                Tuple<DateTime, List<string>> hit;
                if (findCache.TryGetValue(key, out hit) && (DateTime.UtcNow - hit.Item1).TotalSeconds < 20 && (hit.Item2.Count == 0 || hit.Item2.All(File.Exists)))
                    return new List<string>(hit.Item2);
            }
            var found = FindSourcesCore(root, cls, skip);
            // 見つからなかった結果も覚える(ヘッダーを打つたびに、cpp を最大 5000 個読み直さないため)
            lock (findGate)
            {
                if (findCache.Count > 64) findCache.Clear();
                findCache[key] = Tuple.Create(DateTime.UtcNow, new List<string>(found));
            }
            return found;
        }

        private static List<string> FindSourcesCore(string root, string cls, ISet<string> skip)
        {
            var found = new List<string>();
            if (string.IsNullOrEmpty(root) || !Directory.Exists(root)) return found;
            var re = new Regex(@"\b" + Regex.Escape(cls) + @"\s*::");
            var stack = new Stack<string>();
            stack.Push(root);
            int read = 0;
            while (stack.Count > 0 && read < 5000)
            {
                string dir = stack.Pop();
                try
                {
                    foreach (string f in Directory.GetFiles(dir))
                    {
                        if (!SourceExt.Contains(Path.GetExtension(f).ToLowerInvariant())) continue;
                        read++;
                        try { if (re.IsMatch(File.ReadAllText(f))) found.Add(f); } catch (Exception swallowed) { Safe.Ignore(swallowed); }
                    }
                    foreach (string d in Directory.GetDirectories(dir))
                    {
                        string leaf = Path.GetFileName(d);
                        if (!skip.Contains(leaf) && !leaf.StartsWith("cmake-build", StringComparison.OrdinalIgnoreCase)) stack.Push(d);
                    }
                }
                catch (Exception swallowed) { Safe.Ignore(swallowed); }
            }
            return found;
        }

        /// <summary>files の中から、edited の相手になれる宣言(か定義)を集める。開いているファイルは、エディターの文字を読む。</summary>
        public static List<Target> FindTargets(IEnumerable<string> files, bool wantDefinition, FunctionScan.Sig edited, IVsEditorAdaptersFactoryService adapters)
        {
            ThreadHelper.ThrowIfNotOnUIThread();
            var list = new List<Target>();
            foreach (string f in files)
            {
                ITextBuffer buf = OpenBuffer(f, adapters);
                string text;
                System.Text.Encoding enc;
                try { text = buf != null ? buf.CurrentSnapshot.GetText() : RenameSync.ReadKeepingEncoding(f, out enc); }
                catch (Exception) { continue; }
                foreach (var s in edited.Name[0] == '~' ? FunctionScan.ScanWithDestructors(text) : FunctionScan.Scan(text))
                {
                    int score = SyncPlan.Counterpart(s, edited, wantDefinition);
                    if (score > 0) list.Add(new Target { File = f, Text = text, Sig = s, Buffer = buf, Score = score });
                }
            }
            return list;
        }

        /// <summary>エディターで開いているファイルの文字列バッファー。開いていなければ null。</summary>
        public static ITextBuffer OpenBuffer(string path, IVsEditorAdaptersFactoryService adapters)
        {
            ThreadHelper.ThrowIfNotOnUIThread();
            try
            {
                IVsUIHierarchy hier; uint id; IVsWindowFrame frame;
                if (!VsShellUtilities.IsDocumentOpen(ServiceProvider.GlobalProvider, path, Guid.Empty, out hier, out id, out frame) || frame == null) return null;
                IVsTextView tv = VsShellUtilities.GetTextView(frame);
                IWpfTextView w = tv == null ? null : adapters.GetWpfTextView(tv);
                return w == null ? null : w.TextBuffer;
            }
            catch (Exception) { return null; }
        }

        /// <summary>
        /// エディターで開いていない相手 t を、開かずにファイルの上で書き換えて保存する。書き換えたあとの文字を返す。
        /// 開くと、エディターを作って元のタブへ戻るまで画面が止まる。文字コードと BOM は元のまま。
        /// どこかで開いている、読んだときから変わっている、書けない(読み取り専用など)ときは null(呼ぶ側が、開いて書き換える)。
        /// </summary>
        public static async System.Threading.Tasks.Task<string> WriteClosedAsync(Target t, List<Tuple<int, int, string>> edits)
        {
            await ThreadHelper.JoinableTaskFactory.SwitchToMainThreadAsync();
            try { if (t.Buffer != null || new RunningDocumentTable(ServiceProvider.GlobalProvider).FindDocument(t.File) != null) return null; }
            catch (Exception swallowed) { Safe.Ignore(swallowed); return null; }
            string result = await System.Threading.Tasks.Task.Run(() =>
            {
                try
                {
                    System.Text.Encoding enc;
                    string text = RenameSync.ReadKeepingEncoding(t.File, out enc);
                    if (text != t.Text) return null;
                    foreach (var e in edits.OrderByDescending(x => x.Item1)) text = text.Substring(0, e.Item1) + e.Item3 + text.Substring(e.Item1 + e.Item2);
                    if (enc.GetString(enc.GetBytes(text)) != text) return null;         // この文字コードでは書けない文字がある
                    RenameSync.WriteKeepingEncoding(t.File, text, enc);
                    return text;
                }
                catch (Exception ex) { KCppAssistPackage.Log("sync: write closed file failed " + t.File + ": " + ex.Message); return null; }
            });
            await ThreadHelper.JoinableTaskFactory.SwitchToMainThreadAsync();
            if (result != null) KCppAssistPackage.Log("sync: wrote closed file " + Path.GetFileName(t.File));
            return result;
        }

        /// <summary>ファイルを開いて(開いていなければ)、文字列バッファーを返す。</summary>
        public static ITextBuffer OpenForEdit(string path, IVsEditorAdaptersFactoryService adapters)
        {
            ThreadHelper.ThrowIfNotOnUIThread();
            ITextBuffer buf = OpenBuffer(path, adapters);
            if (buf != null) return buf;
            IVsUIHierarchy hier; uint id; IVsWindowFrame frame;
            VsShellUtilities.OpenDocument(ServiceProvider.GlobalProvider, path, Guid.Empty, out hier, out id, out frame);
            IVsTextView tv = frame == null ? null : VsShellUtilities.GetTextView(frame);
            IWpfTextView w = tv == null ? null : adapters.GetWpfTextView(tv);
            return w == null ? null : w.TextBuffer;
        }

        /// <summary>括弧の中身を置き換える。1 回の Undo。</summary>
        public static void Replace(ITextBuffer buffer, int start, int length, string text, ITextUndoHistoryRegistry undo, string description, bool box = true)
        {
            ITextUndoHistory history = null;
            if (undo != null) { try { undo.TryGetHistory(buffer, out history); } catch (Exception swallowed) { Safe.Ignore(swallowed); } }
            using (var tx = history == null ? null : history.CreateTransaction(description))
            {
                using (var edit = buffer.CreateEdit(EditOptions.None, null, EditTag))
                {
                    edit.Replace(start, length, text);
                    edit.Apply();
                }
                if (tx != null) tx.Complete();
            }
            if (box) ChangeBoxes.MarkInsert(buffer, start, text);
        }

        /// <summary>text を position に挿入する。1 回の Undo。自動合わせが書き戻さないよう、同じ目印を付ける。</summary>
        public static void Insert(ITextBuffer buffer, int position, string text, ITextUndoHistoryRegistry undo, string description)
        {
            ITextUndoHistory history = null;
            if (undo != null) { try { undo.TryGetHistory(buffer, out history); } catch (Exception swallowed) { Safe.Ignore(swallowed); } }
            using (var tx = history == null ? null : history.CreateTransaction(description))
            {
                using (var edit = buffer.CreateEdit(EditOptions.None, null, EditTag))
                {
                    edit.Insert(position, text);
                    edit.Apply();
                }
                if (tx != null) tx.Complete();
            }
            ChangeBoxes.MarkInsert(buffer, position, text);
        }

        /// <summary>(位置, 置き換える長さ, 文字)の編集を、同じスナップショットの位置で、まとめて 1 回の Undo で適用する。</summary>
        public static void ApplyEdits(ITextBuffer buffer, List<Tuple<int, int, string>> edits, ITextUndoHistoryRegistry undo, string description)
        {
            ITextUndoHistory history = null;
            if (undo != null) { try { undo.TryGetHistory(buffer, out history); } catch (Exception swallowed) { Safe.Ignore(swallowed); } }
            using (var tx = history == null ? null : history.CreateTransaction(description))
            {
                using (var edit = buffer.CreateEdit(EditOptions.None, null, EditTag))
                {
                    foreach (var e in edits.OrderByDescending(x => x.Item1)) edit.Replace(e.Item1, e.Item2, e.Item3);
                    edit.Apply();
                }
                if (tx != null) tx.Complete();
            }
            ChangeBoxes.Mark(buffer, ChangeBoxes.Resulting(edits));
        }

        /// <summary>関数 src の戻り値の型と const を、相手 t に写す編集。もう合っていれば空。</summary>
        public static List<Tuple<int, int, string>> HeadEdits(string srcText, FunctionScan.Sig src, Target t)
        {
            return new[] { ReturnSync.PlanType(srcText, src, t.Text, t.Sig), ReturnSync.PlanConst(t.Text, t.Sig, src.IsConst) }
                .Where(e => e != null).OrderBy(e => e.Item1).ToList();
        }

        public static void ApplyHead(Target t, List<Tuple<int, int, string>> edits, ITextUndoHistoryRegistry undo)
        {
            ApplyEdits(t.Buffer, edits, undo, L.T("K-Cpp: 戻り値を合わせる"));
        }

        /// <summary>ApplyHead のあとの相手の行を、小窓に出す。</summary>
        public static void PeekHead(IWpfTextView view, int anchor, Target t, List<Tuple<int, int, string>> edits, string after = null)
        {
            int open = t.Sig.Open + edits.Where(e => e.Item1 < t.Sig.Open).Sum(e => e.Item3.Length - e.Item2);
            var spans = ChangeBoxes.Resulting(edits);
            // 型を優先して目立たせる。const を外しただけのときは、目立たせる文字がない
            int s = spans.Count > 0 ? spans[0].Item1 : edits[0].Item1, n = spans.Count > 0 ? spans[0].Item2 : 0;
            SyncPeek.ShowTarget(view, anchor, t.File, after ?? t.Buffer.CurrentSnapshot.GetText(), open, s, n);
        }

        /// <summary>a を b に変える、最小の置き換え 1 つ(前と後ろの同じ部分は残す)。同じなら空の一覧。</summary>
        public static List<Tuple<int, int, string>> Diff(string a, string b)
        {
            var list = new List<Tuple<int, int, string>>();
            if (a == b) return list;
            int p = 0;
            while (p < a.Length && p < b.Length && a[p] == b[p]) p++;
            int sa = a.Length, sb = b.Length;
            while (sa > p && sb > p && a[sa - 1] == b[sb - 1]) { sa--; sb--; }
            list.Add(Tuple.Create(p, sa - p, b.Substring(p, sb - p)));
            return list;
        }

        /// <summary>補完リストが出ている、ビルド中、エディターにフォーカスがない、のどれか。</summary>
        public static bool IsBusy(IWpfTextView view, IAsyncCompletionBroker completion)
        {
            ThreadHelper.ThrowIfNotOnUIThread();
            if (!view.HasAggregateFocus) return true;
            try { if (completion != null && completion.IsCompletionActive(view)) return true; } catch (Exception swallowed) { Safe.Ignore(swallowed); }
            try
            {
                var dte = (DTE)Package.GetGlobalService(typeof(DTE));
                if (dte != null && dte.Solution.SolutionBuild.BuildState == vsBuildState.vsBuildStateInProgress) return true;
            }
            catch (Exception swallowed) { Safe.Ignore(swallowed); }
            return false;
        }

        public static bool SameKeys(List<string> a, List<string> b) { return SyncPlan.SameKeys(a, b); }
    }
}
