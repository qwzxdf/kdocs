using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Text.RegularExpressions;

namespace KCppAssist
{
    /// <summary>
    /// ファイルで使っている型のうち、まだ #include していないものを探すための部品(まとめて足す項目で使う)。VS に依存しない。
    /// ここでは「型として使っている名前」と「#include をたどって届くヘッダー」を求める。名前とヘッダーの対応は、呼び出し側が決める。
    /// </summary>
    internal static class MissingTypes
    {
        /// <summary>型として使っている名前。Written は書いてあるとおり(「Prest::Scene」)、Name は最後の名前。</summary>
        public sealed class Use
        {
            public string Name;
            public string Written;
            public int Pos;
            public string Qualifier { get { int k = Written.LastIndexOf("::", StringComparison.Ordinal); return k < 0 ? "" : Written.Substring(0, k); } }
        }

        private static readonly Regex Chain = new Regex(@"(?<![\w.])(?:::\s*)?[A-Za-z_]\w*(?:\s*::\s*[A-Za-z_]\w*)*", RegexOptions.Compiled);
        private static readonly Regex EnumBody = new Regex(@"\benum\b[^;{}()]*\{[^{}]*\}", RegexOptions.Compiled);
        private static readonly Regex ForwardLine = new Regex(@"(?<!\bfriend\s+)\b(?:class|struct)\s+(?:[A-Z][A-Z0-9_]*_API\s+)?([A-Za-z_]\w*)\s*;", RegexOptions.Compiled);
        private static readonly Regex TemplateParam = new Regex(@"[<,]\s*(?:typename|class)\s*(?:\.\.\.)?\s*([A-Za-z_]\w*)", RegexOptions.Compiled);

        // 前にあっても「型 名前」の型にはならない語(この後ろの名前は、変数名ではなく、型や式)
        private static readonly HashSet<string> NotType = new HashSet<string>(StringComparer.Ordinal)
        {
            "return", "const", "constexpr", "consteval", "constinit", "static", "inline", "virtual", "explicit", "mutable", "extern", "volatile", "typename",
            "new", "delete", "public", "private", "protected", "using", "typedef", "else", "do", "case", "throw", "co_return", "co_await", "co_yield",
            "template", "class", "struct", "enum", "union", "friend", "namespace", "if", "for", "while", "switch", "default", "this", "true", "false", "nullptr", "auto", "void",
            "thread_local", "noexcept", "override", "final", "requires", "operator", "sizeof", "alignof", "and", "or", "not", "in",
        };

