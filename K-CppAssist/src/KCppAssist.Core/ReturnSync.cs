using System;
using System.Collections.Generic;
using System.Linq;
using System.Text.RegularExpressions;

namespace KCppAssist
{
    /// <summary>関数の戻り値の型と、後ろの const を、宣言と定義で合わせる。VS に依存しない。</summary>
    internal static class ReturnSync
    {
        /// <summary>関数の戻り値の型。virtual・static・属性・export マクロ・呼び出し規約は含まない。</summary>
        public sealed class Info
        {
            public string Type;         // 空白を整えた型
            public int Start, Length;   // 元の文字での範囲
            public bool Trailing;       // auto F() -> T の T
        }

        private static readonly Regex Lead = new Regex(
            @"\G(?:\s+|\[\[.*?\]\]|(?:__declspec|alignas)\s*\([^)]*\)|(?:public|protected|private)\s*:(?!:)"
            + @"|(?:virtual|static|explicit|inline|constexpr|consteval|constinit|friend|extern|__inline|__forceinline|FORCEINLINE)\b"
            + @"|_[A-Z][A-Za-z0-9_]*_(?!\w)(?:\s*\([^)]*\))?"
            + @"|(?:[A-Z][A-Z0-9_]*_API|[A-Z][A-Z0-9_]*EXPORTS?)\b)", RegexOptions.Compiled | RegexOptions.Singleline);
        private static readonly Regex TemplateHead = new Regex(@"\G\s*template\s*<", RegexOptions.Compiled);
        private static readonly Regex Calling = new Regex(@"\s*\b(?:__cdecl|__stdcall|__fastcall|__vectorcall|__thiscall|WINAPI|CALLBACK|APIENTRY|STDMETHODCALLTYPE|XM_CALLCONV)\s*$", RegexOptions.Compiled);
        private static readonly Regex Refuse = new Regex(@"[()=;{}]|\b(?:virtual|static|inline|constexpr|consteval|friend|extern|template|requires|operator|using|typedef|return|public|private|protected)\b", RegexOptions.Compiled);
        private static readonly Regex MacroWord = new Regex(@"\G[A-Z][A-Z0-9_]+\s+", RegexOptions.Compiled);
        private static readonly HashSet<string> Cv = new HashSet<string> { "const", "volatile", "struct", "class", "enum", "union", "typename" };
        private static readonly HashSet<string> Modifiers = new HashSet<string> { "unsigned", "signed", "long", "short" };
        private static readonly HashSet<string> Basic = new HashSet<string> { "int", "char", "float", "double", "bool", "void", "auto", "wchar_t", "char8_t", "char16_t", "char32_t" };

        /// <summary>戻り値の型を読む。コンストラクター、書きかけ、読み切れない書き方なら null。</summary>
        public static Info Read(string text, FunctionScan.Sig s)
        {
            if (s.Class != null && s.Name == s.Class) return null;
            string m = CppText.Mask(text);
            int p = s.PrefixStart, end = s.NameStart;
            while (p < end)
            {
                var t = TemplateHead.Match(m, p, end - p);
                if (t.Success)
                {
                    int close = FunctionScan.MatchClose(m, t.Index + t.Length - 1, '<', '>');
                    if (close < 0 || close >= end) return null;
                    p = close + 1;
                    continue;
                }
                var l = Lead.Match(m, p, end - p);
                if (!l.Success || l.Length == 0) break;
                p = l.Index + l.Length;
            }
            if (p >= end) return null;
            string body = m.Substring(p, end - p).TrimEnd();
            for (var c = Calling.Match(body); c.Success; c = Calling.Match(body)) body = body.Substring(0, c.Index);
            // 知らないマクロ(MY_NODISCARD bool F())は、型として読めるところまで飛ばす
            while (!Plausible(body))
            {
                var mw = MacroWord.Match(body);
                if (!mw.Success) return null;
                p += mw.Length;
                body = body.Substring(mw.Length);
            }
            if (Norm(body) == "auto")
            {
                var tr = ReadTrailing(m, s);
                if (tr != null) return tr;
                if (TailArrow(m, s) >= 0) return null;     // 「->」のあとが書きかけ
            }
            return new Info { Type = Norm(body), Start = p, Length = body.Length };
        }

