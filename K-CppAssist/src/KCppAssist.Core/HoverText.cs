using System;
using System.Collections.Generic;
using System.Text;

namespace KCppAssist
{
    /// <summary>VS のホバー(Quick Info)の宣言の文字を、namespace を省いた形・長い行を切らない形に直す。</summary>
    internal static class HoverText
    {
        /// <summary>VS の文字には、アイコンの種類を表すゼロ幅の文字(U+200B など)が混ざっている。それを除く。</summary>
        public static string Clean(string s)
        {
            if (string.IsNullOrEmpty(s)) return "";
            var sb = new StringBuilder(s.Length);
            foreach (char c in s)
                if (!(c >= '\u200B' && c <= '\u200F') && c != '\u2060' && c != '\uFEFF') sb.Append(c);
            return sb.ToString();
        }

        /// <summary>
        /// kinds(色分けの種類)と texts(文字)は、ホバーの 1 つの宣言を区切った単位。画面に出す文字を、単位ごとに返す。
        /// null は「出さない」。変えない単位は、texts と同じ文字列を返す。
        /// </summary>
        public static string[] Plan(IList<string> kinds, IList<string> texts, bool omitNamespace)
        {
            int n = texts.Count;
            var clean = new string[n];
            for (int i = 0; i < n; i++) clean[i] = Clean(texts[i]);
            var r = new string[n];
            for (int i = 0; i < n; i++) r[i] = texts[i];

            // 「namespace Prest::Gfx」は namespace そのものの説明なので、省かない
            if (omitNamespace && !(n > 0 && clean[0] == "namespace"))
                for (int i = 0; i + 1 < n; i++)
                    if (kinds[i] == "cppNamespace" && clean[i + 1] == "::") { r[i] = null; r[i + 1] = null; i++; }
            if (omitNamespace) ShortenBasic(clean, r);

            // VS は、長い宣言を 100 文字ほどで切って「改行 + 字下げ」を入れる。幅に合わせて折り返させるので、外す
            for (int i = 1; i < n; i++)
            {
                if (clean[i].Trim().Length > 0 || clean[i].IndexOf('\n') < 0) continue;
                string before = clean[i - 1];
                if (before == "::" || before == "(" || before == "<" || (before.Length > 0 && before.Trim().Length == 0)) r[i] = null;
                else if (before == ",") r[i] = " ";
            }
            return r;
        }

        /// <summary>basic_string&lt;char, char_traits&lt;char&gt;, allocator&lt;char&gt;&gt; を string にする。wstring、string_view、ostream なども同じ。</summary>
        private static void ShortenBasic(string[] clean, string[] r)
        {
            for (int i = 0; i + 2 < clean.Length; i++)
            {
                if (!clean[i].StartsWith("basic_", StringComparison.Ordinal) || clean[i + 1] != "<") continue;
                int depth = 0, end = -1;
                var args = new StringBuilder();
                for (int k = i + 1; k < clean.Length && end < 0; k++)
                {
                    if (clean[k] == "<") depth++;
                    else if (clean[k] == ">" && --depth == 0) { end = k; break; }
                    if (k > i + 1) args.Append(clean[k]);
                }
                if (end < 0) continue;
                string a = args.ToString().Replace(" ", "").Replace("\n", "").Replace("std::", "");
                string head = a.Split(',')[0], prefix;
                switch (head)
                {
                    case "char": prefix = ""; break;
                    case "wchar_t": prefix = "w"; break;
                    case "char8_t": prefix = "u8"; break;
                    case "char16_t": prefix = "u16"; break;
                    case "char32_t": prefix = "u32"; break;
                    default: continue;
                }
                // 標準の別名と同じになるのは、残りの引数が既定のときだけ(自前のアロケーターなどは、そのまま見せる)
                string traits = ",char_traits<" + head + ">", alloc = ",allocator<" + head + ">";
                string rest = a.Substring(head.Length);
                if (rest != "" && rest != traits && rest != traits + alloc) continue;
                r[i] = prefix + clean[i].Substring("basic_".Length);
                for (int k = i + 1; k <= end; k++) r[k] = null;
                i = end;
            }
        }

        /// <summary>省くと変わる所があるか(切り替えの行を出すかどうか)。</summary>
        public static bool HasOmission(IList<string> kinds, IList<string> texts)
        {
            foreach (string s in Plan(kinds, texts, true).Zip2(Plan(kinds, texts, false))) if (s != null) return true;
            return false;
        }

        private static IEnumerable<string> Zip2(this string[] a, string[] b)
        {
            for (int i = 0; i < a.Length; i++) yield return a[i] == b[i] ? null : "x";
        }
    }
}
