using System;
using System.Collections.Generic;
using System.ComponentModel.Composition;
using System.IO;
using System.Linq;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;
using System.Windows.Media;
using System.Windows.Threading;
using Microsoft.VisualStudio.ComponentModelHost;
using Microsoft.VisualStudio.Editor;
using Microsoft.VisualStudio.Shell;
using Microsoft.VisualStudio.Text;
using Microsoft.VisualStudio.Text.Editor;
using Microsoft.VisualStudio.Text.Formatting;
using Microsoft.VisualStudio.Utilities;
using Task = System.Threading.Tasks.Task;

namespace KCppAssist
{
    /// <summary>
    /// 宣言か定義の片方しかない関数の行の左に、小さい印を常に出す。押すと、相手を作る。
    /// 印の「C」は cpp に定義を作る、「H」はヘッダーに宣言を作る。class / struct の行の「≡」は、中の定義のない関数をまとめて作る。
    /// </summary>
    [Export(typeof(IWpfTextViewMarginProvider))]
    [Name(CounterpartMargin.MarginName)]
    [ContentType("C/C++")]
    [TextViewRole(PredefinedTextViewRoles.Document)]
    [MarginContainer(PredefinedMarginNames.LeftSelection)]
    [Order(After = PredefinedMarginNames.LineNumber)]
    internal sealed class CounterpartMarginProvider : IWpfTextViewMarginProvider
    {
        [Import] internal Microsoft.VisualStudio.Text.ITextDocumentFactoryService Documents { get; set; }

        public IWpfTextViewMargin CreateMargin(IWpfTextViewHost host, IWpfTextViewMargin container)
        {
            ITextDocument doc;
            if (Documents == null || !Documents.TryGetTextDocument(host.TextView.TextDataModel.DocumentBuffer, out doc)) return null;
            return new CounterpartMargin(host.TextView, doc);
        }
    }

    internal sealed class CounterpartMargin : Canvas, IWpfTextViewMargin
    {
        public const string MarginName = "K-CppAssist Counterpart";
        private const double Size_ = 14;

        private sealed class Mark
        {
            public ITrackingPoint Point;    // 関数は「(」の位置、クラスは「class」「struct」の位置
            public bool Header;             // ヘッダーの印(cpp に作る)
            public int Count;               // クラスの印なら、定義のない関数の数。関数の印は 0
        }

        private readonly IWpfTextView view;
        private readonly ITextDocument doc;
        private readonly DispatcherTimer timer;
        private List<Mark> marks = new List<Mark>();
        private int generation;
        private bool disposed;

        public CounterpartMargin(IWpfTextView view, ITextDocument doc)
        {
            this.view = view;
            this.doc = doc;
            Width = Size_ + 2;
            ClipToBounds = true;
            UseLayoutRounding = true;
            SnapsToDevicePixels = true;
            // 拡大率は掛けない。左の余白は VS がエディターと一緒に拡大するので、掛けると二重になって下へずれていく
            // 打つたびには調べない。止まってから 0.6 秒
            timer = new DispatcherTimer { Interval = TimeSpan.FromMilliseconds(600) };
            timer.Tick += (s, e) => { timer.Stop(); var ignored = ThreadHelper.JoinableTaskFactory.RunAsync(RefreshAsync); };
            view.TextBuffer.Changed += OnChanged;
            view.LayoutChanged += OnLayout;
            view.GotAggregateFocus += OnFocus;          // 相手のファイルを直して戻ってきたときに、調べ直す
            live.Add(this);
            timer.Start();
        }

        // 開いているエディターの印(UI スレッドだけで使う)
        private static readonly List<CounterpartMargin> live = new List<CounterpartMargin>();

        /// <summary>開いているすべてのファイルの印を、待たずに調べ直す。定義や宣言を作った直後に呼ぶ(押した印が残って見えないようにする)。</summary>
        public static void RefreshAll()
        {
            ThreadHelper.ThrowIfNotOnUIThread();
            foreach (var m in live.ToList()) m.RefreshNow();
        }

        private void RefreshNow()
        {
            if (disposed) return;
            timer.Stop();
            var ignored = ThreadHelper.JoinableTaskFactory.RunAsync(RefreshAsync);
        }

        private void OnChanged(object s, TextContentChangedEventArgs e)
        {
            // 並べて見えているほかのファイルの印も、この変更で変わることがある
            foreach (var m in live)
                if (m == this || m.IsVisible) { m.timer.Stop(); m.timer.Start(); }
        }

        private void OnFocus(object s, EventArgs e) { RefreshNow(); }
        private void OnLayout(object s, TextViewLayoutChangedEventArgs e) { Draw(); }

