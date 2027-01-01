using System;
using System.Collections.Generic;
using System.ComponentModel.Composition;
using System.IO;
using System.Linq;
using System.Threading;
using System.Threading.Tasks;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Documents;
using System.Windows.Threading;
using Microsoft.VisualStudio;
using Microsoft.VisualStudio.Editor;
using Microsoft.VisualStudio.Language.Intellisense;
using Microsoft.VisualStudio.Language.Intellisense.AsyncCompletion;
using Microsoft.VisualStudio.OLE.Interop;
using Microsoft.VisualStudio.PlatformUI;
using Microsoft.VisualStudio.Shell;
using Microsoft.VisualStudio.Text;
using Microsoft.VisualStudio.Text.Editor;
using Microsoft.VisualStudio.Text.Operations;
using Microsoft.VisualStudio.TextManager.Interop;
using Microsoft.VisualStudio.Utilities;
using Constants = Microsoft.VisualStudio.OLE.Interop.Constants;

namespace KCppAssist
{
    /// <summary>範囲 for の下書きを描く層の定義。</summary>
    internal sealed class RangeForLayer
    {
        public const string Name = "KCppAssistRangeFor";

        [Export(typeof(AdornmentLayerDefinition))]
        [Name(Name)]
        [Order(After = PredefinedAdornmentLayers.Caret)]
        internal AdornmentLayerDefinition Definition = null;
    }

    /// <summary>「for (images」まで打つと、範囲 for の下書きを次の行に薄く出し、Tab で書く。</summary>
    [Export(typeof(IVsTextViewCreationListener))]
    [ContentType("C/C++")]
    [TextViewRole(PredefinedTextViewRoles.Document)]
    internal sealed class AutoRangeForListener : IVsTextViewCreationListener
    {
        [Import] internal IVsEditorAdaptersFactoryService Adapters { get; set; }
        [Import] internal ITextDocumentFactoryService Documents { get; set; }
        [Import] internal ITextUndoHistoryRegistry Undo { get; set; }
        [Import] internal IAsyncCompletionBroker AsyncCompletion { get; set; }
        [Import] internal ICompletionBroker Completion { get; set; }

        public void VsTextViewCreated(IVsTextView textViewAdapter)
        {
            ThreadHelper.ThrowIfNotOnUIThread();
            try
            {
                var view = Adapters.GetWpfTextView(textViewAdapter);
                if (view == null) return;
                var session = new AutoRangeForSession(view, this);
                IOleCommandTarget next;
                if (ErrorHandler.Succeeded(textViewAdapter.AddCommandFilter(session, out next))) session.Next = next;
            }
            catch (Exception ex) { KCppAssistPackage.Log("range for attach failed: " + ex); }
        }
    }

    internal sealed class AutoRangeForSession : IOleCommandTarget
    {
        private readonly IWpfTextView view;
        private readonly AutoRangeForListener owner;
        private readonly DispatcherTimer timer;
        private readonly string path;
        private bool shown;
        private int dismissed = -1;      // Esc で消したときの版。同じ版の間は、下書きを出さない(Tab は効く)
        public IOleCommandTarget Next;

        public AutoRangeForSession(IWpfTextView view, AutoRangeForListener owner)
        {
            this.view = view;
            this.owner = owner;
            ITextDocument doc;
            if (owner.Documents.TryGetTextDocument(view.TextBuffer, out doc)) path = doc.FilePath;
            timer = new DispatcherTimer(DispatcherPriority.ApplicationIdle, view.VisualElement.Dispatcher) { Interval = TimeSpan.FromMilliseconds(250) };
            timer.Tick += OnTick;
            view.Caret.PositionChanged += OnCaret;
            view.Closed += OnClosed;
        }

        private void OnClosed(object sender, EventArgs e)
        {
            timer.Stop();
            timer.Tick -= OnTick;
            view.Caret.PositionChanged -= OnCaret;
            view.Closed -= OnClosed;
        }

        private static bool Enabled { get { var o = IncludeService.Options; return o != null && o.AutoRangeFor; } }

