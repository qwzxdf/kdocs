using System;
using System.Collections.Generic;
using System.Linq;
using System.Text.RegularExpressions;

namespace KCppAssist
{
    /// <summary>
    /// 「for (images」まで打ったら、images の型を調べて、入れ物なら「const auto&amp; image : images) { }」まで書く。VS に依存しない。
    /// ほかの変数のメンバーの名前だけを打ったとき(引数 in_model の images)は、「in_model.images」と書く。
    /// </summary>
    internal static class RangeForGen
    {
        public sealed class Plan
        {
            public int Position;     // 置き換える範囲(「(」の次から行の終わりまで)
            public int Length;
            public string Text;
            public int Caret;        // Text の中の、キャレットを置く位置
            public string Indent;    // for の行の字下げ
        }

        private static readonly Regex Head = new Regex(
            @"^\s*for\s*\(\s*(?<expr>(?:this\s*->\s*)?[A-Za-z_]\w*(?:(?:\.|->)[A-Za-z_]\w*)*)\s*(?<close>\)\s*)?$", RegexOptions.Compiled);

        /// <summary>
        /// キャレットより前の行 before と後ろ after が、「for (式」まで打った形か。自動で補われた「)」は、キャレットの右でも左でもよい。
        /// open は「(」の次の桁。
        /// </summary>
        public static bool Context(string before, string after, out int open, out string expr)
        {
            open = 0; expr = null;
            string rest = after.Trim();
            if (rest.Length != 0 && rest != ")") return false;
            var hit = Head.Match(before);
            if (!hit.Success || (hit.Groups["close"].Success && rest.Length != 0)) return false;
            open = before.IndexOf('(') + 1;
            expr = Regex.Replace(hit.Groups["expr"].Value, @"\s+", "");
            return !IsNumber(expr) && expr != "this";
        }

        /// <summary>
        /// 下書きを作る。asked は、Tab を押したとき: 型が分からなくても、数でなければ作る。classText は、クラスの名前から、定義しているファイルの文字を返す。
        /// </summary>
        public static Plan Make(string text, int caret, bool asked, string unit, Func<string, string> classText)
        {
            int ls = caret == 0 ? 0 : text.LastIndexOf('\n', caret - 1) + 1;
            int le = text.IndexOf('\n', caret);
            if (le < 0) le = text.Length;
            if (le > ls && text[le - 1] == '\r') le--;
            if (le < caret) return null;
            int open;
            string expr;
            if (!Context(text.Substring(ls, caret - ls), text.Substring(caret, le - caret), out open, out expr)) return null;
            string m = CppText.Mask(text);
            if (m.Substring(ls, open).Trim().Length == 0) return null;       // コメントか文字列の中

            string type = ExprTypeOf(text, m, ls, expr, classText);
            bool deduced = type != null && Regex.IsMatch(type, @"\bauto\b");     // auto で受けた変数。型は分からない
            if (deduced) type = null;
            if (type == null && !deduced && expr.All(CppText.IsId)) expr = MemberOfOther(text, m, ls, expr, classText, out type) ?? expr;
            bool? map = type == null ? null : RangeKind(type);
            if (map == null && (!asked || (type != null && IsNumber(type)))) return null;

            string line = text.Substring(ls, caret - ls);
            string indent = line.Substring(0, line.Length - line.TrimStart().Length);
            string eol = CppText.Eol(text);
            string head = "const auto& " + (map == true ? "[key, value]" : ElementName(expr)) + " : " + expr + ") {" + eol + indent + unit;
            return new Plan { Position = ls + open, Length = le - ls - open, Text = head + eol + indent + "}", Caret = head.Length, Indent = indent };
        }

        /// <summary>「a.b->c」の型。分からなければ null。</summary>
        private static string ExprTypeOf(string text, string m, int ls, string expr, Func<string, string> classText)
        {
            bool self = expr.StartsWith("this->", StringComparison.Ordinal);
            string[] names = (self ? expr.Substring(6) : expr).Split(new[] { ".", "->" }, StringSplitOptions.None);
            string type = MakeUniqueGen.TypeOf(text, m, ls, names[0], self, classText);
            for (int i = 1; i < names.Length && type != null; i++) type = FieldOf(type, names[i], text, classText);
            return type;
        }

        private static string FieldOf(string type, string field, string text, Func<string, string> classText)
        {
            // スマート ポインターは、指す先のクラスを見る
            var smart = Regex.Match(type, @"\b(?:unique_ptr|shared_ptr)\s*<\s*(.+?)\s*>\s*[&*]*$");
            string cls = BaseName(smart.Success ? smart.Groups[1].Value : type);
            if (cls.Length == 0) return null;
            string src = CallCheck.DefinesClass(text, cls) ? text : classText(cls);
            return src == null ? null : SymbolScan.FieldType(src, cls, field);
        }

