using System;
using System.Collections.Generic;
using System.ComponentModel.Composition;
using System.IO;
using System.Linq;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Documents;
using System.Windows.Input;
using System.Windows.Media;
using System.Windows.Threading;
using Microsoft.VisualStudio.PlatformUI;
using Microsoft.VisualStudio.Shell;
using Microsoft.VisualStudio.Text;
using Microsoft.VisualStudio.Text.Editor;
using Microsoft.VisualStudio.Text.Formatting;
using Microsoft.VisualStudio.Utilities;

namespace KCppAssist
{
    /// <summary>小窓を描く層(文字とキャレットの上)の定義。</summary>
    internal sealed class SyncPeekLayer
    {
        public const string Name = "KCppAssistPeek";

        [Export(typeof(AdornmentLayerDefinition))]
        [Name(Name)]
        [Order(After = PredefinedAdornmentLayers.Caret)]
        internal AdornmentLayerDefinition Definition = null;
    }

    /// <summary>
    /// 相手のファイル(ヘッダーか cpp)を書き換えた直後に、書き換えた行を、編集している関数の 1 行上に出す小窓。
    /// フォーカスは取らず、クリックは下のコードに通す。少したつと薄くなって消え、クリックするか、カーソルが別の行へ動くと、すぐ消える。
    /// </summary>
    internal static class SyncPeek
    {
        private const int FadeSteps = 4, FadeStepMs = 30;       // 0.12 秒で消える

        private static IWpfTextView view;
        private static Border box;
        private static ITrackingPoint anchor;       // 関数の頭(戻り値の型の先頭)
        private static ITrackingPoint caretAt;      // 出したときのカーソル
        private static DispatcherTimer timer;
        private static DateTime shownAt;

        /// <summary>書き換えたあとの相手(after の sig の関数)の行を出す。changeStart から changeLength が、書き換えた所。</summary>
        public static void ShowTarget(IWpfTextView v, int anchorPos, string file, string text, int sigOpen, int changeStart, int changeLength)
        {
            try
            {
                var sig = FunctionScan.Scan(text).Find(s => s.Open == sigOpen);
                if (sig == null) return;
                // 語の途中だけが変わったとき(int → int32_t など)は、語の全体を目立たせる
                int cs = Math.Max(0, Math.Min(changeStart, text.Length)), ce = Math.Max(cs, Math.Min(changeStart + changeLength, text.Length));
                while (cs < ce && char.IsWhiteSpace(text[cs])) cs++;
                if (ce > cs)
                {
                    while (cs > 0 && CppText.IsId(text[cs]) && CppText.IsId(text[cs - 1])) cs--;
                    while (ce < text.Length && CppText.IsId(text[ce - 1]) && CppText.IsId(text[ce])) ce++;
                }
                string[] parts = ReturnSync.HeadLine(text, sig, cs, ce - cs);
                int line = text.Take(cs).Count(ch => ch == '\n') + 1;
                // 色は、省く前の 1 行で決める(前を「…」で省いた行だけでは、括弧の深さや引数の始まりが分からない)
                string[] full = ReturnSync.HeadLine(text, sig, cs, ce - cs, int.MaxValue);
                var body = SyncPeekColors.Build(v, parts, full, PeekColor.Split(string.Concat(full), sig.Name, PeekColor.DepthAt(text, sig.PrefixStart)));
                Show(v, anchorPos, Path.GetFileName(file) + ":" + line, body, false);
            }
            catch (Exception ex) { KCppAssistPackage.Log("sync peek failed: " + ex.Message); }
        }

        /// <summary>写せなかった理由を、オレンジ色で出す。</summary>
        public static void ShowProblem(IWpfTextView v, int anchorPos, string message)
        {
            try { Show(v, anchorPos, null, new TextBlock(new Run(message)), true); }
            catch (Exception ex) { KCppAssistPackage.Log("sync peek failed: " + ex.Message); }
        }