        private async Task RefreshAsync()
        {
            try
            {
                await ThreadHelper.JoinableTaskFactory.SwitchToMainThreadAsync();
                if (disposed) return;
                var opt = IncludeService.Options;
                int mine = ++generation;
                string path = doc.FilePath;
                if (opt == null) { timer.Start(); return; }      // パッケージの読み込み前に開いたファイルは、少し後でもう一度
                if (!opt.ShowCounterpartMarks || string.IsNullOrEmpty(path)) { marks.Clear(); Draw(); return; }
                bool header = IncludeService.IsHeader(path);
                string ext = Path.GetExtension(path).ToLowerInvariant();
                if (!header && ext != ".cpp" && ext != ".cc" && ext != ".cxx") return;

                var snapshot = view.TextBuffer.CurrentSnapshot;
                string text = snapshot.GetText();
                string root = IncludeService.RootFor(path);
                var skip = IncludeService.SkipDirs(opt);
                if (IsOutside(path, root, skip)) { marks.Clear(); Draw(); return; }
                string dir = Path.GetDirectoryName(path), stem = Path.GetFileNameWithoutExtension(path);
                string same = header ? null : new[] { ".h", ".hpp", ".hh", ".hxx" }.Select(e => Path.Combine(dir, stem + e)).FirstOrDefault(File.Exists);

                // 相手がありそうなファイルを集める(クラス名ごと)
                var files = await Task.Run(() =>
                {
                    var classes = FunctionScan.ScanWithDestructors(text).Where(s => header ? !s.HasBody : s.HasBody && !s.InClass).Select(s => s.Class).Distinct().ToList();
                    if (classes.Count == 0) return new List<string>();
                    if (!header) IncludeService.Index.Refresh(root, skip, false);
                    return classes.SelectMany(c => SyncService.Candidates(path, c, root, header, opt))
                        .Where(f => !string.Equals(f, path, StringComparison.OrdinalIgnoreCase) && IncludeService.IsHeader(f) != header)
                        .Distinct(StringComparer.OrdinalIgnoreCase).Take(30).ToList();
                });
                await ThreadHelper.JoinableTaskFactory.SwitchToMainThreadAsync();
                if (disposed || mine != generation) return;

                // 開いているファイルは、エディターの文字(保存前の内容)を使う
                var model = Package.GetGlobalService(typeof(SComponentModel)) as IComponentModel;
                var adapters = model == null ? null : model.GetService<IVsEditorAdaptersFactoryService>();
                var open = new Dictionary<string, string>(StringComparer.OrdinalIgnoreCase);
                if (adapters != null)
                    foreach (string f in files)
                    {
                        var b = SyncService.OpenBuffer(f, adapters);
                        if (b != null) open[f] = b.CurrentSnapshot.GetText();
                    }

                var found = await Task.Run(() =>
                {
                    var texts = new List<string>();
                    string sameText = null;
                    foreach (string f in files)
                    {
                        string t;
                        if (!open.TryGetValue(f, out t))
                        {
                            try { t = File.ReadAllText(f); } catch (Exception swallowed) { Safe.Ignore(swallowed); continue; }
                        }
                        texts.Add(t);
                        if (string.Equals(f, same, StringComparison.OrdinalIgnoreCase)) sameText = t;
                    }
                    var functions = header ? Orphans.InHeader(text, texts) : Orphans.InSource(text, texts, sameText);
                    var classes = header ? Orphans.ByClass(text, functions) : new List<Orphans.ClassGap>();
                    // クラスの印を先に並べる(1 行に書いたクラスでは、こちらを出す)
                    return classes.Select(c => Tuple.Create(c.Keyword, c.Missing.Count))
                        .Concat(functions.Select(s => Tuple.Create(s.Open, 0))).ToList();
                });
                await ThreadHelper.JoinableTaskFactory.SwitchToMainThreadAsync();
                if (disposed || mine != generation) return;
                marks = found.Select(f => new Mark { Point = snapshot.CreateTrackingPoint(f.Item1, PointTrackingMode.Positive), Header = header, Count = f.Item2 }).ToList();
                Draw();
            }
            catch (Exception ex) { KCppAssistPackage.Log("counterpart marks failed: " + ex.Message); }
        }

        /// <summary>ソリューションの外や、外部ライブラリのフォルダーのファイルには、印を出さない。</summary>
        private static bool IsOutside(string path, string root, ISet<string> skip)
        {
            if (string.IsNullOrEmpty(root) || !path.StartsWith(root.TrimEnd('\\') + "\\", StringComparison.OrdinalIgnoreCase)) return true;
            var parts = path.Substring(root.TrimEnd('\\').Length + 1).Split('\\');
            var libs = new[] { "thirdparty", "third_party", "3rdparty", "external", "externals", "extern", "vendor", "deps" };
            return parts.Take(parts.Length - 1).Any(p => skip.Contains(p) || libs.Contains(p.ToLowerInvariant()));
        }

