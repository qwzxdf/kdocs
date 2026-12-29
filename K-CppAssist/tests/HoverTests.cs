using System;
using System.Collections.Generic;
using System.Linq;
using System.Text.RegularExpressions;
using KCppAssist;

/// <summary>ホバーの宣言から namespace を省く処理(HoverText)のテスト。「@」で始まる語は namespace。</summary>
internal static class HoverTests
{
    private static int pass, fail;

    private static string Run(string s, bool omit)
    {
        var kinds = new List<string>(); var texts = new List<string>();
        foreach (Match m in Regex.Matches(s, @"@\w+|\w+|::|&&|\n *| +|."))
        {
            bool ns = m.Value[0] == '@';
            kinds.Add(ns ? "cppNamespace" : "x"); texts.Add(ns ? "\u200B\u200C" + m.Value.Substring(1) + "\u200B" : m.Value);
        }
        return string.Concat(HoverText.Plan(kinds, texts, omit).Where(x => x != null).Select(HoverText.Clean));
    }

    private static void Check(string name, string s, bool omit, string want)
    {
        string got = Run(s, omit);
        if (got == want) pass++;
        else { fail++; Console.WriteLine("NG hover " + name + "\n  got : " + got + "\n  want: " + want); }
    }

    private static int Main()
    {
        Check("省く", "@std::unique_ptr<@Prest::@Gfx::Tex> &", true, "unique_ptr<Tex> &");
        Check("省かない", "@std::unique_ptr<@Prest::@Gfx::Tex> &", false, "std::unique_ptr<Prest::Gfx::Tex> &");
        Check("クラスの :: は残す", "@std::vector<int>::iterator", true, "vector<int>::iterator");
        Check("namespace そのもの", "namespace @Prest::@Gfx", true, "namespace Prest::Gfx");
        Check("改行を外す", "@std::vector<int>::\n    emplace_back(int a,\n    int b)", false, "std::vector<int>::emplace_back(int a, int b)");
        Check("改行の前が namespace", "f(int a, @Prest::\n    Kind k)", true, "f(int a, Kind k)");
        Check("ほかの改行は残す", "a;\n    b", true, "a;\n    b");
        string str = "@std::basic_string<char, @std::char_traits<char>, @std::allocator<char>>";
        Check("string", "const " + str + " &s", true, "const string &s");
        Check("string を元に戻す", str, false, "std::basic_string<char, std::char_traits<char>, std::allocator<char>>");
        Check("入れ子の string", "@std::vector<" + str + ">", true, "vector<string>");
        Check("2 つの string", "f(" + str + " a, " + str + " b)", true, "f(string a, string b)");
        Check("wstring_view", "@std::basic_string_view<wchar_t, @std::char_traits<wchar_t>>", true, "wstring_view");
        Check("u8string", "@std::basic_string<char8_t>", true, "u8string");
        Check("ostream", "@std::basic_ostream<char, @std::char_traits<char>> &", true, "ostream &");
        Check("自前のアロケーター", "@std::basic_string<char, @std::char_traits<char>, @My::Alloc<char>>", true, "basic_string<char, char_traits<char>, Alloc<char>>");
        Check("文字の型が不明", "@std::basic_string<...>", true, "basic_string<...>");
        Check("テンプレートの引数", "@std::basic_string<_Elem, _Traits, _Alloc>", true, "basic_string<_Elem, _Traits, _Alloc>");
        Console.WriteLine("hover: pass=" + pass + " fail=" + fail);
        return fail == 0 ? 0 : 1;
    }
}