        private static void Show(IWpfTextView v, int anchorPos, string title, TextBlock body, bool problem)
        {
            ThreadHelper.ThrowIfNotOnUIThread();
            var o = SyncService.Options;
            if (o == null || !o.ShowSyncPeek || v == null || v.IsClosed) return;
            Close();

            var orange = new SolidColorBrush(Color.FromRgb(0xE0, 0x8A, 0x1E));
            var panel = new StackPanel { Orientation = Orientation.Horizontal };
            if (title != null) panel.Children.Add(new TextBlock(new Run(title)) { FontSize = 11, Opacity = 0.75, Margin = new Thickness(0, 0, 10, 0), VerticalAlignment = VerticalAlignment.Center });
            try
            {
                var props = v.FormattedLineSource.DefaultTextProperties;
                body.FontFamily = props.Typeface.FontFamily;
                body.FontSize = props.FontRenderingEmSize;
            }
            catch (Exception swallowed) { Safe.Ignore(swallowed); }
            panel.Children.Add(body);
            var b = new Border
            {
                Child = panel,
                Padding = new Thickness(8, 3, 8, 4),
                BorderThickness = new Thickness(problem ? 2 : 1),
                CornerRadius = new CornerRadius(3),
                IsHitTestVisible = false,
                SnapsToDevicePixels = true,
            };
            Brush back = problem ? null : SyncPeekColors.Background(v), fore = problem ? null : SyncPeekColors.Foreground(v);
            if (back != null && fore != null)
            {
                // コードの色は、エディターの背景に合わせて選ばれている。小窓も同じ背景にする
                b.Background = back;
                TextElement.SetForeground(b, fore);
            }
            else
            {
                b.SetResourceReference(Border.BackgroundProperty, EnvironmentColors.ToolTipBrushKey);
                b.SetResourceReference(TextElement.ForegroundProperty, EnvironmentColors.ToolTipTextBrushKey);
            }
            if (problem) b.BorderBrush = orange;
            else b.SetResourceReference(Border.BorderBrushProperty, EnvironmentColors.ToolTipBorderBrushKey);

            ITextSnapshot snap = v.TextSnapshot;
            view = v;
            box = b;
            anchor = snap.CreateTrackingPoint(Math.Max(0, Math.Min(anchorPos, snap.Length)), PointTrackingMode.Negative);
            caretAt = snap.CreateTrackingPoint(v.Caret.Position.BufferPosition.TranslateTo(snap, PointTrackingMode.Positive).Position, PointTrackingMode.Positive);
            shownAt = DateTime.UtcNow;
            v.GetAdornmentLayer(SyncPeekLayer.Name).AddAdornment(AdornmentPositioningBehavior.OwnerControlled, null, null, b, null);
            v.LayoutChanged += OnLayout;
            v.Caret.PositionChanged += OnCaret;
            v.VisualElement.PreviewMouseDown += OnMouse;
            v.LostAggregateFocus += OnLostFocus;
            v.Closed += OnClosed;
            if (!Place()) { Close(); return; }

            // 理由を読む時間がいるので、写せなかったときは少し長く出す
            int ms = Math.Max(300, o.SyncPeekMs);
            timer = new DispatcherTimer(DispatcherPriority.Normal, v.VisualElement.Dispatcher) { Interval = TimeSpan.FromMilliseconds(problem ? Math.Max(ms, 3000) : ms) };
            timer.Tick += OnTime;
            timer.Start();
        }

        /// <summary>関数の頭の行の、すぐ上に置く。上に場所がなければ、すぐ下に置く。その行が画面になければ false。</summary>
        private static bool Place()
        {
            if (view == null || view.IsClosed || view.InLayout) return true;
            SnapshotPoint p = anchor.GetPoint(view.TextSnapshot);
            ITextViewLine line = view.TextViewLines.GetTextViewLineContainingBufferPosition(p);
            if (line == null || line.VisibilityState == VisibilityState.Hidden || line.VisibilityState == VisibilityState.Unattached) return false;
            box.Measure(new Size(double.PositiveInfinity, double.PositiveInfinity));
            double w = box.DesiredSize.Width, h = box.DesiredSize.Height;
            double x = line.GetCharacterBounds(p).Left - 9;        // 小窓の余白の分だけ左へ寄せて、文字の頭をそろえる
            x = Math.Max(view.ViewportLeft + 2, Math.Min(x, view.ViewportRight - w - 4));
            double y = line.TextTop - h - 2;
            if (y < view.ViewportTop) y = line.TextBottom + 2;
            Canvas.SetLeft(box, x);
            Canvas.SetTop(box, y);
            return true;
        }

        private static void OnLayout(object sender, TextViewLayoutChangedEventArgs e) { Guard(() => { if (!Place()) Close(); }); }
        private static void OnMouse(object sender, MouseButtonEventArgs e) { Close(); }
        private static void OnClosed(object sender, EventArgs e) { Close(); }

        private static void OnLostFocus(object sender, EventArgs e)
        {
            // 閉じている相手を開いて書き換えた直後は、フォーカスが行き来する。その分は無視する
            if ((DateTime.UtcNow - shownAt).TotalMilliseconds > 300) Close();
        }

        private static void OnCaret(object sender, CaretPositionChangedEventArgs e)
        {
            Guard(() =>
            {
                SnapshotPoint now = e.NewPosition.BufferPosition;
                if (now.GetContainingLine().LineNumber != caretAt.GetPoint(now.Snapshot).GetContainingLine().LineNumber) Close();
            });
        }

        private static void OnTime(object sender, EventArgs e)
        {
            if (timer != null) timer.Stop();
            Border b = box;
            if (b == null) return;
            // WPF のアニメーション(BeginAnimation)は使わない。始まるたびに、エディター全体が 0.1〜0.2 秒止まる(測って確かめた)
            var fade = new DispatcherTimer(DispatcherPriority.Normal, b.Dispatcher) { Interval = TimeSpan.FromMilliseconds(FadeStepMs) };
            int step = 0;
            fade.Tick += (s, a) =>
            {
                if (box == b && ++step < FadeSteps) { b.Opacity = 1.0 - (double)step / FadeSteps; return; }
                fade.Stop();
                if (box == b) Close();
            };
            fade.Start();
        }

        private static void Guard(Action a)
        {
            try { a(); }
            catch (Exception ex) { KCppAssistPackage.Log("sync peek failed: " + ex.Message); Close(); }
        }

        /// <summary>薄くせずに、すぐ消す。</summary>
        public static void Close()
        {
            if (timer != null) { timer.Stop(); timer.Tick -= OnTime; timer = null; }
            IWpfTextView v = view;
            view = null;
            box = null;
            if (v == null) return;
            v.LayoutChanged -= OnLayout;
            v.Caret.PositionChanged -= OnCaret;
            v.VisualElement.PreviewMouseDown -= OnMouse;
            v.LostAggregateFocus -= OnLostFocus;
            v.Closed -= OnClosed;
            if (v.IsClosed) return;
            try { v.GetAdornmentLayer(SyncPeekLayer.Name).RemoveAllAdornments(); } catch (Exception swallowed) { Safe.Ignore(swallowed); }
        }
    }
}
