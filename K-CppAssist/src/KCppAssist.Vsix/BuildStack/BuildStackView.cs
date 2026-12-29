using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Text;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Documents;
using System.Windows.Input;
using System.Windows.Media;
using Microsoft.VisualStudio.Imaging;
using Microsoft.VisualStudio.Imaging.Interop;
using Microsoft.VisualStudio.PlatformUI;
using Microsoft.VisualStudio.Shell;

namespace KCppAssist.BuildStack
{
    /// <summary>
    /// 左にエラー、右に、選んだエラーの呼び出し履歴(いちばん上がエラーの場所、いちばん下が自分のコード)。
    /// 標準ライブラリの中は「外部コード」の 1 行にまとめ、クリックで開く。ダブルクリックか Enter で、その場所を開く。
    /// </summary>
    internal sealed class BuildStackView : Grid
    {
        /// <summary>画面の左の 1 行。同じ所で起きた同じエラーは、1 つにまとめる。</summary>
        internal sealed class Item
        {
            public CompileTrace.Error Error;
            public CompileTrace.Frame Mine;     // 自分のコードの中で、いちばん上の行
            public int Count = 1;
        }

        public Action<string, int, int> Open;           // ファイル, 行, 列
        public Func<string, int, string> SourceLine;    // その行の文字(前後の空白なし)

        private readonly ListBox errors = new ListBox();
        private readonly ListBox stack = new ListBox();
        private readonly TextBlock title = new TextBlock { TextWrapping = TextWrapping.Wrap, FontWeight = FontWeights.SemiBold };
        private readonly TextBlock detail = new TextBlock { TextWrapping = TextWrapping.Wrap, Margin = new Thickness(0, 2, 0, 0) };
        private readonly TextBlock empty = new TextBlock { Margin = new Thickness(12), TextWrapping = TextWrapping.Wrap };
        private readonly Grid body = new Grid();
        private bool expanded;      // 外部コードを開いて見せているか

