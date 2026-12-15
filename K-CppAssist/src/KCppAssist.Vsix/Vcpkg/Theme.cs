using System;
using System.Windows.Media;
using Microsoft.VisualStudio.PlatformUI;
using Microsoft.VisualStudio.Shell;

namespace KCppAssist.Vcpkg
{
    /// <summary>Visual Studio のテーマ(ダーク / ライト)の、背景色と文字色。</summary>
    internal static class Theme
    {
        public static Color Background
        {
            get
            {
                try
                {
                    var c = VSColorTheme.GetThemedColor(EnvironmentColors.ToolWindowBackgroundColorKey);
                    return Color.FromArgb(c.A, c.R, c.G, c.B);
                }
                catch (Exception) { return Color.FromRgb(0x1E, 0x1E, 0x1E); }
            }
        }

        public static Color Foreground
        {
            get
            {
                try
                {
                    var c = VSColorTheme.GetThemedColor(EnvironmentColors.ToolWindowTextColorKey);
                    return Color.FromArgb(c.A, c.R, c.G, c.B);
                }
                catch (Exception) { return Color.FromRgb(0xD4, 0xD4, 0xD4); }
            }
        }

        public static bool IsDark
        {
            get
            {
                Color b = Background;
                return (0.299 * b.R + 0.587 * b.G + 0.114 * b.B) < 128;
            }
        }
    }
}