        /// <summary>打っても、戻ってきても、キャレットは動く。「for (名前」の形の行でだけ、調べる。</summary>
        private void OnCaret(object sender, CaretPositionChangedEventArgs e)
        {
            try
            {
                timer.Stop();
                Hide();
                if (Enabled && path != null && AtFor() && view.TextSnapshot.Version.VersionNumber != dismissed) timer.Start();
            }
            catch (Exception ex) { KCppAssistPackage.Log("range for OnCaret failed: " + ex.Message); }
        }

        private bool AtFor()
        {
            if (!view.Selection.IsEmpty) return false;
            SnapshotPoint caret = view.Caret.Position.BufferPosition;
            ITextSnapshotLine line = caret.GetContainingLine();
            if (line.Length > 500) return false;
            string text = line.GetText();
            int open;
            string expr;
            return RangeForGen.Context(text.Substring(0, caret - line.Start), text.Substring(caret - line.Start), out open, out expr);
        }

        private async void OnTick(object sender, EventArgs e)
        {
            timer.Stop();
            try
            {
                if (!Enabled || !view.HasAggregateFocus || !AtFor()) return;
                ITextSnapshot snap = view.TextSnapshot;
                int caret = view.Caret.Position.BufferPosition.Position;
                string text = snap.GetText(), file = path, unit = Unit(text);
                string root = IncludeService.RootFor(file);
                var skip = IncludeService.SkipDirs(IncludeService.Options);
                var plan = await Task.Run(() =>
                {
                    IncludeService.Index.Refresh(root, skip, false);
                    return RangeForGen.Make(text, caret, false, unit, name => AutoMakeUniqueSession.ClassText(file, name));
                });
                await ThreadHelper.JoinableTaskFactory.SwitchToMainThreadAsync();
                // 調べている間に、打たれた・キャレットが動いた
                if (plan == null || view.IsClosed || view.TextSnapshot != snap || view.Caret.Position.BufferPosition.Position != caret) return;
                Show(plan);
            }
            catch (Exception ex) { KCppAssistPackage.Log("range for failed: " + ex); }
        }

        private string Unit(string text)
        {
            string fallback = view.Options.GetOptionValue(DefaultOptions.ConvertTabsToSpacesOptionId) ? new string(' ', Math.Max(1, view.Options.GetOptionValue(DefaultOptions.IndentSizeOptionId))) : "\t";
            return CppText.IndentUnit(text, fallback);
        }

        private void Show(RangeForGen.Plan plan)
        {
            Hide();
            var point = new SnapshotPoint(view.TextSnapshot, plan.Position);
            var line = view.GetTextViewLineContainingBufferPosition(point);
            if (line == null || line.VisibilityState == Microsoft.VisualStudio.Text.Formatting.VisibilityState.Unattached) return;
            var format = view.FormattedLineSource == null ? null : view.FormattedLineSource.DefaultTextProperties;
            var body = new TextBlock { Opacity = 0.75 };
            // 字下げは、for の行にそろえて見せる
            string shownText = ("for (" + plan.Text).Replace("\n" + plan.Indent, "\n").Replace("\r", "");
            body.Inlines.Add(new Run(shownText + "   "));
            body.Inlines.Add(new Run("Tab") { FontWeight = FontWeights.Bold });
            if (format != null)
            {
                body.FontFamily = format.Typeface.FontFamily;
                body.FontSize = format.FontRenderingEmSize;
            }
            body.SetResourceReference(TextBlock.ForegroundProperty, EnvironmentColors.ToolTipTextBrushKey);
            var box = new Border { Child = body, Padding = new Thickness(6, 2, 6, 2), BorderThickness = new Thickness(1), IsHitTestVisible = false };
            box.SetResourceReference(Border.BackgroundProperty, EnvironmentColors.ToolTipBrushKey);
            box.SetResourceReference(Border.BorderBrushProperty, EnvironmentColors.ToolTipBorderBrushKey);
            var span = new SnapshotSpan(point, 0);
            var start = point.GetContainingLine().Start + plan.Indent.Length;
            Canvas.SetLeft(box, Math.Max(0, line.GetCharacterBounds(start).Left - 7));      // 枠と余白の分だけ左へ
            Canvas.SetTop(box, line.Bottom + 1);
            view.GetAdornmentLayer(RangeForLayer.Name).AddAdornment(AdornmentPositioningBehavior.TextRelative, span.Start.GetContainingLine().Extent, null, box, null);
            shown = true;
        }