        private void Draw()
        {
            if (disposed || view.IsClosed || view.InLayout) return;
            Children.Clear();
            if (marks.Count == 0 || view.TextViewLines == null) return;
            var snapshot = view.TextSnapshot;
            var drawn = new HashSet<int>();
            var p = KDialog.Colors();
            foreach (var m in marks)
            {
                var point = m.Point.GetPoint(snapshot);
                // 書き換えて、位置が別の文字になった印は、調べ直すまで出さない(違う行に出てしまう)
                if (point.Position >= snapshot.Length) continue;
                char at = point.GetChar();
                if (m.Count == 0 ? at != '(' : at != 'c' && at != 's') continue;
                // 折りたたみの中の印は出さない(出すと、折りたたんだ行に重なる)
                if (!view.TextViewModel.IsPointInVisualBuffer(point, PositionAffinity.Successor)) continue;
                ITextViewLine line = view.TextViewLines.GetTextViewLineContainingBufferPosition(point);
                if (line == null || line.VisibilityState == VisibilityState.Hidden || !drawn.Add(line.Start.Position)) continue;
                var box = new Border
                {
                    Width = Size_,
                    Height = Size_,
                    CornerRadius = new CornerRadius(4),
                    Background = new SolidColorBrush(p.AccentSoft),
                    BorderBrush = new SolidColorBrush(p.Accent),
                    BorderThickness = new Thickness(1),
                    Cursor = Cursors.Hand,
                    ToolTip = m.Count > 0 ? L.F("定義のない関数 {0} 個を、すべて cpp に作る", m.Count)
                        : m.Header ? L.T("cpp に定義を作る") : L.T("ヘッダーに宣言を作る"),
                    // 小さい文字は拡大するとぼやけるので、「C」「H」は線で描く
                    Child = new System.Windows.Shapes.Path
                    {
                        Data = Geometry.Parse(m.Count > 0 ? "M 2.5,3 L 9.5,3 M 2.5,6 L 9.5,6 M 2.5,9 L 9.5,9"
                                              : m.Header ? "M 8.5,3.5 C 7.8,2.6 7,2.2 6,2.2 C 3.9,2.2 2.8,3.9 2.8,6 C 2.8,8.1 3.9,9.8 6,9.8 C 7,9.8 7.8,9.4 8.5,8.5"
                                                       : "M 3,2.2 L 3,9.8 M 9,2.2 L 9,9.8 M 3,6 L 9,6"),
                        Stroke = new SolidColorBrush(p.Fg),
                        StrokeThickness = 1.6,
                        StrokeStartLineCap = PenLineCap.Round,
                        StrokeEndLineCap = PenLineCap.Round,
                        Width = 12,
                        Height = 12,
                        HorizontalAlignment = HorizontalAlignment.Center,
                        VerticalAlignment = VerticalAlignment.Center,
                    },
                };
                var mark = m;
                box.MouseLeftButtonDown += (s, e) => { e.Handled = true; Click(mark); };
                SetLeft(box, 1);
                SetTop(box, Math.Round(line.TextTop - view.ViewportTop + (line.TextHeight - Size_) / 2));
                Children.Add(box);
            }
        }

        private void Click(Mark m)
        {
            try
            {
                var point = m.Point.GetPoint(view.TextSnapshot);
                view.Caret.MoveTo(point);
                view.VisualElement.Focus();             // 作る処理は、アクティブなエディターを見る
                var package = KCppAssistPackage.Instance;
                if (package == null) return;
                if (m.Count > 0) package.RunCreateAllFromMark(view, point.Position);
                else package.RunCreateFromMark(view, point.Position);
            }
            catch (Exception ex) { KCppAssistPackage.Log("counterpart mark click failed: " + ex.Message); }
        }

        public FrameworkElement VisualElement { get { return this; } }
        public double MarginSize { get { return ActualWidth; } }
        public bool Enabled { get { return !disposed; } }
        public ITextViewMargin GetTextViewMargin(string name) { return name == MarginName ? this : null; }

        public void Dispose()
        {
            if (disposed) return;
            disposed = true;
            live.Remove(this);
            timer.Stop();
            view.TextBuffer.Changed -= OnChanged;
            view.LayoutChanged -= OnLayout;
            view.GotAggregateFocus -= OnFocus;
        }
    }
}