        private static int TailEnd(FunctionScan.Sig s) { return s.HasBody ? s.BodyOpen : s.End; }

        /// <summary>「)」のあとの、括弧の外にある「->」の位置。なければ -1。</summary>
        private static int TailArrow(string m, FunctionScan.Sig s)
        {
            int depth = 0;
            for (int i = s.Close + 1, e = TailEnd(s); i + 1 < e; i++)
            {
                if (m[i] == '(') depth++;
                else if (m[i] == ')') depth--;
                else if (depth == 0 && m[i] == '-' && m[i + 1] == '>') return i;
            }
            return -1;
        }

        private static readonly Regex TailStop = new Regex(@"\b(?:override|final|requires)\b|=", RegexOptions.Compiled);

        private static Info ReadTrailing(string m, FunctionScan.Sig s)
        {
            int a = TailArrow(m, s);
            if (a < 0) return null;
            int st = a + 2, e = TailEnd(s);
            var stop = TailStop.Match(m, st, Math.Max(0, e - st));
            if (stop.Success) e = stop.Index;
            while (st < e && char.IsWhiteSpace(m[st])) st++;
            while (e > st && char.IsWhiteSpace(m[e - 1])) e--;
            if (e <= st) return null;
            string body = m.Substring(st, e - st);
            return Plausible(body) ? new Info { Type = Norm(body), Start = st, Length = e - st, Trailing = true } : null;
        }

        /// <summary>1 つの型として読めるか。書きかけ(「const」だけ)や、前の行の書きかけが混ざったもの(「foo bool」)は false。</summary>
        private static bool Plausible(string t)
        {
            if (string.IsNullOrWhiteSpace(t) || Refuse.IsMatch(t)) return false;
            string flat = t;
            for (string prev = null; prev != flat;) { prev = flat; flat = Regex.Replace(flat, @"<[^<>]*>", ""); }
            if (flat.IndexOfAny(new[] { '<', '>', ',', '[', ']', '#' }) >= 0) return false;
            flat = Regex.Replace(flat, @"\s*::\s*", "::");
            if (flat.TrimEnd().EndsWith("::", StringComparison.Ordinal)) return false;
            int named = 0, basic = 0, mod = 0;
            foreach (Match w in Regex.Matches(flat, @"[\w:]+"))
            {
                if (Cv.Contains(w.Value)) continue;
                if (Modifiers.Contains(w.Value)) mod++;
                else if (Basic.Contains(w.Value)) basic++;
                else named++;
            }
            if (named > 0) return named == 1 && basic == 0 && mod == 0;
            return basic <= 1 && basic + mod > 0;
        }

        public static string Norm(string t)
        {
            t = Regex.Replace(t, @"\s+", " ").Trim();
            t = Regex.Replace(t, @"\s*(::|<|\()\s*", "$1");
            t = Regex.Replace(t, @"\s+([>,)*&])", "$1");
            t = Regex.Replace(t, @"([*&])(?=\w)", "$1 ");
            return Regex.Replace(t, @",\s*", ", ");
        }

        /// <summary>クラスの中では要らない修飾を外す(Player の関数の「Player::State」→「State」)。</summary>
        public static string Unqualify(string type, FunctionScan.Sig s)
        {
            if (s.Class == null) return type;
            for (int i = 0; i < s.Chain.Count; i++)
                type = Regex.Replace(type, @"(?<![\w:])" + string.Join("::", s.Chain.Skip(i).Select(Regex.Escape)) + @"::(?=[A-Za-z_])", "");
            return type;
        }

        /// <summary>同じ型かを比べる形。クラスの修飾と、const の前後の違いを除く。</summary>
        public static string Key(string type, FunctionScan.Sig s)
        {
            string t = Regex.Replace(Unqualify(Norm(type), s), @"\s*([*&])\s*", "$1");
            return Regex.Replace(t, @"^([A-Za-z_][\w:]*(?:<.*>)?) const(?=[*&]|$)", "const $1");
        }

