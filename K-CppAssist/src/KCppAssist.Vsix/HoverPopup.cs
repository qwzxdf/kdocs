using System;
using System.Collections.Generic;
using System.ComponentModel.Composition;
using System.Linq;
using System.Runtime.CompilerServices;
using System.Threading;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Controls.Primitives;
using System.Windows.Documents;
using System.Windows.Input;
using System.Windows.Media;
using System.Windows.Threading;
using Microsoft.VisualStudio.Imaging;
using Microsoft.VisualStudio.Language.Intellisense;
using Microsoft.VisualStudio.PlatformUI;
using Microsoft.VisualStudio.Shell;
using Microsoft.VisualStudio.Text;
using Microsoft.VisualStudio.Text.Adornments;
using Microsoft.VisualStudio.Utilities;

namespace KCppAssist
{
    /// <summary>
    /// VS 標準のホバー(Quick Info)を横長にして、namespace を省く。自分では何も説明を出さず、VS が組み立てたウィンドウの中の文字を、
    /// 出た直後に並べ直す。文字・色・リンクは VS が作った物をそのまま使うので、見た目は変わらない。
    /// </summary>
    [Export(typeof(IAsyncQuickInfoSourceProvider))]
    [Name("K-CppAssist hover layout")]
    [ContentType("C/C++")]
    [Order(After = "default")]
    internal sealed class HoverPopupProvider : IAsyncQuickInfoSourceProvider
    {
        public IAsyncQuickInfoSource TryCreateQuickInfoSource(ITextBuffer textBuffer) { return new HoverPopupSource(); }
    }

    internal sealed class HoverPopupSource : IAsyncQuickInfoSource
    {
        public void Dispose() { }

        public System.Threading.Tasks.Task<QuickInfoItem> GetQuickInfoItemAsync(IAsyncQuickInfoSession session, CancellationToken cancellationToken)
        {
            if (!session.Properties.ContainsProperty(typeof(HoverPopupSource)))
            {
                session.Properties[typeof(HoverPopupSource)] = this;
                session.StateChanged += OnStateChanged;
            }
            return System.Threading.Tasks.Task.FromResult<QuickInfoItem>(null);
        }

        private static void OnStateChanged(object sender, QuickInfoSessionStateChangedEventArgs e)
        {
            var session = (IAsyncQuickInfoSession)sender;
            if (e.NewState == QuickInfoSessionState.Dismissed) { session.StateChanged -= OnStateChanged; return; }
            if (e.NewState != QuickInfoSessionState.Visible) return;
            Dispatcher ui = Application.Current == null ? null : Application.Current.Dispatcher;
            if (ui == null) return;
            // ふつうは、この時点でウィンドウができている(ちらつかない)。まだなら、並べ終わってから直す
            if (ui.CheckAccess() && HoverPopup.Apply(session)) return;
#pragma warning disable VSTHRD001, VSTHRD110
            ui.BeginInvoke(DispatcherPriority.Loaded, new Action(() => { if (session.State == QuickInfoSessionState.Visible) HoverPopup.Apply(session); }));
#pragma warning restore VSTHRD001, VSTHRD110
        }
    }

    internal static class HoverPopup
    {
        /// <summary>1 つの宣言。VS が作った文字の部品(Inline)を、順に覚えておく。</summary>
        private sealed class Part
        {
            public TextBlock Block;
            public List<Inline> Inlines;
            public List<string> Kinds, Texts;
        }

        private sealed class Widened { public double Width; }
        private static readonly ConditionalWeakTable<Popup, Widened> widened = new ConditionalWeakTable<Popup, Widened>();

        /// <summary>session のウィンドウを見つけて直す。まだ見つからなければ false。</summary>
        public static bool Apply(IAsyncQuickInfoSession session)
        {
            try
            {
                var o = SyncService.Options;
                if (o == null || session.Content == null) return true;
                var texts = new List<ClassifiedTextElement>();
                foreach (object item in session.Content) Collect(item, texts);
                if (texts.Count == 0) return true;

                foreach (PresentationSource source in PresentationSource.CurrentSources)
                {
                    var root = source.RootVisual as FrameworkElement;
                    Popup popup = root == null ? null : LogicalTreeHelper.GetParent(root) as Popup;
                    if (popup == null) continue;
                    var blocks = new List<TextBlock>();
                    Find(root, blocks);
                    var parts = Match(texts, blocks);
                    if (parts == null) continue;
                    Rebuild(root, popup, parts, o);
                    return true;
                }
            }
            catch (Exception ex) { KCppAssistPackage.Log("hover: " + ex.Message); return true; }
            return false;
        }

        private static void Collect(object item, List<ClassifiedTextElement> texts)
        {
            var text = item as ClassifiedTextElement;
            if (text != null) { texts.Add(text); return; }
            var container = item as ContainerElement;
            if (container != null) foreach (object e in container.Elements) Collect(e, texts);
        }

