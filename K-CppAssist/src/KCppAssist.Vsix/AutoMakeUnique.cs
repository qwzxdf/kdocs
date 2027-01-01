using System;
using System.ComponentModel.Composition;
using System.IO;
using System.Linq;
using System.Threading.Tasks;
using System.Windows.Threading;
using Microsoft.VisualStudio.Language.Intellisense;
using Microsoft.VisualStudio.Language.Intellisense.AsyncCompletion;
using Microsoft.VisualStudio.Shell;
using Microsoft.VisualStudio.Text;
using Microsoft.VisualStudio.Text.Editor;
using Microsoft.VisualStudio.Text.Operations;
using Microsoft.VisualStudio.Utilities;

namespace KCppAssist
{
    /// <summary>
    /// 「x_ = std::make_u」まで打って少し止まると、x_ が std::unique_ptr&lt;T&gt; なら「nique&lt;T&gt;(」まで書く。
    /// T のコンストラクターがどれも引数を受け取らないなら「);」まで書く。
    /// </summary>
    [Export(typeof(IWpfTextViewCreationListener))]
    [ContentType("C/C++")]
    [TextViewRole(PredefinedTextViewRoles.Document)]
    internal sealed class AutoMakeUniqueListener : IWpfTextViewCreationListener
    {
        [Import] internal ITextDocumentFactoryService Documents { get; set; }
        [Import] internal ITextUndoHistoryRegistry Undo { get; set; }
        [Import] internal IAsyncCompletionBroker AsyncCompletion { get; set; }
        [Import] internal ICompletionBroker Completion { get; set; }

        public void TextViewCreated(IWpfTextView view)
        {
            try { new AutoMakeUniqueSession(view, this); }
            catch (Exception ex) { KCppAssistPackage.Log("auto make_unique attach failed: " + ex); }
        }
    }

    internal sealed class AutoMakeUniqueSession
    {
        private readonly IWpfTextView view;
        private readonly AutoMakeUniqueListener owner;
        private readonly DispatcherTimer timer;
        private string path;

        public AutoMakeUniqueSession(IWpfTextView view, AutoMakeUniqueListener owner)
        {
            this.view = view;
            this.owner = owner;
            ITextDocument doc;
            if (owner.Documents.TryGetTextDocument(view.TextBuffer, out doc)) path = doc.FilePath;
            // 打ち続けている間(make_unique を自分で打っている)は書かないように、少し待つ
            timer = new DispatcherTimer(DispatcherPriority.ApplicationIdle, view.VisualElement.Dispatcher) { Interval = TimeSpan.FromMilliseconds(300) };
            timer.Tick += OnTick;
            view.TextBuffer.Changed += OnChanged;
            view.Closed += OnClosed;
        }

        private void OnClosed(object sender, EventArgs e)
        {
            timer.Stop();
            timer.Tick -= OnTick;
            view.TextBuffer.Changed -= OnChanged;
            view.Closed -= OnClosed;
        }

        private static bool Enabled { get { var o = IncludeService.Options; return o != null && o.AutoMakeUnique; } }

        private void OnChanged(object sender, TextContentChangedEventArgs e)
        {
            try
            {
                timer.Stop();
                if (!Enabled) return;
                string tag = e.EditTag as string;
                if (tag != null && tag.StartsWith("K-CppAssist", StringComparison.Ordinal)) return;        // 拡張が自分で書いた
                // 打った文字か、補完の確定(make_unique)だけ。消したとき(Ctrl+Z を含む)は、書かない
                if (e.Changes.Count != 1) return;
                string ins = e.Changes[0].NewText;
                if (ins.Length == 0 || ins.Length > "make_unique".Length) return;
                timer.Start();
            }
            catch (Exception ex) { KCppAssistPackage.Log("auto make_unique OnChanged failed: " + ex.Message); }
        }

        private async void OnTick(object sender, EventArgs e)
        {
            timer.Stop();
            if (!Enabled || path == null || !view.HasAggregateFocus) return;
            try { await TryAsync(); }
            catch (Exception ex) { KCppAssistPackage.Log("auto make_unique failed: " + ex); }
        }

        private async Task TryAsync()
        {
            ITextSnapshot snap = view.TextSnapshot;
            int caret = view.Caret.Position.BufferPosition.TranslateTo(snap, PointTrackingMode.Positive).Position;
            string text = snap.GetText();
            if (!MakeUniqueGen.Candidate(text, caret)) return;

            string file = path;
            string root = IncludeService.RootFor(file);
            var skip = IncludeService.SkipDirs(IncludeService.Options);
            var plan = await Task.Run(() =>
            {
                IncludeService.Index.Refresh(root, skip, false);
                return MakeUniqueGen.Make(text, caret, name => ClassText(file, name));
            });
            await ThreadHelper.JoinableTaskFactory.SwitchToMainThreadAsync();
            if (plan == null || view.IsClosed) return;
            // 調べている間に、打たれた・キャレットが動いた
            if (view.TextSnapshot.Version.VersionNumber != snap.Version.VersionNumber
                || view.Caret.Position.BufferPosition.Position != caret) return;

            // make_u の補完の一覧が出ていると、次の Enter や「(」で二重に入るので閉じる
            try
            {
                var session = owner.AsyncCompletion.GetSession(view);
                if (session != null) session.Dismiss();
                owner.Completion.DismissAllSessions(view);
            }
            catch (Exception swallowed) { Safe.Ignore(swallowed); }

            var edits = new System.Collections.Generic.List<Tuple<int, int, string>> { Tuple.Create(plan.Position, 0, plan.Text) };
            if (SymbolService.ApplyEdits(snap, edits, owner.Undo, L.T("K-Cpp: make_unique を書く")))
            {
                view.Caret.MoveTo(new SnapshotPoint(view.TextSnapshot, plan.Position + plan.Text.Length));
                KCppAssistPackage.Log("auto make_unique: " + plan.Type + (plan.Closed ? " (closed)" : ""));
            }
        }

        /// <summary>name を定義しているヘッダーが、索引で 1 つに決まるときの、その文字(開いていれば、保存前のもの)。</summary>
        internal static string ClassText(string curPath, string name)
        {
            var files = IncludeService.Index.Lookup(name).Where(f => !string.Equals(f, curPath, StringComparison.OrdinalIgnoreCase)).ToList();
            if (files.Count != 1) return null;
            try
            {
                string text = CallCheckHub.OpenText(files[0]) ?? File.ReadAllText(files[0]);
                return CallCheck.DefinesClass(text, name) ? text : null;
            }
            catch (Exception ex)
            {
                KCppAssistPackage.Log("auto make_unique: read failed: " + ex.Message);
                return null;
            }
        }
    }
}
