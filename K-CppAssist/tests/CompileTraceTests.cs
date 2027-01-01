using System;
using System.Collections.Generic;
using System.Linq;
using KCppAssist;

/// <summary>ビルドの出力から、コンパイル中の呼び出し履歴を組み立てる処理(CompileTrace)のテスト。出力は、実際の cl(VS 2026)の形。</summary>
internal static class CompileTraceTests
{
    private static int pass, fail;

    private static void Check(string name, string got, string want)
    {
        if (got == want) pass++;
        else { fail++; Console.WriteLine("NG trace " + name + "\n  got : " + got + "\n  want: " + want); }
    }

    private static string Show(CompileTrace.Error e)
    {
        return e.Code + " " + string.Join(" < ", e.Frames.Select(f => (f.Name.Length == 0 ? "?" : f.Name) + "@" + f.File.Substring(f.File.LastIndexOf('\\') + 1) + ":" + f.Line));
    }

    private static string One(string text) { return string.Join(" || ", CompileTrace.Parse(text).Select(Show)); }

    private const string Inc = @"C:\Program Files\Microsoft Visual Studio\18\Community\VC\Tools\MSVC\14.50\include\";

    private const string Eval = @"C:\g\b.cpp(4,23): error C2131: 式は定数に評価されませんでした [C:\g\one.vcxproj]
      C:\g\b.cpp(3,44):
      スローのサブ式を評価することによって障害が発生しました
      C:\g\b.cpp(4,23):
      評価の呼び出し履歴 (最初に最も古い呼び出し) は
          C:\g\b.cpp(4,19):
          関数 'int Fact(int)' の評価中
          C:\g\b.cpp(3,82):
          関数 'int Fact(int)' の評価中
  
";

    private const string Sort = Inc + @"algorithm(8953,17): error C3889: 一致する呼び出し演算子がありません [C:\g\one.vcxproj]
  (ソース ファイル 'a.cpp' をコンパイルしています)
      " + Inc + @"algorithm(8953,17):
      テンプレートインスタンス化コンテキスト (最初に最も古いもの) は
          C:\g\a.cpp(8,7):
          関数 テンプレート のインスタンス化または特殊化 'void std::sort<std::_Vector_iterator<std::_Vector_val<std::_Simple_types<_Ty>>>>(const _RanIt,const _RanIt)' がコンパイルされている際の参照を確認してください
          with
          [
              _Ty=SharedTexture,
              _RanIt=std::_Vector_iterator<std::_Vector_val<std::_Simple_types<SharedTexture>>>
          ]
          " + Inc + @"algorithm(9115,5):
          関数 テンプレート のインスタンス化または特殊化 'void std::_Sort_unchecked<_Ty*>(_RanIt,_RanIt)' がコンパイルされている際の参照を確認してください
          with
          [
              _Ty=SharedTexture
          ]
";