        private static void Find<T>(DependencyObject o, List<T> found) where T : DependencyObject
        {
            var t = o as T;
            if (t != null) found.Add(t);
            int n = VisualTreeHelper.GetChildrenCount(o);
            for (int i = 0; i < n; i++) Find(VisualTreeHelper.GetChild(o, i), found);
        }

        private static string TextOf(Inline inline)
        {
            var run = inline as Run;
            if (run != null) return run.Text;
            var span = inline as System.Windows.Documents.Span;
            return span == null ? null : string.Concat(span.Inlines.Select(TextOf));
        }

        /// <summary>VS の部品と 1 つずつ対応する TextBlock を探す。どれかが見つからなければ、別のウィンドウなので null。</summary>
        private static List<Part> Match(List<ClassifiedTextElement> texts, List<TextBlock> blocks)
        {
            var parts = new List<Part>();
            foreach (ClassifiedTextElement text in texts)
            {
                var runs = text.Runs.ToList();
                TextBlock block = blocks.FirstOrDefault(b => b.Inlines.Count == runs.Count
                    && b.Inlines.Zip(runs, (i, r) => HoverText.Clean(TextOf(i)) == HoverText.Clean(r.Text)).All(same => same));
                if (block == null) return null;
                blocks.Remove(block);
                parts.Add(new Part { Block = block, Inlines = block.Inlines.ToList(), Kinds = runs.Select(r => r.ClassificationTypeName).ToList(), Texts = runs.Select(r => r.Text).ToList() });
            }
            return parts;
        }

        private static void Rebuild(FrameworkElement root, Popup popup, List<Part> parts, OptionsPage o)
        {
            Widen(popup, o.HoverWidthPercent);
            foreach (Part p in parts) Fill(p, o.HoverOmitNamespace);
            Part decl = parts.FirstOrDefault(p => HoverText.HasOmission(p.Kinds, p.Texts));
            Fit(root, popup, parts);
            if (decl != null) AddToggle(root, popup, parts, decl.Block, o);
        }

        private static void Widen(Popup popup, int percent)
        {
            double now = popup.MaxWidth;
            if (percent <= 100 || double.IsInfinity(now) || double.IsNaN(now)) return;
            Widened last;
            if (widened.TryGetValue(popup, out last)) { if (last.Width == now) return; }       // 同じウィンドウを、もう一度広げない
            else { last = new Widened(); widened.Add(popup, last); }
            last.Width = now * Math.Min(percent, 400) / 100.0;
            popup.MaxWidth = last.Width;
        }

        /// <summary>部品の中の、文字を持っている 1 つ(リンクなら、その中の文字)。</summary>
        private static Run Leaf(Inline inline)
        {
            while (inline is System.Windows.Documents.Span) inline = ((System.Windows.Documents.Span)inline).Inlines.Count == 1 ? ((System.Windows.Documents.Span)inline).Inlines.FirstInline : null;
            return inline as Run;
        }

        /// <summary>部品を、省く・省かないに合わせて並べ直す。</summary>
        private static void Fill(Part p, bool omit)
        {
            string[] plan = HoverText.Plan(p.Kinds, p.Texts, omit);
            var show = new List<Inline>();
            for (int i = 0; i < plan.Length; i++)
            {
                if (plan[i] == null) continue;
                Run leaf = Leaf(p.Inlines[i]);
                if (leaf != null && leaf.Text != plan[i]) leaf.Text = plan[i];      // 部品はそのまま、文字だけ替える(色とリンクが残る)
                show.Add(p.Inlines[i]);
            }
            if (show.SequenceEqual(p.Block.Inlines)) return;
            p.Block.Inlines.Clear();
            p.Block.Inlines.AddRange(show);
        }

        /// <summary>折り返すほど長い宣言が、左のアイコンの下の行へ落ちないように、アイコンの分だけ幅を引く。</summary>
        private static void Fit(FrameworkElement root, Popup popup, List<Part> parts)
        {
            if (double.IsInfinity(popup.MaxWidth) || double.IsNaN(popup.MaxWidth)) return;
            foreach (Part p in parts)
            {
                var row = VisualTreeHelper.GetParent(p.Block) as WrapPanel;
                var items = Ancestor(p.Block, "WpfToolTipItemsControl");
                if (row == null || items == null || root.ActualWidth <= 0) continue;
                double scale = items.TransformToAncestor(root).TransformBounds(new Rect(0, 0, 100, 1)).Width / 100;
                var frame = Ancestor(items, "WpfToolTipControl") ?? items;
                double edge = frame.TransformToAncestor(root).Transform(new Point(0, 0)).X * 2 + (frame.ActualWidth - items.ActualWidth) * scale;
                double others = 0;
                foreach (UIElement c in row.Children)
                {
                    if (c == p.Block) continue;
                    c.Measure(new Size(double.PositiveInfinity, double.PositiveInfinity));
                    others += c.DesiredSize.Width;
                }
                double room = (popup.MaxWidth - edge) / scale - others - 1;
                if (room > 100) p.Block.MaxWidth = room;
            }
        }