        /// <summary>
        /// 型として使っている名前を、最初に出てきた順に集める(同じ書き方は 1 回)。
        /// 変数・関数の名前、メンバーの参照(a.b、a->b)、列挙子、宣言(class X;)、このファイルで定義・宣言している名前は除く。
        /// </summary>
        public static List<Use> Uses(string text)
        {
            string m = EnumBody.Replace(CppText.Mask(text), x =>
            {
                int open = x.Value.IndexOf('{');        // 列挙子の並びだけを空白にする(基底の型は残す)
                return x.Value.Substring(0, open) + new string(' ', x.Length - open);
            });
            var own = new HashSet<string>(TypeIndex.ParseTypes(text), StringComparer.Ordinal);
            foreach (var s in Scopes.Parse(text)) if (s.IsClass && s.Name != null) own.Add(s.Name);
            foreach (Match x in Regex.Matches(m, @"\benum\s+(?:class\s+|struct\s+)?([A-Za-z_]\w*)")) own.Add(x.Groups[1].Value);
            foreach (Match x in Regex.Matches(m, @"\busing\s+([A-Za-z_]\w*)\s*=")) own.Add(x.Groups[1].Value);
            foreach (Match x in TemplateParam.Matches(m)) own.Add(x.Groups[1].Value);

            // 前方宣言してある名前。friend class X; は、前方宣言の代わりにならない
            foreach (Match x in ForwardLine.Matches(m)) own.Add(x.Groups[1].Value);

            var list = new List<Use>();
            var seen = new HashSet<string>(StringComparer.Ordinal);
            foreach (Match x in Chain.Matches(m))
            {
                string w = Regex.Replace(x.Value, @"\s+", "");
                if (w.StartsWith("::", StringComparison.Ordinal)) w = w.Substring(2);
                string head = w.Split(':')[0];
                if (NotType.Contains(head)) continue;
                int after = x.Index + x.Length;
                while (after < m.Length && char.IsWhiteSpace(m[after])) after++;
                char next = after < m.Length ? m[after] : '\0';
                int b = x.Index - 1;
                while (b >= 0 && char.IsWhiteSpace(m[b])) b--;
                char prev = b >= 0 ? m[b] : '\0';
                if (prev == '>' && b > 0 && m[b - 1] == '-') continue;          // a->b
                if (prev == '~') continue;
                string prevWord = "";
                if (CppText.IsId(prev))
                {
                    int s = b;
                    while (s > 0 && CppText.IsId(m[s - 1])) s--;
                    prevWord = m.Substring(s, b - s + 1);
                }
                if (prevWord == "namespace" || prevWord == "class" || prevWord == "struct" || prevWord == "union" || prevWord == "enum" || prevWord == "goto") continue;
                // 「型 名前」の名前。API マクロ(全部大文字)の後ろは型
                bool macro = prevWord.Length > 1 && prevWord.All(c => char.IsUpper(c) || char.IsDigit(c) || c == '_');
                bool declares = (prevWord.Length > 0 && !macro && (prevWord == "auto" || prevWord == "void" || !NotType.Contains(prevWord))) || prev == '>'
                    || ((prev == '*' || prev == '&') && (next == '(' || next == ';' || next == '=' || next == ',' || next == ')' || next == '[' || next == '{'));
                if (declares && w.IndexOf(':') < 0) continue;
                if (w.StartsWith("std::", StringComparison.Ordinal) && next == '(') continue;        // std::move( などの関数
                foreach (string part in Prefixes(w))
                {
                    string last = part.Substring(part.LastIndexOf(':') + 1);
                    if (own.Contains(head) || own.Contains(last)) break;
                    if (seen.Add(part)) list.Add(new Use { Name = last, Written = part, Pos = x.Index });
                }
            }
            return list;
        }

        /// <summary>「a::B::c」なら a、a::B、a::B::c。「Enemy::State」のように、途中の名前が型のこともあるため。</summary>
        private static IEnumerable<string> Prefixes(string w)
        {
            for (int k = w.IndexOf("::", StringComparison.Ordinal); k > 0; k = w.IndexOf("::", k + 2, StringComparison.Ordinal)) yield return w.Substring(0, k);
            yield return w;
        }

        /// <summary>ヘッダーの文字で、型 name を囲む namespace。見つからなければ null。</summary>
        public static List<string> NamespaceOf(string header, string name)
        {
            string n = Regex.Escape(name);
            var m = Regex.Match(CppText.Mask(header), @"\b(?:class|struct|union|enum)\b[^;{}()=<>]*?\b" + n + @"\b\s*(?:final\s*)?(?::[^;{}]*)?\{|\busing\s+" + n + @"\s*=|\btypedef\b[^;{}]*?\b" + n + @"\s*\)?[^;{}]*;");
            if (!m.Success) return null;
            var inner = Scopes.Parse(header).Where(s => !s.IsClass && s.Open < m.Index && m.Index < s.Close).OrderByDescending(s => s.Open).FirstOrDefault();
            return inner == null ? new List<string>() : inner.Chain();
        }

