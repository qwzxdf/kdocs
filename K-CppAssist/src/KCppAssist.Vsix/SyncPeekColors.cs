using System;
using System.Collections.Generic;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Documents;
using System.Windows.Media;
using Microsoft.VisualStudio.ComponentModelHost;
using Microsoft.VisualStudio.Shell;
using Microsoft.VisualStudio.Text.Classification;
using Microsoft.VisualStudio.Text.Editor;

namespace KCppAssist
{
    /// <summary>
    /// 小窓の 1 行に色を付ける。色は、エディターの「フォントおよび色」の設定(C++ の型・関数・引数など)から取る。
    /// 括弧は、Viasfora が入っていればその虹色、なければ自前の 4 色を、入れ子の深さの順に使う。
    /// </summary>
    internal static class SyncPeekColors
    {
        private const int RainbowCount = 4;     // Viasfora の既定の段数

        private static readonly Color[] RainbowDark = { Color.FromRgb(0xFF, 0xD7, 0x00), Color.FromRgb(0xDA, 0x70, 0xD6), Color.FromRgb(0x17, 0x9F, 0xFF), Color.FromRgb(0x5F, 0xD0, 0x7A) };
        private static readonly Color[] RainbowLight = { Color.FromRgb(0x04, 0x31, 0xFA), Color.FromRgb(0x31, 0x93, 0x31), Color.FromRgb(0x7B, 0x38, 0x14), Color.FromRgb(0xA0, 0x20, 0xA0) };

        public static Brush Background(IWpfTextView v)
        {
            var b = v.Background as SolidColorBrush;
            return b != null && b.Color.A == 255 ? b : null;    // 背景を透かす拡張機能があるときは、使わない
        }

        public static Brush Foreground(IWpfTextView v)
        {
            try { return v.FormattedLineSource.DefaultTextProperties.ForegroundBrush; }
            catch (Exception swallowed) { Safe.Ignore(swallowed); return null; }
        }

        /// <summary>parts(前・変わった所・後ろ。長いと「…」で省かれている)を、full(省く前の 3 つ)で決めた色で並べる。</summary>
        public static TextBlock Build(IWpfTextView v, string[] parts, string[] full, List<PeekColor.Piece> pieces)
        {
            var brushes = new Lookup(v);
            var body = new TextBlock();
            int at = 0;
            for (int n = 0; n < 3; n++)
            {
                string shown = parts[n];
                int from = at;
                at += full[n].Length;
                if (shown.Length == 0) continue;
                Span into = new Span();
                if (n == 1) { into.Background = new SolidColorBrush(Color.FromArgb(0x70, 0x3F, 0x8F, 0xE0)); into.FontWeight = FontWeights.Bold; }
                bool cut = shown != full[n];
                if (cut && n == 0) { into.Inlines.Add(new Run("…")); shown = shown.Substring(1); from += full[0].Length - shown.Length; }
                else if (cut) shown = shown.Substring(0, shown.Length - 1);
                Append(into, shown, from, pieces, brushes);
                if (cut && n != 0) into.Inlines.Add(new Run("…"));
                body.Inlines.Add(into);
            }
            return body;
        }

        /// <summary>shown(1 行の中の from から)を、色の切れ目で分けて足す。</summary>
        private static void Append(Span into, string shown, int from, List<PeekColor.Piece> pieces, Lookup brushes)
        {
            int pos = from, end = from + shown.Length;
            foreach (var p in pieces)
            {
                int s = Math.Max(p.Start, pos), e = Math.Min(p.Start + p.Length, end);
                if (e <= s) continue;
                if (s > pos) into.Inlines.Add(new Run(shown.Substring(pos - from, s - pos)));
                var run = new Run(shown.Substring(s - from, e - s));
                Brush b = brushes.Get(p);
                if (b != null) run.Foreground = b;
                into.Inlines.Add(run);
                pos = e;
            }
            if (pos < end) into.Inlines.Add(new Run(shown.Substring(pos - from)));
        }

        /// <summary>種類から、エディターの色を引く。見つからなければ null(ふつうの文字の色のまま)。</summary>
        internal sealed class Lookup
        {
            private readonly IClassificationFormatMap map;
            private readonly IClassificationTypeRegistryService registry;
            private readonly bool dark = true;

            public Lookup(IWpfTextView v)
            {
                try
                {
                    var model = Package.GetGlobalService(typeof(SComponentModel)) as IComponentModel;
                    if (model == null) return;
                    registry = model.GetService<IClassificationTypeRegistryService>();
                    map = model.GetService<IClassificationFormatMapService>().GetClassificationFormatMap(v);
                    var b = v.Background as SolidColorBrush;
                    if (b != null) dark = b.Color.R * 0.3 + b.Color.G * 0.59 + b.Color.B * 0.11 < 128;
                }
                catch (Exception swallowed) { Safe.Ignore(swallowed); }
            }