        /// <summary>同じ関数の変数か引数のうち、name という入れ物のメンバーを持つ物の式(in_model.images)。後ろで宣言した物を優先する。</summary>
        private static string MemberOfOther(string text, string m, int ls, string name, Func<string, string> classText, out string type)
        {
            type = null;
            var sig = MakeUniqueGen.Enclosing(text, ls);
            if (sig == null) return null;
            string region = m.Substring(sig.PrefixStart, ls - sig.PrefixStart);
            var found = Regex.Matches(region,
                @"(?<![\w.>])(?<type>(?:[A-Za-z_]\w*\s*::\s*)*[A-Za-z_]\w*(?:\s*<[^<>;{}()]*>)?)(?<ptr>\s*(?:const\s*)?[&*\s]\s*)(?<name>[A-Za-z_]\w*)\s*(?=[,)=;{])");
            foreach (Match x in found.Cast<Match>().Reverse().Take(12))
            {
                string t = Regex.Replace(x.Groups["type"].Value, @"\s+", "");
                if (IsNumber(t) || t == "return" || t == "delete" || t == "new" || t == "else" || t == "throw" || t == "using") continue;
                string field = FieldOf(t, name, text, classText);
                if (field == null || RangeKind(field) == null) continue;
                type = field;
                bool pointer = x.Groups["ptr"].Value.IndexOf('*') >= 0 || Regex.IsMatch(t, @"\b(?:unique_ptr|shared_ptr)\s*<");
                return x.Groups["name"].Value + (pointer ? "->" : ".") + name;
            }
            return null;
        }

        /// <summary>型の、「&lt;…&gt;」や const・「&amp;」や名前空間を除いた名前。</summary>
        private static string BaseName(string type)
        {
            string t = Regex.Replace(type, @"\b(?:const|static|inline|mutable|constexpr|volatile|typename)\b", " ").Trim();
            int cut = t.IndexOfAny(new[] { '<', '&', '*', ' ', '[' });
            if (cut >= 0) t = t.Substring(0, cut);
            int ns = t.LastIndexOf("::", StringComparison.Ordinal);
            return ns < 0 ? t : t.Substring(ns + 2);
        }

        /// <summary>範囲 for で回せる型なら、キーと値の組か。回せないか分からなければ null。</summary>
        public static bool? RangeKind(string type)
        {
            if (type.TrimEnd().EndsWith("*", StringComparison.Ordinal)) return null;
            string b = BaseName(type);
            if (Regex.IsMatch(b, @"^(?:unordered_|flat_)?(?:multi)?map$")) return true;
            string l = b.ToLowerInvariant();
            // 自作の入れ物(small_vector など)は、名前で見分ける。C の配列は「[」が付く
            if (Regex.IsMatch(l, @"^(?:deque|list|forward_list|(?:unordered_|flat_)?(?:multi)?set|span|w?string|u8string|string_view|initializer_list)$")
                || l.EndsWith("vector", StringComparison.Ordinal) || l.EndsWith("array", StringComparison.Ordinal) || type.TrimEnd().EndsWith("]", StringComparison.Ordinal)) return false;
            return null;
        }

        private static bool IsNumber(string type)
        {
            return !Regex.IsMatch(type, @"[<*]")
                && Regex.IsMatch(BaseName(type), @"^(?:int|unsigned|signed|short|long|char|bool|float|double|size_t|ptrdiff_t|u?int(?:8|16|32|64)_t|[iu](?:8|16|32|64)|f(?:32|64))$")
                || type == "auto" || type == "const";
        }

        /// <summary>入れ物の名前から、要素の名前を作る(images → image)。作れなければ item。</summary>
        public static string ElementName(string expr)
        {
            string n = Regex.Match(expr, @"\w+$").Value;
            if (n.StartsWith("m_", StringComparison.Ordinal)) n = n.Substring(2);
            n = Regex.Replace(n.TrimEnd('_'), "_(?:list|array|vector)$", "");
            foreach (var p in new[] { "vertices:vertex", "indices:index", "matrices:matrix", "children:child" })
            {
                string[] w = p.Split(':');
                if (n.EndsWith(w[0], StringComparison.Ordinal)) return n.Substring(0, n.Length - w[0].Length) + w[1];
            }
            if (n.Length > 3 && n.EndsWith("ies", StringComparison.Ordinal)) return n.Substring(0, n.Length - 3) + "y";
            if (Regex.IsMatch(n, "(?:sh|ch|x|ss)es$")) return n.Substring(0, n.Length - 2);
            return n.Length > 1 && Regex.IsMatch(n, "[^s]s$") ? n.Substring(0, n.Length - 1) : "item";
        }
    }
}