        private static FrameworkElement Ancestor(DependencyObject o, string typeName)
        {
            while (o != null && o.GetType().Name != typeName) o = VisualTreeHelper.GetParent(o);
            return o as FrameworkElement;
        }

        /// <summary>いちばん下に「namespace を省略」のチェックを足す。クリックすると、開いているホバーがその場で切り替わり、設定にも残る。</summary>
        private static void AddToggle(FrameworkElement root, Popup popup, List<Part> parts, TextBlock decl, OptionsPage o)
        {
            StackPanel stack = null;
            for (DependencyObject d = decl; d != null && !(d is ItemsControl); d = VisualTreeHelper.GetParent(d))
                if (d is StackPanel && !((StackPanel)d).IsItemsHost) stack = (StackPanel)d;
            if (stack == null || stack.Orientation != Orientation.Vertical) return;
            var items = Ancestor(decl, "WpfToolTipItemsControl");

            var icon = new CrispImage { Width = 16, Height = 16, Margin = new Thickness(0, 0, 4, 0), VerticalAlignment = VerticalAlignment.Center };
            var link = new Hyperlink(new Run(L.T("namespace を省略"))) { TextDecorations = null, Focusable = false };
            link.MouseEnter += (s, e) => link.TextDecorations = TextDecorations.Underline;
            link.MouseLeave += (s, e) => link.TextDecorations = null;
            link.SetResourceReference(TextElement.ForegroundProperty, EnvironmentColors.ControlLinkTextBrushKey);
            var label = new TextBlock(link) { VerticalAlignment = VerticalAlignment.Center };
            var row = new StackPanel { Orientation = Orientation.Horizontal, Margin = new Thickness(0, EndsWithGap(stack) ? 0 : 5, 0, 0), Background = Brushes.Transparent, Cursor = Cursors.Hand };
            row.Children.Add(icon);
            row.Children.Add(label);
            Action mark = () => icon.Moniker = o.HoverOmitNamespace ? KnownMonikers.CheckBoxChecked : KnownMonikers.CheckBoxUnchecked;
            mark();
            row.PreviewMouseLeftButtonDown += (s, e) => e.Handled = true;
            row.PreviewMouseLeftButtonUp += (s, e) =>
            {
                e.Handled = true;
                try
                {
                    // 短くなった拍子にマウスがウィンドウの外へ出ると、VS がホバーを閉じる。開いている間は、縮めない
                    if (items != null) { items.MinHeight = items.ActualHeight; items.MinWidth = items.ActualWidth; }
                    o.HoverOmitNamespace = !o.HoverOmitNamespace;
                    foreach (Part p in parts) Fill(p, o.HoverOmitNamespace);
                    mark();
                    o.SaveSettingsToStorage();
                }
                catch (Exception ex) { KCppAssistPackage.Log("hover toggle: " + ex.Message); }
            };
            stack.Children.Add(row);
            // 「説明」などのリンクは、並べ終わってから色が決まる。同じ色に合わせる(マウスを乗せたときの色は、つられないようにする)
#pragma warning disable VSTHRD001, VSTHRD110
            row.Dispatcher.BeginInvoke(DispatcherPriority.Loaded, new Action(() =>
            {
                Brush color = LinkBrush(root, parts, label);
                if (color != null) link.Foreground = color;
            }));
#pragma warning restore VSTHRD001, VSTHRD110
        }

        /// <summary>最後が「すき間 + 中身のない行」で終わっているか(VS は、出す物がない行の前にも、すき間を置く)。</summary>
        private static bool EndsWithGap(StackPanel stack)
        {
            int n = stack.Children.Count;
            var last = n < 2 ? null : stack.Children[n - 1] as Panel;
            return last != null && last.Children.Count == 0 && stack.Children[n - 2] is System.Windows.Shapes.Rectangle;
        }

        /// <summary>VS が出している「説明」などのリンクの色。宣言の中のリンク(型の色)は使わない。</summary>
        private static Brush LinkBrush(FrameworkElement root, List<Part> parts, TextBlock own)
        {
            var blocks = new List<TextBlock>();
            Find(root, blocks);
            foreach (TextBlock b in blocks)
            {
                if (b == own || parts.Any(p => p.Block == b) || b.Inlines.Count != 1) continue;
                var h = b.Inlines.FirstInline as Hyperlink;
                if (h != null) { Run text = Leaf(h); return text == null ? h.Foreground : text.Foreground; }
            }
            return null;
        }
    }
}