            /// <summary>エディターの外(ツール ウィンドウ)で使う。色は「フォントおよび色」の「テキスト エディター」、明るさは VS のテーマ。</summary>
            public Lookup()
            {
                try
                {
                    var model = Package.GetGlobalService(typeof(SComponentModel)) as IComponentModel;
                    if (model == null) return;
                    registry = model.GetService<IClassificationTypeRegistryService>();
                    map = model.GetService<IClassificationFormatMapService>().GetClassificationFormatMap("text");
                    FontFamily = map.DefaultTextProperties.Typeface.FontFamily;
                    dark = Vcpkg.Theme.IsDark;
                }
                catch (Exception swallowed) { Safe.Ignore(swallowed); }
            }

            public FontFamily FontFamily { get; private set; }

            /// <summary>「Class&lt;Arg&gt;::Func&lt;Arg&gt;」に色を付けて足す。いちばん外側の最後の名前を、関数(type なら型)の色にする。</summary>
            public void Append(TextBlock into, string name, bool type)
            {
                int depth = 0, last = -1;
                var words = new List<PeekColor.Piece>();
                for (int i = 0; i < name.Length;)
                {
                    char c = name[i];
                    int s = i;
                    if (char.IsLetter(c) || c == '_')
                    {
                        while (i < name.Length && (char.IsLetterOrDigit(name[i]) || name[i] == '_')) i++;
                        string w = name.Substring(s, i - s);
                        if (depth == 0) last = words.Count;
                        words.Add(new PeekColor.Piece { Start = s, Length = i - s, Kind = PeekColor.IsKeyword(w) ? PeekColor.Kind.Keyword : PeekColor.Kind.Type });
                        continue;
                    }
                    if (char.IsDigit(c))
                    {
                        while (i < name.Length && (char.IsLetterOrDigit(name[i]) || name[i] == '.')) i++;
                        words.Add(new PeekColor.Piece { Start = s, Length = i - s, Kind = PeekColor.Kind.Number });
                        continue;
                    }
                    if (c == '<') depth++;
                    else if (c == '>' && depth > 0) depth--;
                    i++;
                }
                int pos = 0;
                for (int k = 0; k < words.Count; k++)
                {
                    PeekColor.Piece p = words[k];
                    if (k == last && !type && p.Kind == PeekColor.Kind.Type) p.Kind = PeekColor.Kind.Function;
                    if (p.Start > pos) into.Inlines.Add(new Run(name.Substring(pos, p.Start - pos)));
                    var run = new Run(name.Substring(p.Start, p.Length));
                    Brush b = Get(p);
                    if (b != null) run.Foreground = b;
                    into.Inlines.Add(run);
                    pos = p.Start + p.Length;
                }
                if (pos < name.Length) into.Inlines.Add(new Run(name.Substring(pos)));
            }

            public Brush Get(PeekColor.Piece p)
            {
                switch (p.Kind)
                {
                    case PeekColor.Kind.Keyword: return Find("keyword");
                    case PeekColor.Kind.Type: return Find("cppType", "class name");
                    case PeekColor.Kind.Function: return Find("cppMemberFunction", "cppFunction", "method name");
                    case PeekColor.Kind.Parameter: return Find("cppParameter", "parameter name");
                    case PeekColor.Kind.Namespace: return Find("cppNamespace", "namespace name");
                    case PeekColor.Kind.Enumerator: return Find("cppEnumerator", "enum member name");
                    case PeekColor.Kind.Number: return Find("number");
                    case PeekColor.Kind.String: return Find("string");
                    case PeekColor.Kind.Operator: return Find("operator");
                    case PeekColor.Kind.Brace:
                        int k = p.Depth % RainbowCount;
                        return Find("viasfora.rainbow." + (k + 1)) ?? new SolidColorBrush((dark ? RainbowDark : RainbowLight)[k]);
                    default: return null;
                }
            }

            private Brush Find(params string[] names)
            {
                if (map == null || registry == null) return null;
                foreach (string name in names)
                {
                    try
                    {
                        IClassificationType t = registry.GetClassificationType(name);
                        if (t == null) continue;
                        var props = map.GetTextProperties(t);
                        if (!props.ForegroundBrushEmpty) return props.ForegroundBrush;
                    }
                    catch (Exception swallowed) { Safe.Ignore(swallowed); }
                }
                return null;
            }
        }
    }
}