    private static int Main()
    {
        Check("constexpr", One(Eval), "C2131 Fact@b.cpp:3 < Fact@b.cpp:3 < ?@b.cpp:4");
        Check("原因の文", CompileTrace.Parse(Eval)[0].Detail, "スローのサブ式を評価することによって障害が発生しました");
        Check("プロジェクトを外す", CompileTrace.Parse(Eval)[0].Message, "式は定数に評価されませんでした");
        Check("テンプレート", One(Sort), "C3889 _Sort_unchecked<SharedTexture*>@algorithm:8953 < sort<vector<SharedTexture>::iterator>@algorithm:9115 < ?@a.cpp:8");
        Check("外部のファイル", string.Join(",", CompileTrace.Parse(Sort)[0].Frames.Select(f => f.External)), "True,True,False");
        Check("改行が CRLF", One(Sort.Replace("\r\n", "\n").Replace("\n", "\r\n")), One(Sort));

        // 並列ビルドは、番号の付いた行が混ざる
        string[] a = Eval.Replace("\r", "").Split('\n'), b = Eval.Replace("b.cpp", "c.cpp").Replace("\r", "").Split('\n');
        string mixed = string.Join("\n", a.Zip(b, (x, y) => "1>" + x + "\n12>" + y));
        Check("並列ビルド", One(mixed), "C2131 Fact@b.cpp:3 < Fact@b.cpp:3 < ?@b.cpp:4 || C2131 Fact@c.cpp:3 < Fact@c.cpp:3 < ?@c.cpp:4");
        Check("同じエラーは 1 つ", One(Eval + Eval), One(Eval));

        Check("note の形", One(@"b.cpp(5): error C2131: 式は定数に評価されませんでした
b.cpp(5): note: 'v' の使用量を参照してください
b.cpp(5): note: テンプレートインスタンス化コンテキスト (最初に最も古いもの) は
b.cpp(7): note: コンパイル対象の クラス テンプレート インスタンス化 'Down<3>' のリファレンスを確認してください
b.cpp(5): note: コンパイル対象の クラス テンプレート インスタンス化 'Down<2>' のリファレンスを確認してください
a.cpp
"), "C2131 Down<2>@b.cpp:5 < Down<3>@b.cpp:5 < ?@b.cpp:7");
        Check("英語", One(@"a.cpp(5,1): error C2039: 'x': is not a member of 'int'
a.cpp(5,1): note: the template instantiation context (the oldest one first) is
a.cpp(9,3): note: see reference to function template instantiation 'void Run<int>(T)' being compiled
        with
        [
            T=int
        ]
"), "C2039 Run<int>@a.cpp:5 < ?@a.cpp:9");

        string concept = @"C:\g\a.cpp(7,2): error C2672: 'DrawAll': 一致するオーバーロードされた関数が見つかりませんでした。 [C:\g\one.vcxproj]
      C:\g\tex.h(11,28):
      'void DrawAll(std::vector<T,std::allocator<_Ty>> &)' の可能性があります
          C:\g\a.cpp(7,2):
          関連する制約が満たされていません
              C:\g\tex.h(11,11):
              概念 'Drawable<SharedTexture>' が false と評価されました
                  C:\g\tex.h(10,57):
                  'Draw': 'SharedTexture' のメンバーではありません
                  C:\g\tex.h(5,8):
                  'SharedTexture' の宣言を確認してください
";
        Check("concept の並び", One(concept), "C2672 'Draw': 'SharedTexture' のメンバーではありません@tex.h:10 < 概念 'Drawable<SharedTexture>' が false と評価されました@tex.h:11 < DrawAll@tex.h:11 < ?@a.cpp:7");

        Check("候補の案内は原因にしない", CompileTrace.Parse(Inc + "algorithm(1,1): error C3889: x\n      " + Inc + "a(1,1):\n      'void F()' の可能性があります\n")[0].Detail, "");
        Check("警告は履歴があるものだけ", One("a.cpp(1,1): warning C4100: 'x': 参照されていません\n"), "");
        Check("リンカーは対象外", One("a.obj : error LNK2019: 未解決の外部シンボル\n"), "");
        Check("相対パス", CompileTrace.Parse(@"src\a.cpp(3,1): error C2065: 'x' [C:\g\one.vcxproj]")[0].File, @"C:\g\src\a.cpp");

        Check("名前 演算子", CompileTrace.ShortName("bool std::less<void>::operator ()<const T&,T&>(_Ty1 &&,_Ty2 &&) noexcept(<expr>) const"), "less<void>::operator ()<const T&, T&>");
        Check("名前 戻り値にテンプレート", CompileTrace.ShortName("std::map<int,int> Game::Load<Foo>(const char *)"), "Game::Load<Foo>");
        Check("名前 コンストラクター", CompileTrace.ShortName("Pool<int>::Pool(void)"), "Pool<int>::Pool");
        Check("型 string", CompileTrace.ShortType("std::vector<std::basic_string<char,std::char_traits<char>,std::allocator<char>>,std::allocator<std::basic_string<char,std::char_traits<char>,std::allocator<char>>>>"), "vector<string>");
        Check("型 map", CompileTrace.ShortType("std::map<int,Foo,std::less<int>,std::allocator<std::pair<const int,Foo>>>"), "map<int, Foo>");
        Check("型 自前の比較", CompileTrace.ShortType("std::set<int,MyLess,std::allocator<int>>"), "set<int, MyLess>");
        Check("型 unique_ptr", CompileTrace.ShortType("std::unique_ptr<Game::Tex,std::default_delete<Game::Tex>>"), "unique_ptr<Game::Tex>");

        // ソースから: 自分の関数の名前と、cl が省いた続き
        string head = Inc + "algorithm";
        var files = new Dictionary<string, string>
        {
            [@"C:\g\a.cpp"] = "\n\n\n\n\nvoid Game::Use() {\n  int n;\n  sort(b, e);\n}\n",
            [head] = "void sort(int a) {\n  _Low(a);\n}\nvoid _Low(int a) {\n  a < a;\n  a > a;\n}\n",
        };
        string text = (Sort + Sort.Split('\n')[0].Replace("8953,17", "6,3") + "\n").Replace("8953", "5").Replace("9115", "2").Replace("_Sort_unchecked", "_Low");
        var list = CompileTrace.Parse(text);
        CompileTrace.Resolve(list, p => { string t; return files.TryGetValue(p, out t) ? t : null; });
        Check("続きをもらう", string.Join(" || ", list.Select(Show)),
            "C3889 _Low<SharedTexture*>@algorithm:5 < sort<vector<SharedTexture>::iterator>@algorithm:2 < Game::Use@a.cpp:8 || " +
            "C3889 _Low<SharedTexture*>@algorithm:6 < sort<vector<SharedTexture>::iterator>@algorithm:2 < Game::Use@a.cpp:8");
        Check("関数の外", CompileTrace.Enclosing("int a;\nvoid F() {\n}\nint b;\n", 4), "");

        // エラーの文が複数行のとき、MSBuild は 2 行目からにも場所と番号を付ける
        const string At = @"C:\g\rg.h(6,10): error C2440: ", Pj = @" [C:\g\one.vcxproj]" + "\n", From = "  (ソース ファイル 'a.cpp' をコンパイルしています)\n";
        string cast = At + "'static_cast': '_Ty' から 'P::Mesh' に変換できません。" + Pj + At + "        with" + Pj + At + "        [" + Pj + At + "            _Ty=P::IPass" + Pj + At + "        ]" + Pj + From
            + "      C:\\g\\rg.h(6,10):\n      テンプレートインスタンス化コンテキスト (最初に最も古いもの) は\n          C:\\g\\a.cpp(8,4):\n          関数 テンプレート のインスタンス化または特殊化 'PassT &P::RenderGraph::AddPass<P::Mesh,int>(int &&)' がコンパイルされている際の参照を確認してください\n          with\n          [\n              PassT=P::Mesh\n          ]\n";
        Check("続きの行は 1 つのエラー", One(cast), "C2440 P::RenderGraph::AddPass<P::Mesh, int>@rg.h:6 < ?@a.cpp:8");
        Check("文の _Ty を置き換える", CompileTrace.Parse(cast)[0].Message, "'static_cast': 'P::IPass' から 'P::Mesh' に変換できません。");
        Check("番号付きでも同じ", One("1>" + cast.TrimEnd('\n').Replace(" [C:\\g\\one.vcxproj]", "").Replace("\n", "\n1>")), One(cast));
        Check("with が 2 組", CompileTrace.Parse(At + "'初期化中': 'vector<_Ty>' から 'vector<_Ty>' に変換できません。" + Pj + At + "        with" + Pj + At + "        [" + Pj + At + "            _Ty=float" + Pj + At + "        ]" + Pj
            + At + "        and" + Pj + At + "        [" + Pj + At + "            _Ty=int" + Pj + At + "        ]" + Pj)[0].Message, "'初期化中': 'vector<float>' から 'vector<int>' に変換できません。");
        Check("改行のある static_assert", string.Join("|", CompileTrace.Parse(At + "static assertion failed: 'line1" + Pj + At + "line2'" + Pj).Select(e => e.Message)), "static assertion failed: 'line1 line2'");
        Check("同じ場所の別のエラー", CompileTrace.Parse(At + "'a' は変換できません" + Pj + At + "'b' は変換できません" + Pj).Count.ToString(), "2");
        Check("原因の文は案内を飛ばす", CompileTrace.Parse(At + "抽象クラスをインスタンス化できません。" + Pj + From + "      C:\\g\\a.cpp(4,22):\n      'P::Mesh' の宣言を確認してください\n      C:\\g\\rg.h(6,1):\n      次のメンバーが原因です:\n      C:\\g\\rg.h(6,1):\n      'void P::IPass::Run(void)': は抽象型です\n")[0].Detail,
            "次のメンバーが原因です: 'void P::IPass::Run(void)': は抽象型です");

        // 自分のヘッダーのテンプレートでも、cl が省いた続きをもらう
        files[@"C:\g\rg.h"] = "struct RenderGraph {\n template <class PassT>\n PassT& AddPass() {\n  int a;\n  a();\n  return 1;\n }\n};\n";
        files[@"C:\g\a.cpp"] = "\n\n\n\n\n\nvoid Use(RenderGraph& g) {\n g.AddPass<Mesh>();\n}\n";
        string bare = @"C:\g\rg.h(5,3): error C2064: 呼び出せません" + Pj;
        Func<string, string> resolved = x => { var l = CompileTrace.Parse(x); CompileTrace.Resolve(l, p => { string t; return files.TryGetValue(p, out t) ? t : null; }); return Show(l[l.Count - 1]); };
        Check("自分のテンプレートの続き", resolved(cast + bare + From), "C2064 P::RenderGraph::AddPass<P::Mesh, int>@rg.h:5 < Use@a.cpp:8");
        Check("別の cpp からはもらわない", resolved(cast + bare + From.Replace("a.cpp", "b.cpp")), "C2064 RenderGraph::AddPass@rg.h:5");

        string lib = cast.Replace(@"C:\g\rg.h(6,10)", Inc + "memory(36,1)");
        Check("名前を読めない標準ライブラリの同じ行", resolved(lib + Inc + "memory(36,9): error C2259: 抽象クラス" + Pj + From), "C2259 P::RenderGraph::AddPass<P::Mesh, int>@memory:36 < Use@a.cpp:8");

        Console.WriteLine("trace pass=" + pass + " fail=" + fail);
        return fail == 0 ? 0 : 1;
    }
}