        /// <summary>src の戻り値の型を dst に写す編集(位置, 長さ, 文字)。もう同じか、読めなければ null。</summary>
        public static Tuple<int, int, string> PlanType(string srcText, FunctionScan.Sig src, string dstText, FunctionScan.Sig dst)
        {
            Info a = Read(srcText, src), b = Read(dstText, dst);
            if (a == null || b == null || Key(a.Type, src) == Key(b.Type, dst)) return null;
            string type = Unqualify(a.Type, src);
            // クラスの外の定義では、戻り値はクラスの外で読まれる。入れ子の型には Player:: が要る(後置の戻り値には要らない)
            if (dst.Class != null && !dst.InClass && !b.Trailing)
            {
                var quals = dst.Chain.Skip(dst.Enclosing).ToList();
                if (quals.Count > 0)
                    foreach (string nested in DefinitionGen.NestedTypes(srcText, src))
                        type = Regex.Replace(type, @"(?<![\w:])" + Regex.Escape(nested) + @"\b(?!::)", string.Join("::", quals) + "::" + nested);
            }
            // 「int*F()」のように、型と名前がくっついている所に、語で終わる型を入れるときは空白を足す
            int e = b.Start + b.Length;
            if (e < dstText.Length && CppText.IsId(dstText[e]) && CppText.IsId(type[type.Length - 1])) type += " ";
            return Tuple.Create(b.Start, b.Length, type);
        }

        /// <summary>「)」のあとの const を、付けるか外す編集。もう合っていれば null。</summary>
        public static Tuple<int, int, string> PlanConst(string text, FunctionScan.Sig s, bool want)
        {
            if (s.IsConst == want || s.Class == null) return null;
            if (want) return Tuple.Create(s.Close + 1, 0, " const");
            string m = CppText.Mask(text);
            int e = s.HasBody ? (s.InitStart >= 0 ? s.InitStart : s.BodyOpen) : s.End;
            var c = new Regex(@"\s*\bconst\b").Match(m, s.Close + 1, e - s.Close - 1);
            return c.Success ? Tuple.Create(c.Index, c.Length, "") : null;
        }

        private static readonly Regex CommentRx = new Regex(@"/\*.*?\*/|//[^\r\n]*", RegexOptions.Singleline | RegexOptions.Compiled);

        /// <summary>
        /// 関数の頭を 1 行にして、変わった所(changeStart から changeLength)の前・中・後ろに分ける。小窓に出すためのもの。
        /// 長いときは、変わった所が見えるように前と後ろを「…」で省く。
        /// </summary>
        public static string[] HeadLine(string text, FunctionScan.Sig s, int changeStart, int changeLength, int max = 110)
        {
            string m = CppText.Mask(text);
            int st = s.PrefixStart;
            while (st < s.NameStart && char.IsWhiteSpace(m[st])) st++;
            int e = s.HasBody ? (s.InitStart >= 0 ? s.InitStart : s.BodyOpen) : Math.Min(s.End + 1, text.Length);
            int a = Math.Max(st, Math.Min(changeStart, e)), b = Math.Max(a, Math.Min(changeStart + changeLength, e));
            Func<int, int, string> cut = (x, y) => Regex.Replace(CommentRx.Replace(text.Substring(x, y - x), " "), @"\s+", " ");
            string p = cut(st, a).TrimStart(), q = cut(a, b), r = cut(b, e).TrimEnd();
            int over = p.Length + q.Length + r.Length - max;
            if (over > 0 && p.Length > 40)
            {
                int k = Math.Min(over, p.Length - 40);
                p = "…" + p.Substring(k);
                over -= k;
            }
            if (over > 0 && r.Length > 20) r = r.Substring(0, Math.Max(20, r.Length - over)) + "…";
            return new[] { p, q, r };
        }
    }
}
