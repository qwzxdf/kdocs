using System;
using System.Runtime.InteropServices;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Interop;
using System.Windows.Media;
using System.Windows.Media.Animation;
using System.Windows.Shapes;
using Microsoft.VisualStudio.Shell;
using Microsoft.VisualStudio.Shell.Interop;

namespace KCppAssist
{
    /// <summary>
    /// git を動かしている間、VS の窓の右上(ツールバーの下)に出す、回る輪と短い文。
    /// フォーカスを取らず、クリックは下の窓へ素通しする。
    /// </summary>
    internal sealed class GitProgressRing
    {
        private readonly Window _window;
        private readonly TextBlock _text;
        private readonly IntPtr _main;
        private Window _mainWindow;

        private GitProgressRing(IntPtr main)
        {
            _main = main;
            var p = KDialog.Colors();

            const double size = 22, thickness = 3;
            double dashes = Math.PI * (size - thickness) / thickness;     // 1 周の長さ(線の太さが単位)
            var spin = new RotateTransform();
            var arc = new Ellipse
            {
                Width = size,
                Height = size,
                Stroke = new SolidColorBrush(p.Accent),
                StrokeThickness = thickness,
                StrokeDashArray = new DoubleCollection { dashes * 0.7, dashes },
                StrokeDashCap = PenLineCap.Round,
                RenderTransformOrigin = new Point(0.5, 0.5),
                RenderTransform = spin,
            };
            var ring = new Grid();
            ring.Children.Add(new Ellipse { Width = size, Height = size, Stroke = new SolidColorBrush(p.Border), StrokeThickness = thickness });
            ring.Children.Add(arc);
            spin.BeginAnimation(RotateTransform.AngleProperty,
                new DoubleAnimation(0, 360, new Duration(TimeSpan.FromSeconds(0.9))) { RepeatBehavior = RepeatBehavior.Forever });

            _text = new TextBlock { Margin = new Thickness(12, 0, 0, 0), VerticalAlignment = VerticalAlignment.Center, FontSize = 13, Foreground = new SolidColorBrush(p.Fg) };
            var row = new StackPanel { Orientation = Orientation.Horizontal };
            row.Children.Add(ring);
            row.Children.Add(_text);

            _window = new Window
            {
                Content = new Border
                {
                    CornerRadius = new CornerRadius(8),
                    Background = new SolidColorBrush(p.Bg),
                    BorderBrush = new SolidColorBrush(p.Border),
                    BorderThickness = new Thickness(1),
                    Padding = new Thickness(14, 10, 18, 10),
                    Child = row,
                },
                WindowStyle = WindowStyle.None,
                AllowsTransparency = true,
                Background = Brushes.Transparent,
                ResizeMode = ResizeMode.NoResize,
                SizeToContent = SizeToContent.WidthAndHeight,
                ShowInTaskbar = false,
                ShowActivated = false,
                Focusable = false,
                IsHitTestVisible = false,
                FontFamily = new FontFamily("Segoe UI, Yu Gothic UI, Meiryo UI"),
            };
        }

        /// <summary>輪を出す。出せなくても git の操作は続けたいので、失敗したら null。</summary>
        public static GitProgressRing Show(string text)
        {
            ThreadHelper.ThrowIfNotOnUIThread();
            try
            {
                IntPtr main = IntPtr.Zero;
                var shell = Package.GetGlobalService(typeof(SVsUIShell)) as IVsUIShell;
                if (shell != null) shell.GetDialogOwnerHwnd(out main);
                var ring = new GitProgressRing(main);
                ring._text.Text = text;
                ring.Open();
                return ring;
            }
            catch (Exception ex) { KCppAssistPackage.Log("progress ring failed: " + ex.Message); return null; }
        }

        public string Text
        {
            set { _text.Text = value; }
        }

        private void Open()
        {
            var helper = new WindowInteropHelper(_window);
            if (_main != IntPtr.Zero) helper.Owner = _main;
            IntPtr hwnd = helper.EnsureHandle();
            SetWindowLong(hwnd, GwlExStyle, GetWindowLong(hwnd, GwlExStyle) | WsExNoActivate | WsExTransparent | WsExToolWindow);
            _window.SizeChanged += (s, e) => Place();
            _window.Show();
            Place();
            _mainWindow = Application.Current != null ? Application.Current.MainWindow : null;
            if (_mainWindow != null)
            {
                _mainWindow.LocationChanged += Moved;
                _mainWindow.SizeChanged += Resized;
            }
        }

        private void Moved(object sender, EventArgs e) { Place(); }

        private void Resized(object sender, SizeChangedEventArgs e) { Place(); }

        /// <summary>画面のピクセルで置く(モニターごとの拡大率が違っても、ずれないように)。</summary>
        private void Place()
        {
            try
            {
                IntPtr hwnd = new WindowInteropHelper(_window).Handle;
                Rect main, own;
                if (hwnd == IntPtr.Zero || _main == IntPtr.Zero || !GetWindowRect(_main, out main) || !GetWindowRect(hwnd, out own)) return;
                var source = PresentationSource.FromVisual(_window);
                double scale = source != null && source.CompositionTarget != null ? source.CompositionTarget.TransformToDevice.M11 : 1.0;
                int x = main.Right - (own.Right - own.Left) - (int)(24 * scale);
                int y = main.Top + (int)(96 * scale);
                SetWindowPos(hwnd, IntPtr.Zero, x, y, 0, 0, SwpNoSize | SwpNoZOrder | SwpNoActivate);
            }
            catch (Exception swallowed) { Safe.Ignore(swallowed); }
        }

        public void Close()
        {
            try
            {
                if (_mainWindow != null)
                {
                    _mainWindow.LocationChanged -= Moved;
                    _mainWindow.SizeChanged -= Resized;
                }
                _window.Close();
            }
            catch (Exception swallowed) { Safe.Ignore(swallowed); }
        }

        private const int GwlExStyle = -20;
        private const int WsExTransparent = 0x20, WsExToolWindow = 0x80, WsExNoActivate = 0x08000000;
        private const uint SwpNoSize = 0x1, SwpNoZOrder = 0x4, SwpNoActivate = 0x10;

        [StructLayout(LayoutKind.Sequential)]
        private struct Rect { public int Left, Top, Right, Bottom; }

        [DllImport("user32.dll")] private static extern int GetWindowLong(IntPtr hwnd, int index);
        [DllImport("user32.dll")] private static extern int SetWindowLong(IntPtr hwnd, int index, int value);
        [DllImport("user32.dll")] private static extern bool GetWindowRect(IntPtr hwnd, out Rect rect);
        [DllImport("user32.dll")] private static extern bool SetWindowPos(IntPtr hwnd, IntPtr after, int x, int y, int cx, int cy, uint flags);
    }
}
