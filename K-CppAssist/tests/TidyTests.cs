using System;
using System.Collections.Generic;
using System.Linq;
using KCppAssist;

/// <summary>#include の整理と、使っていない #include の検出(IncludeTidy)のテスト。</summary>
static class TidyTests
{
    static int pass = 0, fail = 0;

    static void Check(string name, string got, string want)
    {
        if (got == want) { pass++; return; }
        fail++;
        Console.WriteLine("FAIL " + name);
        Console.WriteLine("  got : " + (got ?? "(null)").Replace("\n", "\\n"));
        Console.WriteLine("  want: " + want.Replace("\n", "\\n"));
    }

    public static int Run()
    {
        // ---- VS の標準の候補との重なり ----
        Check("項目の文字からヘッダー(日本語)", IncludeEditor.PathInTitle("#include \"Prest/Asset/MeshAsset.h\" を追加"), "Prest/Asset/MeshAsset.h");
        Check("項目の文字からヘッダー(英語・<>・__)", IncludeEditor.PathInTitle("Add #include <my__lib/a__b.h>"), "my_lib/a_b.h");
        Check("#include の項目ではない", IncludeEditor.PathInTitle("'MeshAsset' の定義を作成") ?? "null", "null");
        Check("同じヘッダー(基準が違う)", IncludeEditor.SameHeader("Prest/Asset/MeshAsset.h", "\"MeshAsset.h\"").ToString(), "True");
        Check("同じヘッダー(.. と \\)", IncludeEditor.SameHeader("Prest\\Asset\\MeshAsset.h", "\"../Asset/MeshAsset.h\"").ToString(), "True");
        Check("同じヘッダー(標準)", IncludeEditor.SameHeader("vector", "<vector>").ToString(), "True");
        Check("別のフォルダーの同じ名前", IncludeEditor.SameHeader("a/Scene.h", "\"b/Scene.h\"").ToString(), "False");
        Check("名前の後ろだけ同じ", IncludeEditor.SameHeader("MyScene.h", "\"Scene.h\"").ToString(), "False");

        // ---- 整理 ----
        Check("グループ分けと並べ替え",
            IncludeTidy.Organize("#include \"b.h\"\n#include <vector>\n#include \"a.h\"\n#include <stdio.h>\n#include \"scene.h\"\n#include <string>\n\nint x;\n", "scene", "\n"),
            "#include \"scene.h\"\n\n#include <stdio.h>\n\n#include <string>\n#include <vector>\n\n#include \"a.h\"\n#include \"b.h\"\n\nint x;\n");

        Check("重複を消す",
            IncludeTidy.Organize("#include <vector>\n#include <vector>\n#include <string>\n", null, "\n"),
            "#include <string>\n#include <vector>\n");

        Check("すでに整っていれば null",
            IncludeTidy.Organize("#include <string>\n#include <vector>\n\n#include \"a.h\"\n", null, "\n") ?? "null", "null");

        Check("#if の中は触らない",
            IncludeTidy.Organize("#include <vector>\n#include <array>\n#if _WIN32\n#include <windows.h>\n#include <d3d11.h>\n#endif\n", null, "\n"),
            "#include <array>\n#include <vector>\n#if _WIN32\n#include <windows.h>\n#include <d3d11.h>\n#endif\n");

        Check("コメントは次の #include についていく",
            IncludeTidy.Organize("#include <vector>\n// 設定\n#include <array>\n", null, "\n"),
            "// 設定\n#include <array>\n#include <vector>\n");

        Check("CRLF",
            IncludeTidy.Organize("#include <vector>\r\n#include <array>\r\n", null, "\r\n"),
            "#include <array>\r\n#include <vector>\r\n");

        Check("末尾に改行がなくても壊れない",
            IncludeTidy.Organize("#include <vector>\n#include <array>", null, "\n"),
            "#include <array>\n#include <vector>");

        Check("#define をはさむまとまりは別々",
            IncludeTidy.Organize("#define NOMINMAX\n#include <windows.h>\n#include <algorithm>\n", null, "\n"),
            "#define NOMINMAX\n#include <algorithm>\n\n#include <windows.h>\n");

        // ---- 使っていない #include ----
        var tables = new Dictionary<string, ISet<string>>
        {
            { "vector", new HashSet<string> { "vector" } },
            { "string", new HashSet<string> { "string", "to_string" } },
            { "scene.h", new HashSet<string> { "Scene" } },
            { "mystery.h", new HashSet<string>() },
        };
        Func<IncludeTidy.Item, ISet<string>> prov = it => { ISet<string> s; return tables.TryGetValue(it.Path, out s) ? s : null; };

        string cpp = "#include \"a.h\"\n#include <vector>\n#include <string>\n#include \"scene.h\"\n#include \"mystery.h\"\n#include \"unknown.h\"\n\nstd::vector<int> v;\n// std::string は、コメントの中だけ\nconst char* s = \"Scene\";\n";
        var unused = IncludeTidy.Unused(cpp, "a", prov).Select(i => i.Path).OrderBy(p => p).ToList();
        Check("使っていないものだけ", string.Join(",", unused), "scene.h,string");

        Check("自分のヘッダーと keep は残す",
            string.Join(",", IncludeTidy.Unused("#include \"a.h\"\n#include <string> // keep\n", "a", prov).Select(i => i.Path)), "");

        Check("消した結果",
            IncludeTidy.Remove(cpp, IncludeTidy.Unused(cpp, "a", prov)),
            "#include \"a.h\"\n#include <vector>\n#include \"mystery.h\"\n#include \"unknown.h\"\n\nstd::vector<int> v;\n// std::string は、コメントの中だけ\nconst char* s = \"Scene\";\n");

        // ---- ヘッダーが定義している名前 ----
        var names = IncludeTidy.Provided("#pragma once\nclass Foo {};\nenum class Mode { kA, kB = 2 };\nusing Id = int;\ntypedef unsigned long Handle;\n#define MAX_N 8\nconstexpr int kMax = 4;\nvoid Helper(int);\n");
        Check("定義の名前", string.Join(",", names.OrderBy(n => n, StringComparer.Ordinal)), "Foo,Handle,Helper,Id,MAX_N,Mode,kA,kB,kMax");

        // ---- プロジェクトのヘッダーの書き方(3 通り) ----
        var roots = new List<string> { @"C:\p\src" };
        Func<string, string, IncludeStyle, string> spell = (h, dir, style) => IncludeSpelling.Spell(h, dir, roots, style);
        string mesh = @"C:\p\src\Asset\Mesh.h";
        Check("相対: 上のフォルダー", spell(mesh, @"C:\p\src\Render\Pass", IncludeStyle.QuoteRelative), "\"../../Asset/Mesh.h\"");
        Check("相対: 同じフォルダー", spell(mesh, @"C:\p\src\Asset", IncludeStyle.QuoteRelative), "\"Mesh.h\"");
        Check("相対: 下のフォルダー", spell(mesh, @"C:\p\src", IncludeStyle.QuoteRelative), "\"Asset/Mesh.h\"");
        Check("基準から \"\"", spell(mesh, @"C:\p\src\Render", IncludeStyle.QuoteFromRoot), "\"Asset/Mesh.h\"");
        Check("基準から <>", spell(mesh, @"C:\p\src\Asset", IncludeStyle.AngleFromRoot), "<Asset/Mesh.h>");
        Check("基準が分からなければ \"\" の相対", IncludeSpelling.Spell(mesh, @"C:\p\src\Render", new List<string>(), IncludeStyle.AngleFromRoot), "\"../Asset/Mesh.h\"");

        // <> で書いたプロジェクトのヘッダーは、"" と同じ扱い
        Func<string, bool> isProject = p => p.StartsWith("Asset/", StringComparison.Ordinal);
        var own = IncludeEditor.Plan("#include <vector>\n", "<Asset/Mesh.h>", "Mesh", "\n", isProject);
        Check("<> の自分のヘッダーは先頭", "#include <vector>\n".Insert(own.Position, own.Text), "#include <Asset/Mesh.h>\n#include <vector>\n");
        var other = IncludeEditor.Plan("#include <windows.h>\n\n#include \"z.h\"\n", "<Asset/Mesh.h>", "a", "\n", isProject);
        Check("<> のプロジェクトのヘッダーは \"\" のグループ", "#include <windows.h>\n\n#include \"z.h\"\n".Insert(other.Position, other.Text),
            "#include <windows.h>\n\n#include <Asset/Mesh.h>\n#include \"z.h\"\n");
        Check("整理: <> の自分のヘッダーは先頭",
            IncludeTidy.Organize("#include <vector>\n#include <Asset/Mesh.h>\n", "Mesh", "\n", isProject), "#include <Asset/Mesh.h>\n\n#include <vector>\n");
        Check("<> の自分のヘッダーは、使っていなくても残す",
            string.Join(",", IncludeTidy.Unused("#include <Asset/Mesh.h>\n", "Mesh", it => new HashSet<string> { "Mesh" }, isProject).Select(i => i.Path)), "");

        // ファイルを移したときの書き直し
        var moves = new List<RenameSync.Move> { new RenameSync.Move { Old = mesh, New = @"C:\p\src\Geo\Mesh.h" } };
        foreach (var pair in new[] { new { Style = IncludeStyle.QuoteRelative, Want = "\"../Geo/Mesh.h\"" }, new { Style = IncludeStyle.QuoteFromRoot, Want = "\"Geo/Mesh.h\"" }, new { Style = IncludeStyle.AngleFromRoot, Want = "<Geo/Mesh.h>" } })
        {
            string before = "#include \"Asset/Mesh.h\"\n";
            var edits = RenameSync.RewriteIncludes(before, @"C:\p\src\Render", moves, roots, null, (dir, h, baseDir) => spell(h, dir, pair.Style));
            Check("移動: " + pair.Style, RenameSync.Apply(before, edits), "#include " + pair.Want + "\n");
        }

        // 新しい cpp とクラスの移動
        Check("新しい cpp", NewFileGen.Source("Mesh.h", new NewFileGen.Options { Eol = "\n", HeaderToken = "<Asset/Mesh.h>" }), "#include <Asset/Mesh.h>\n\n");
        Check("クラスを移した cpp", FileGen.NewSource("", "Mesh", new List<Tuple<int, int>>(), "\n", "<Asset/Mesh.h>"), "#include <Asset/Mesh.h>\n\n\n");

        Console.WriteLine("tidy: pass=" + pass + " fail=" + fail);
        return fail == 0 ? 0 : 1;
    }
}
