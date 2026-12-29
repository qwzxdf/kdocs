using System;
using System.Collections.Generic;

namespace KCppAssist
{
    /// <summary>小窓に出す関数の頭(1 行)を、色を付ける単位に分ける。エディターの色分けは待たず、文字だけで決める。</summary>
    internal static class PeekColor
    {
        public enum Kind { Text, Keyword, Type, Function, Parameter, Namespace, Enumerator, Number, String, Operator, Brace }

        public struct Piece
        {
            public int Start, Length;
            public Kind Kind;
            public int Depth;       // Brace のとき、ファイルの中での入れ子の深さ(0 から)
        }

        private static readonly HashSet<string> Keywords = new HashSet<string>(StringComparer.Ordinal)
        {
            "alignas", "auto", "bool", "char", "char8_t", "char16_t", "char32_t", "class", "concept", "const", "consteval", "constexpr", "constinit",
            "decltype", "default", "delete", "double", "enum", "explicit", "export", "extern", "false", "final", "float", "friend", "inline", "int",
            "long", "mutable", "new", "noexcept", "nullptr", "operator", "override", "register", "requires", "short", "signed", "sizeof", "static",
            "struct", "template", "this", "thread_local", "throw", "true", "typename", "union", "unsigned", "virtual", "void", "volatile", "wchar_t",
            "__declspec", "__cdecl", "__stdcall", "__vectorcall", "__forceinline",
        };

        public static bool IsKeyword(string word) { return Keywords.Contains(word); }

        // 後ろに型の名前が続く語。「const Foo」の Foo は、引数の名前ではなく型
        private static readonly HashSet<string> BeforeType = new HashSet<string>(StringComparer.Ordinal)
        {
            "const", "volatile", "struct", "class", "enum", "union", "typename", "register", "mutable",
        };

        /// <summary>text の pos の位置で、まだ閉じていない括弧(( [ {)の数。</summary>
        public static int DepthAt(string text, int pos)
        {
            string m = CppText.Mask(text);
            int d = 0;
            for (int i = 0; i < pos && i < m.Length; i++)
            {
                char c = m[i];
                if (c == '(' || c == '[' || c == '{') d++;
                else if ((c == ')' || c == ']' || c == '}') && d > 0) d--;
            }
            return d;
        }

        /// <summary>line(関数の頭の 1 行)を分ける。name は関数の名前、depth は line の先頭での括弧の深さ。空白は出さない。</summary>
        public static List<Piece> Split(string line, string name, int depth)
        {
            var r = new List<Piece>();
            int paren = 0, angle = 0;
            bool named = false, value = false;      // 関数の名前を過ぎたか、引数の既定値(= の後ろ)の中か
            string prev = "";
            int i = 0;
            while (i < line.Length)
            {
                char c = line[i];
                if (char.IsWhiteSpace(c)) { i++; continue; }
                int s = i;
                if (c == '"' || c == '\'')
                {
                    i++;
                    while (i < line.Length && line[i] != c) i += line[i] == '\\' ? 2 : 1;
                    i = Math.Min(i + 1, line.Length);
                    Add(r, s, i, Kind.String, 0);
                    prev = "\"";
                    continue;
                }
                if (char.IsDigit(c) || (c == '.' && i + 1 < line.Length && char.IsDigit(line[i + 1])))
                {
                    while (i < line.Length && (CppText.IsId(line[i]) || line[i] == '.' || line[i] == '\''
                        || ((line[i] == '+' || line[i] == '-') && "eEpP".IndexOf(line[i - 1]) >= 0 && !IsHex(line, s)))) i++;
                    Add(r, s, i, Kind.Number, 0);
                    prev = "0";
                    continue;
                }
                if (CppText.IsId(c))
                {
                    while (i < line.Length && CppText.IsId(line[i])) i++;
                    string w = line.Substring(s, i - s);
                    int n = i;
                    while (n < line.Length && line[n] == ' ') n++;
                    string next = n >= line.Length ? "" : line[n] == ':' && n + 1 < line.Length && line[n + 1] == ':' ? "::" : line[n].ToString();
                    Kind k;
                    if (Keywords.Contains(w)) k = Kind.Keyword;
                    else if (!named && paren == 0 && angle == 0 && next == "(" && (name == null || w == name.TrimStart('~'))) { k = Kind.Function; named = true; }
                    else if (next == "::") k = char.IsLower(w[0]) ? Kind.Namespace : Kind.Type;
                    else if (value) k = prev == "::" && next != "(" && next != "{" ? Kind.Enumerator : next == "(" || next == "{" ? Kind.Type : Kind.Text;
                    else if (paren > 0 && angle == 0 && IsParameter(prev, next)) k = Kind.Parameter;
                    else k = Kind.Type;
                    Add(r, s, i, k, 0);
                    prev = w;
                    continue;
                }
                i++;
                if (c == ':' && i < line.Length && line[i] == ':') { i++; Add(r, s, i, Kind.Operator, 0); prev = "::"; continue; }
                if (c == '(' || c == '[' || c == '{')
                {
                    if (c == '(') paren++;
                    Add(r, s, i, Kind.Brace, depth++);
                }
                else if (c == ')' || c == ']' || c == '}')
                {
                    if (c == ')' && paren > 0) paren--;
                    if (paren == 0) value = false;
                    depth = Math.Max(0, depth - 1);
                    Add(r, s, i, Kind.Brace, depth);
                }
                else
                {
                    if (c == '<') { if (!value) angle++; }
                    else if (c == '>') { if (angle > 0 && prev != "-") angle--; }
                    else if (c == '=' && paren > 0 && angle == 0) value = true;
                    else if (c == ',' && paren <= 1) value = false;
                    Add(r, s, i, Kind.Operator, 0);
                }
                prev = c.ToString();
            }
            return r;
        }

        private static bool IsParameter(string prev, string next)
        {
            if (next != "," && next != ")" && next != "=" && next != "[" && next != "") return false;
            if (prev == "*" || prev == "&" || prev == ">" || prev == "]" || prev == ".") return true;
            return prev.Length > 0 && CppText.IsId(prev[0]) && !BeforeType.Contains(prev);
        }

        private static bool IsHex(string s, int at) { return at + 1 < s.Length && s[at] == '0' && (s[at + 1] == 'x' || s[at + 1] == 'X'); }

        private static void Add(List<Piece> r, int s, int e, Kind k, int depth) { r.Add(new Piece { Start = s, Length = e - s, Kind = k, Depth = depth }); }
    }
}