        /// <summary>
        /// text の中で use と書いた型が、namespace ns の型を指せるか。修飾があれば、その名前が ns の終わりに合うこと。
        /// なければ、書いた場所を囲む namespace から見えるか、using namespace していること。
        /// </summary>
        public static bool Visible(string text, Use use, List<string> ns)
        {
            if (ns == null) return false;
            string q = use.Qualifier, full = string.Join("::", ns);
            if (q.Length > 0) return full == q || full.EndsWith("::" + q, StringComparison.Ordinal);
            if (ns.Count == 0) return true;
            foreach (var s in Scopes.Parse(text).Where(s => !s.IsClass))
            {
                var c = s.Chain();
                // 無名 namespace や、cpp の外側で書いた「Prest::Foo::Bar()」の中も、同じファイルの namespace が見えるものとして扱う
                if (c.Count >= ns.Count && c.Take(ns.Count).SequenceEqual(ns)) return true;
            }
            string m = CppText.Mask(text);
            return Regex.IsMatch(m, @"\busing\s+namespace\s+" + Regex.Escape(full) + @"\s*;") || Regex.IsMatch(m, @"\busing\s+" + Regex.Escape(full + "::" + use.Name) + @"\s*;");
        }

        /// <summary>
        /// first から #include をたどって届くファイル(first を含む)。includes はファイルの中の #include、resolve は #include とそれを書いたファイルから、実際のファイル(なければ null)。
        /// </summary>
        public static HashSet<string> Reach(IEnumerable<string> first, Func<string, IEnumerable<IncludeTidy.Item>> includes, Func<IncludeTidy.Item, string, string> resolve, int limit = 3000)
        {
            var seen = new HashSet<string>(StringComparer.OrdinalIgnoreCase);
            var queue = new Queue<string>(first);
            while (queue.Count > 0 && seen.Count < limit)
            {
                string f = queue.Dequeue();
                if (!seen.Add(f)) continue;
                foreach (var it in includes(f))
                {
                    string next = resolve(it, f);
                    if (next != null && !seen.Contains(next)) queue.Enqueue(next);
                }
            }
            return seen;
        }

        private static readonly Regex IncludeArg = new Regex(@"\G#[ \t]*include[ \t]*([<""])([^>""\r\n]+)[>""]", RegexOptions.Compiled);

        /// <summary>text の #include のヘッダーだけを集める(IncludeTidy.Parse と違い、行の位置や #if は見ない。大量のファイルを読むとき用)。</summary>
        public static List<IncludeTidy.Item> IncludesIn(string text)
        {
            var list = new List<IncludeTidy.Item>();
            for (int i = text.IndexOf('#'); i >= 0; i = text.IndexOf('#', i + 1))
            {
                int b = i - 1;
                while (b >= 0 && (text[b] == ' ' || text[b] == '\t')) b--;
                if (b >= 0 && text[b] != '\n' && text[b] != '\uFEFF') continue;
                var x = IncludeArg.Match(text, i);
                if (x.Success) list.Add(new IncludeTidy.Item { Angle = x.Groups[1].Value == "<", Path = x.Groups[2].Value });
            }
            return list;
        }

        /// <summary>プロジェクト(.vcxproj)が、すべてのファイルに先に読ませるヘッダー(強制インクルードと、使っているプリコンパイル済みヘッダー)。</summary>
        public static List<string> ForcedHeaders(string vcxproj)
        {
            var list = new List<string>();
            foreach (Match x in Regex.Matches(vcxproj ?? "", @"<ForcedIncludeFiles[^>]*>([^<]*)<")) list.AddRange(x.Groups[1].Value.Split(';'));
            if (Regex.IsMatch(vcxproj ?? "", @"<PrecompiledHeader(?:\s[^>]*)?>\s*Use\s*<"))
                foreach (Match x in Regex.Matches(vcxproj, @"<PrecompiledHeaderFile[^>]*>([^<]*)<")) list.Add(x.Groups[1].Value);
            return list.Select(s => s.Trim().Trim('"')).Where(s => s.Length > 0 && !s.Contains("%(") && !s.Contains("$(")).Distinct(StringComparer.OrdinalIgnoreCase).ToList();
        }
    }
}