        public BuildStackView()
        {
            SetResourceReference(BackgroundProperty, EnvironmentColors.ToolWindowBackgroundBrushKey);
            SetResourceReference(TextElement.ForegroundProperty, EnvironmentColors.ToolWindowTextBrushKey);
            SetResourceReference(TextElement.FontFamilyProperty, VsFonts.EnvironmentFontFamilyKey);
            SetResourceReference(TextElement.FontSizeProperty, VsFonts.EnvironmentFontSizeKey);
            Dim(detail);
            Dim(empty);

            body.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(2, GridUnitType.Star), MinWidth = 160 });
            body.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
            body.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(3, GridUnitType.Star), MinWidth = 200 });
            var split = new GridSplitter { Width = 5, HorizontalAlignment = HorizontalAlignment.Center, VerticalAlignment = VerticalAlignment.Stretch, ResizeBehavior = GridResizeBehavior.PreviousAndNext };
            split.SetResourceReference(BackgroundProperty, EnvironmentColors.ToolWindowBorderBrushKey);
            SetColumn(split, 1);

            var right = new DockPanel();
            SetColumn(right, 2);
            var head = new StackPanel { Margin = new Thickness(10, 6, 10, 6) };
            head.Children.Add(title);
            head.Children.Add(detail);
            DockPanel.SetDock(head, Dock.Top);
            right.Children.Add(head);
            right.Children.Add(stack);
            Dress(errors);
            Dress(stack);
            SetIsSharedSizeScope(stack, true);
            body.Children.Add(errors);
            body.Children.Add(split);
            body.Children.Add(right);
            Children.Add(empty);
            Children.Add(body);

            errors.SelectionChanged += (s, e) => { expanded = false; ShowStack(); };
            errors.MouseDoubleClick += (s, e) => { var i = Selected; if (i != null && Over(e, errors)) Go(i.Mine); };
            errors.KeyDown += (s, e) => { var i = Selected; if (e.Key == Key.Enter && i != null) { Go(i.Mine); e.Handled = true; } };
            stack.MouseDoubleClick += (s, e) => { if (Over(e, stack)) Go(Current as CompileTrace.Frame); };
            stack.PreviewMouseLeftButtonUp += (s, e) => { if (Current is int && Over(e, stack)) Expand(); };
            stack.KeyDown += OnStackKey;
            stack.ContextMenu = new ContextMenu();
            var copy = new MenuItem { Header = L.T("呼び出し履歴をコピー"), InputGestureText = "Ctrl+C" };
            copy.Click += (s, e) => Copy();
            stack.ContextMenu.Items.Add(copy);
            Show(null, false);
        }

        internal ListBox Errors { get { return errors; } }
        internal ListBox Stack { get { return stack; } }

        private Item Selected { get { var i = errors.SelectedItem as ListBoxItem; return i == null ? null : i.Tag as Item; } }
        private object Current { get { var i = stack.SelectedItem as ListBoxItem; return i == null ? null : i.Tag; } }

        /// <summary>同じ場所から起きた同じエラー(sort 1 つで 15 個出る、など)を 1 つにまとめる。</summary>
        internal static List<Item> Group(List<CompileTrace.Error> list)
        {
            var r = new List<Item>();
            var map = new Dictionary<string, Item>(StringComparer.OrdinalIgnoreCase);
            foreach (var e in list)
            {
                // エラー一覧と同じ行が自分のコードにあれば、そこ。標準ライブラリの中で起きたエラーは、いちばん近い自分のコード
                var mine = e.Frames.FirstOrDefault(f => !f.External && f.Line == e.Line && string.Equals(f.File, e.File, StringComparison.OrdinalIgnoreCase))
                    ?? e.Frames.FirstOrDefault(f => !f.External && f.Kind != CompileTrace.FrameKind.Reason) ?? e.Frames[e.Frames.Count - 1];
                string key = e.Code + "|" + e.Message + "|" + mine.File + "|" + mine.Line;
                Item had;
                if (map.TryGetValue(key, out had)) { had.Count++; continue; }
                r.Add(map[key] = new Item { Error = e, Mine = mine });
            }
            return r;
        }

        /// <summary>list が null なら、まだビルドしていない。</summary>
        public void Show(List<CompileTrace.Error> list, bool building)
        {
            var items = list == null ? new List<Item>() : Group(list);
            body.Visibility = items.Count > 0 ? Visibility.Visible : Visibility.Collapsed;
            empty.Visibility = items.Count > 0 ? Visibility.Collapsed : Visibility.Visible;
            empty.Text = building ? L.T("ビルドしています…")
                : list == null ? L.T("ビルドでエラーが出ると、どの呼び出しやテンプレートを通って起きたかを、ここに並べます。")
                : L.T("コンパイル エラーはありません");
            errors.Items.Clear();
            stack.Items.Clear();
            foreach (Item i in items) errors.Items.Add(ErrorRow(i));
            if (items.Count > 0) errors.SelectedIndex = 0;
        }

        // ------------------------------------------------------------ 左

        private ListBoxItem ErrorRow(Item i)
        {
            var g = new Grid { Margin = new Thickness(4, 3, 6, 3) };
            g.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(22) });
            g.ColumnDefinitions.Add(new ColumnDefinition());
            var icon = Icon(i.Error.Warning ? KnownMonikers.StatusWarning : KnownMonikers.StatusError);
            icon.VerticalAlignment = VerticalAlignment.Top;
            icon.Margin = new Thickness(0, 1, 0, 0);
            g.Children.Add(icon);
            var text = new StackPanel();
            SetColumn(text, 1);
            text.Children.Add(new TextBlock { Text = CompileTrace.ShortType(i.Error.Message), TextTrimming = TextTrimming.CharacterEllipsis });
            string where = Path.GetFileName(i.Mine.File) + ":" + i.Mine.Line + "   " + i.Error.Code;
            if (i.Count > 1) where += "   " + L.F("同じ原因で {0} 件", i.Count);
            text.Children.Add(Dim(new TextBlock { Text = where, TextTrimming = TextTrimming.CharacterEllipsis }));
            g.Children.Add(text);
            return new ListBoxItem { Content = g, Tag = i, ToolTip = i.Error.Message };
        }

        // ------------------------------------------------------------ 右

        private void ShowStack()
        {
            stack.Items.Clear();
            Item i = Selected;
            if (i == null) return;
            title.Text = i.Error.Code + "  " + CompileTrace.ShortType(i.Error.Message);
            title.ToolTip = i.Error.Message;
            detail.Text = CompileTrace.ShortType(i.Error.Detail);
            detail.Visibility = i.Error.Detail.Length == 0 ? Visibility.Collapsed : Visibility.Visible;
            var colors = new SyncPeekColors.Lookup();
            var f = i.Error.Frames;
            for (int k = 0; k < f.Count; k++)
            {
                int end = k;
                while (!expanded && k > 0 && end < f.Count && f[end].External) end++;     // いちばん上(エラーの場所)は、外部でも見せる
                if (end - k >= 2) { stack.Items.Add(ExternalRow(end - k)); k = end - 1; continue; }
                stack.Items.Add(FrameRow(f[k], k == 0, colors));
            }
            // 直す場所になりやすい、自分のコードの行を選んでおく
            foreach (ListBoxItem r in stack.Items) if (r.Tag == i.Mine) { stack.SelectedItem = r; break; }
        }

        private ListBoxItem ExternalRow(int count)
        {
            var g = Columns();
            var t = Dim(new TextBlock { Text = L.F("[外部コード]  {0} 個を表示", count) });
            SetColumn(t, 1);
            g.Children.Add(t);
            return new ListBoxItem { Content = g, Tag = count, Cursor = Cursors.Hand };
        }

        private ListBoxItem FrameRow(CompileTrace.Frame f, bool top, SyncPeekColors.Lookup colors)
        {
            var g = Columns();
            if (top) g.Children.Add(Icon(KnownMonikers.StatusError));
            else if (f.Kind == CompileTrace.FrameKind.Reason) g.Children.Add(Icon(KnownMonikers.StatusInformation));

            var mid = new StackPanel();
            SetColumn(mid, 1);
            var name = new TextBlock { TextTrimming = TextTrimming.CharacterEllipsis };
            if (f.Kind == CompileTrace.FrameKind.Reason) name.Text = f.Name;
            else if (f.Name.Length == 0) name.Text = L.T("(関数の外)");
            else
            {
                name.FontFamily = colors.FontFamily ?? name.FontFamily;
                colors.Append(name, f.Name, f.Kind == CompileTrace.FrameKind.Type);
            }
            mid.Children.Add(name);
            if (!f.External && SourceLine != null)
            {
                string src = SourceLine(f.File, f.Line);
                if (!string.IsNullOrEmpty(src)) mid.Children.Add(Dim(new TextBlock { Text = src, FontFamily = colors.FontFamily ?? name.FontFamily, TextTrimming = TextTrimming.CharacterEllipsis }));
            }
            if (f.External) mid.Opacity = 0.65;
            g.Children.Add(mid);

            var where = new TextBlock { Text = Path.GetFileName(f.File) + ":" + f.Line, Margin = new Thickness(16, 0, 4, 0), HorizontalAlignment = HorizontalAlignment.Right };
            if (f.External) Dim(where);
            SetColumn(where, 2);
            g.Children.Add(where);
            return new ListBoxItem { Content = g, Tag = f, ToolTip = (f.Full.Length > 0 ? f.Full + "\n" : "") + f.File + "(" + f.Line + ")" };
        }

        private static Grid Columns()
        {
            var g = new Grid { Margin = new Thickness(4, 2, 4, 2) };
            g.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(22) });
            g.ColumnDefinitions.Add(new ColumnDefinition());
            g.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto, SharedSizeGroup = "where" });
            return g;
        }

        private void Expand()
        {
            expanded = true;
            int at = stack.SelectedIndex;
            ShowStack();
            if (at >= 0 && at < stack.Items.Count) { stack.SelectedIndex = at; stack.ScrollIntoView(stack.Items[at]); }
        }

        private void OnStackKey(object sender, KeyEventArgs e)
        {
            if (e.Key == Key.Enter)
            {
                if (Current is int) Expand(); else Go(Current as CompileTrace.Frame);
                e.Handled = true;
            }
            else if (e.Key == Key.C && Keyboard.Modifiers == ModifierKeys.Control) { Copy(); e.Handled = true; }
        }

        /// <summary>外部コードも省かずに、文字にする(人に見せる・検索するため)。</summary>
        internal static string ToText(CompileTrace.Error e)
        {
            var sb = new StringBuilder();
            sb.AppendLine(e.Code + ": " + e.Message);
            foreach (var f in e.Frames)
                sb.AppendLine("    " + (f.Name.Length == 0 ? L.T("(関数の外)") : f.Name) + "  " + f.File + "(" + f.Line + ")");
            return sb.ToString();
        }

        private void Copy()
        {
            Item i = Selected;
            if (i == null) return;
            try { Clipboard.SetDataObject(ToText(i.Error), true); }
            catch (Exception swallowed) { Safe.Ignore(swallowed); }     // ほかのアプリがクリップボードを使っている
        }

        private void Go(CompileTrace.Frame f) { if (f != null && Open != null) Open(f.File, f.Line, f.Column); }

        // ------------------------------------------------------------ 見た目

        private static bool Over(MouseEventArgs e, ListBox list)
        {
            var d = e.OriginalSource as DependencyObject;
            while (d is Run || d is Span) d = LogicalTreeHelper.GetParent(d);
            return d != null && ItemsControl.ContainerFromElement(list, d) != null;     // 余白やスクロール バーのダブルクリックでは動かない
        }

        private static CrispImage Icon(ImageMoniker m) { return new CrispImage { Moniker = m, Width = 16, Height = 16, HorizontalAlignment = HorizontalAlignment.Left }; }

        private static TextBlock Dim(TextBlock t) { t.Opacity = 0.6; return t; }     // SystemGrayText はテーマによって本文とほとんど同じ色なので、薄さで分ける

        private static void Dress(ListBox list)
        {
            list.BorderThickness = new Thickness(0);
            list.Background = Brushes.Transparent;
            list.SetResourceReference(ForegroundProperty, EnvironmentColors.ToolWindowTextBrushKey);
            list.HorizontalContentAlignment = HorizontalAlignment.Stretch;
            ScrollViewer.SetHorizontalScrollBarVisibility(list, ScrollBarVisibility.Disabled);
            ScrollViewer.SetCanContentScroll(list, false);

            // 選択の色は、VS のツリーと同じ。ただし中の文字は色分けしてあるので、薄い色で重ねる
            var frame = new FrameworkElementFactory(typeof(Border), "b");
            frame.SetValue(Border.BackgroundProperty, Brushes.Transparent);
            frame.SetValue(Border.BorderThicknessProperty, new Thickness(2, 0, 0, 0));
            frame.SetValue(Border.BorderBrushProperty, Brushes.Transparent);
            frame.AppendChild(new FrameworkElementFactory(typeof(ContentPresenter)));
            var template = new ControlTemplate(typeof(ListBoxItem)) { VisualTree = frame };
            var over = new Trigger { Property = IsMouseOverProperty, Value = true };
            over.Setters.Add(new Setter(Border.BackgroundProperty, new DynamicResourceExtension(EnvironmentColors.CommandBarMouseOverBackgroundGradientBrushKey), "b"));
            var on = new Trigger { Property = ListBoxItem.IsSelectedProperty, Value = true };
            on.Setters.Add(new Setter(Border.BackgroundProperty, new DynamicResourceExtension(EnvironmentColors.CommandBarMouseOverBackgroundGradientBrushKey), "b"));
            on.Setters.Add(new Setter(Border.BorderBrushProperty, new DynamicResourceExtension(EnvironmentColors.SystemHighlightBrushKey), "b"));
            template.Triggers.Add(over);
            template.Triggers.Add(on);
            var style = new Style(typeof(ListBoxItem));
            style.Setters.Add(new Setter(TemplateProperty, template));
            style.Setters.Add(new Setter(FocusVisualStyleProperty, null));
            list.ItemContainerStyle = style;
        }

        private static readonly DependencyProperty TemplateProperty = Control.TemplateProperty;
        private static readonly DependencyProperty ForegroundProperty = Control.ForegroundProperty;
    }
}