        private void Hide()
        {
            if (!shown) return;
            shown = false;
            view.GetAdornmentLayer(RangeForLayer.Name).RemoveAllAdornments();
        }

        public int QueryStatus(ref Guid group, uint count, OLECMD[] cmds, IntPtr text)
        {
            ThreadHelper.ThrowIfNotOnUIThread();
            return Next == null ? (int)Constants.OLECMDERR_E_NOTSUPPORTED : Next.QueryStatus(ref group, count, cmds, text);
        }

        public int Exec(ref Guid group, uint id, uint option, IntPtr input, IntPtr output)
        {
            ThreadHelper.ThrowIfNotOnUIThread();
            if (group == VSConstants.VSStd2K)
            {
                try
                {
                    if (id == (uint)VSConstants.VSStd2KCmdID.TAB && Enabled && path != null && AtFor() && Accept()) return VSConstants.S_OK;
                    if (id == (uint)VSConstants.VSStd2KCmdID.CANCEL && shown)
                    {
                        dismissed = view.TextSnapshot.Version.VersionNumber;
                        Hide();
                    }
                }
                catch (Exception ex) { KCppAssistPackage.Log("range for key failed: " + ex); }
            }
            return Next == null ? (int)Constants.OLECMDERR_E_NOTSUPPORTED : Next.Exec(ref group, id, option, input, output);
        }

        /// <summary>Tab。下書きが出ていなくても(一度離れて戻ってきた・型が分からない)、ここで調べて書く。</summary>
        private bool Accept()
        {
            string word = WordBeforeCaret();
            string picked = PickedCompletion();
            // 一覧で別の名前を選んでいる。Tab は一覧に残す
            if (picked != null && picked != word) return false;
            ITextSnapshot snap = view.TextSnapshot;
            int caret = view.Caret.Position.BufferPosition.Position;
            string text = snap.GetText();
            var plan = RangeForGen.Make(text, caret, true, Unit(text), name => AutoMakeUniqueSession.ClassText(path, name));
            if (plan == null) return false;
            timer.Stop();
            Hide();
            try
            {
                var session = owner.AsyncCompletion.GetSession(view);
                if (session != null) session.Dismiss();
                owner.Completion.DismissAllSessions(view);
            }
            catch (Exception swallowed) { Safe.Ignore(swallowed); }
            var edits = new List<Tuple<int, int, string>> { Tuple.Create(plan.Position, plan.Length, plan.Text) };
            if (!SymbolService.ApplyEdits(snap, edits, owner.Undo, L.T("K-Cpp: 範囲 for を書く"))) return false;
            view.Caret.MoveTo(new SnapshotPoint(view.TextSnapshot, plan.Position + plan.Caret));
            view.Caret.EnsureVisible();
            KCppAssistPackage.Log("range for: written");
            return true;
        }

        private string WordBeforeCaret()
        {
            SnapshotPoint caret = view.Caret.Position.BufferPosition;
            int s = caret.Position;
            while (s > 0 && CppText.IsId(caret.Snapshot[s - 1])) s--;
            return caret.Snapshot.GetText(s, caret.Position - s);
        }

        /// <summary>補完の一覧で選ばれている名前。一覧が出ていなければ null。</summary>
        private string PickedCompletion()
        {
            try
            {
                var session = owner.AsyncCompletion.GetSession(view);
                if (session != null && !session.IsDismissed)
                {
                    var item = session.GetComputedItems(CancellationToken.None).SelectedItem;
                    if (item != null) return item.InsertText;
                }
                var old = owner.Completion.GetSessions(view).FirstOrDefault(s => !s.IsDismissed && s.SelectedCompletionSet != null);
                var status = old == null ? null : old.SelectedCompletionSet.SelectionStatus;
                if (status != null && status.IsSelected && status.Completion != null) return status.Completion.InsertionText;
            }
            catch (Exception swallowed) { Safe.Ignore(swallowed); }
            return null;
        }
    }
}
