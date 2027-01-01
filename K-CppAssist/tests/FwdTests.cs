using System;
using System.Collections.Generic;
using System.Linq;
using KCppAssist;

/// <summary>#include を前方宣言に置き換える部分(ForwardDecl)のテスト。</summary>
static class FwdTests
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

    const string Scene = "#pragma once\nnamespace game {\nclass Scene {};\nstruct Camera {};\n}\n";

    static string Make(string header, string incPath, string provider)
    {
        var inc = IncludeTidy.Parse(header).First(i => i.Path == incPath);
        string why;
        var r = ForwardDecl.Make(header, inc, ForwardDecl.Types(provider), IncludeTidy.Provided(provider), "\n", out why);
        return r == null ? "!" + why : r.NewText + "|" + r.CppToken + "|" + string.Join(",", r.Names);
    }

    static string AddOne(string header, bool comment = false)
    {
        string why;
        return ForwardDecl.Add(header, ForwardDecl.Types(Scene).First(t => t.Name == "Scene"), CppText.Eol(header), comment, out why) ?? "refused";
    }

    public static int Run()
    {
        // ---- まとめて足すときの、足りない型 ----
        Func<string, string> uses = h => string.Join(",", MissingTypes.Uses(h).Select(u => u.Written));
        string fw;
        Check("friend class は、前方宣言の代わりにならない",
            ForwardDecl.Add("#pragma once\nnamespace game {\nclass A {\n  friend class Scene;\n  Scene* s_;\n};\n}\n", ForwardDecl.Types(Scene).First(t => t.Name == "Scene"), "\n", false, out fw),
            "#pragma once\n\nnamespace game {\nclass Scene;\n}\n\nnamespace game {\nclass A {\n  friend class Scene;\n  Scene* s_;\n};\n}\n");
        Check("型として使っている名前だけを集める",
            uses("#pragma once\nnamespace P {\nclass Scene;\nenum class E : u8 { Mesh, Tex };\nclass A : public Base {\n public:\n  explicit A(Gpu& gpu);\n  ~A();\n  Mat GetMat() const;\n  Cam* Camera();\n  Scene* scene_;\n  friend class Render;\n  // Comment x;\n  std::unique_ptr<Q::Pool> Pool_;\n  E e_ = E::Mesh;\n};\n}\n").Replace("u8,", ""),
            "Base,Gpu,Mat,Cam,std,std::unique_ptr,Q,Q::Pool");
        Check("API マクロの後ろ・テンプレートの引数・メンバーの参照",
            uses("template <typename T, class U>\nstruct H { T t; U u; };\nMY_API Foo* Make();\ninline void F(Bar b) { b.Baz(); p->Qux(); return Zed::Go(); }\n").Replace("void,", "").Replace(",p", ""),
            "MY_API,Foo,Bar,b,Zed,Zed::Go");
        Check("std の関数は数えない", uses("std::string s = std::move(t);").Contains("std::move") ? "counted" : "no", "no");
        Check("型の namespace", string.Join("::", MissingTypes.NamespaceOf("namespace a::b {\nclass X;\nenum class K : int { Q };\nclass API X final : public Y {};\nusing Z = int;\n}\n", "X")), "a::b");
        Check("型の namespace(enum)", string.Join("::", MissingTypes.NamespaceOf("namespace a {\nenum class K : int { Q };\n}\n", "K")), "a");
        Func<string, string, string, string> vis = (t, w, ns) => MissingTypes.Visible(t, new MissingTypes.Use { Name = w.Split(':').Last(), Written = w }, ns.Split('.').Where(x => x.Length > 0).ToList()) ? "yes" : "no";
        Check("同じ namespace", vis("namespace P { class A { X* x; }; }", "X", "P"), "yes");
        Check("内側から外側", vis("namespace P::Q { class A { X* x; }; }", "X", "P"), "yes");
        Check("別の namespace は見えない", vis("namespace P { class A { X* x; }; }", "X", "boost"), "no");
        Check("修飾つき", vis("class A { boost::X* x; };", "boost::X", "boost"), "yes");
        Check("入れ子の名前は、型の namespace ではない", vis("namespace P { }", "AssetType::Mesh", "P"), "no");
        Check("using namespace", vis("using namespace P;\nX* x;", "X", "P"), "yes");
        Check("#include をたどる", string.Join(",", MissingTypes.Reach(new[] { "a" }, f => IncludeTidy.Parse(f == "a" ? "#include \"b\"\n#include <zz>\n" : f == "b" ? "#include \"a\"\n#include \"c\"\n" : ""), (it, f) => it.Path == "zz" ? null : it.Path)), "a,b,c");
        Check("#include だけを集める", string.Join(",", MissingTypes.IncludesIn("#pragma once\n#include <a>\n  # include \"b/c.h\"\n// #include <no>\nx #include <no>\n").Select(i => i.Token)), "<a>,\"b/c.h\"");
        Check("強制インクルード", string.Join(",", MissingTypes.ForcedHeaders("<ForcedIncludeFiles>\"pch.h\";%(ForcedIncludeFiles)</ForcedIncludeFiles><PrecompiledHeader>Use</PrecompiledHeader><PrecompiledHeaderFile>pch.h</PrecompiledHeaderFile>")), "pch.h");
        Check("強制インクルードなし", string.Join(",", MissingTypes.ForcedHeaders("<PrecompiledHeader>NotUsing</PrecompiledHeader><ForcedIncludeFiles>%(ForcedIncludeFiles)</ForcedIncludeFiles>")), "");

        Check("ポインターだけなら前方宣言にする",
            Make("#pragma once\n#include <vector>\n#include \"scene.h\"\n\nclass Game {\n public:\n  void Set(game::Scene* s);\n  game::Camera& cam();\n};\n", "scene.h", Scene),
            "#pragma once\n#include <vector>\n\nnamespace game {\nclass Scene;\nstruct Camera;\n}\n\nclass Game {\n public:\n  void Set(game::Scene* s);\n  game::Camera& cam();\n};\n|\"scene.h\"|Scene,Camera");

        Check("値のメンバーは、前方宣言にできない",
            Make("#include \"scene.h\"\nclass G {\n  game::Scene s_;\n};\n", "scene.h", Scene).StartsWith("!") ? "refused" : "made", "refused");

        Check("継承は、前方宣言にできない",
            Make("#include \"scene.h\"\nclass G : public game::Scene {};\n", "scene.h", Scene).StartsWith("!") ? "refused" : "made", "refused");

        Check("関数の本体の中で使うなら、前方宣言にできない",
            Make("#include \"scene.h\"\nclass G {\n  void F(game::Scene* s) { game::Scene* t = s; }\n};\n", "scene.h", Scene).StartsWith("!") ? "refused" : "made", "refused");

        Check("shared_ptr の中は、前方宣言にできる",
            Make("#include <memory>\n#include \"scene.h\"\nclass G {\n  std::shared_ptr<game::Scene> s_;\n};\n", "scene.h", Scene),
            "#include <memory>\n\nnamespace game {\nclass Scene;\n}\n\nclass G {\n  std::shared_ptr<game::Scene> s_;\n};\n|\"scene.h\"|Scene");

        // unique_ptr も前方宣言にできる(コンストラクター・デストラクターは、呼び出し側が MoveSpecialsOut で cpp に移す)
        Check("unique_ptr の中は、前方宣言にできる",
            Make("#include <memory>\n#include \"scene.h\"\nclass G {\n  std::unique_ptr<game::Scene> s_;\n};\n", "scene.h", Scene).StartsWith("!") ? "refused" : "made", "made");

        // ---- unique_ptr のクラスの、コンストラクター・デストラクター・ムーブを宣言だけにする ----
        string ecm = "namespace Prest {\n\tclass TCPServer;\n\tclass E\n\t{\n\tpublic:\n\t\tE() = default;\n\t\t~E() = default;\n\t\tE(const E&) = delete;\n\t\tE& operator=(const E&) = delete;\n\t\tE(E&&) noexcept = default;\n\t\tE& operator=(E&&) noexcept = default;\n\n\t\tstd::unique_ptr<TCPServer> server_;\n\t};\n}\n";
        List<string> mv;
        Check("unique_ptr: specials become declarations", ForwardDecl.MoveSpecialsOut(ecm, new[] { "TCPServer" }, "\n", out mv),
            "namespace Prest {\n\tclass TCPServer;\n\tclass E\n\t{\n\tpublic:\n\t\tE();\n\t\t~E();\n\t\tE(const E&) = delete;\n\t\tE& operator=(const E&) = delete;\n\t\tE(E&&) noexcept;\n\t\tE& operator=(E&&) noexcept;\n\n\t\tstd::unique_ptr<TCPServer> server_;\n\t};\n}\n");
        Check("unique_ptr: moved list", string.Join(",", mv), "E::E,E::~E,E::E(&&),E::operator=(&&)");
        string nodtor = "class G {\n public:\n  void F();\n private:\n  std::unique_ptr<Scene> s_;\n};\n";
        Check("unique_ptr: adds ~G(); when missing", ForwardDecl.MoveSpecialsOut(nodtor, new[] { "game::Scene" }, "\n", out mv),
            "class G {\n public:\n  ~G();\n\n  void F();\n private:\n  std::unique_ptr<Scene> s_;\n};\n");
        Check("unique_ptr: other class untouched", ForwardDecl.MoveSpecialsOut("class G {\n public:\n  ~G() = default;\n  std::unique_ptr<Other> o_;\n};\n", new[] { "Scene" }, "\n", out mv), "class G {\n public:\n  ~G() = default;\n  std::unique_ptr<Other> o_;\n};\n");
        Check("unique_ptr: = default body", ForwardDecl.AsDefaulted("E::~E()\n{\n}", "\n"), "E::~E() = default;");

        Check("型以外(定数・関数)も使っていれば、残す",
            Make("#include \"util.h\"\nclass G {\n  Widget* w_;\n  int n_ = kMax;\n};\n", "util.h", "class Widget {};\nconstexpr int kMax = 3;\n").StartsWith("!") ? "refused" : "made", "refused");

        Check("使っていない型は、理由を返す",
            Make("#include \"scene.h\"\nclass G {};\n", "scene.h", Scene),
            "!このヘッダーの型を、使っていません");

        Check("グローバルの型は namespace なし",
            Make("#pragma once\n#include \"w.h\"\nclass G {\n  Widget* w_;\n};\n", "w.h", "class Widget {};\n"),
            "#pragma once\n\nclass Widget;\n\nclass G {\n  Widget* w_;\n};\n|\"w.h\"|Widget");

        Check("template のクラスは対象にしない",
            ForwardDecl.Types("template <typename T>\nclass Box {};\nclass Plain {};\n").Count + "", "1");

        Check("cpp のデストラクターは、まわりの字下げに合わせる",
            ForwardDecl.AddOutOfClassDef("namespace P {\n\tclass E {\n\t\t~E();\n\t};\n}\n", "namespace P {\n\tvoid E::F()\n\t{\n\t}\n}\n", "E", "dtor", false, "\n"),
            "namespace P {\n\tvoid E::F()\n\t{\n\t}\n\n\tE::~E() = default;\n}\n");

        // ---- 既存の前方宣言にまとめる ----
        string gm = "class G {\n  game::Scene* s_;\n};\n";
        Check("既存の並びの最後に足す", Make("#pragma once\n#include \"scene.h\"\n\nnamespace game {\n\tclass A;\n\tstruct B;  // b\n}\n\n" + gm, "scene.h", Scene),
            "#pragma once\n\nnamespace game {\n\tclass A;\n\tstruct B;  // b\n\tclass Scene;\n}\n\n" + gm + "|\"scene.h\"|Scene");
        Check("本体の namespace の先頭にある並びに足す", AddOne("#pragma once\n\nnamespace game {\n\tstruct A;\n\n\tclass G {\n\t\tScene* s_;\n\t};\n}\n"),
            "#pragma once\n\nnamespace game {\n\tstruct A;\n\tclass Scene;\n\n\tclass G {\n\t\tScene* s_;\n\t};\n}\n");
        Check("1 行の namespace", AddOne("namespace game { class A; }\n" + gm), "namespace game { class A; class Scene; }\n" + gm);
        Check("入れ子でない別の namespace には足さない", AddOne("#pragma once\nnamespace other { class A; }\n" + gm), "#pragma once\n\nnamespace game {\nclass Scene;\n}\n\nnamespace other { class A; }\n" + gm);
        Check("使う場所より後ろの並びには足さない", AddOne("#pragma once\n" + gm + "namespace game { class A; }\n"), "#pragma once\n\nnamespace game {\nclass Scene;\n}\n\n" + gm + "namespace game { class A; }\n");
        Check("#if の中の並びには足さない", AddOne("#pragma once\n#ifdef X\nnamespace game { class A; }\n#endif\n" + gm), "#pragma once\n\nnamespace game {\nclass Scene;\n}\n\n#ifdef X\nnamespace game { class A; }\n#endif\n" + gm);
        Check("並びの途中の #if の中には入らない", AddOne("namespace game {\nclass A;\n#ifdef X\nclass B;\n#endif\n}\n" + gm), "namespace game {\nclass A;\nclass Scene;\n#ifdef X\nclass B;\n#endif\n}\n" + gm);
        Check("インクルード ガードは #if と数えない", AddOne("#ifndef G_H\n#define G_H\nnamespace game { class A; }\n" + gm + "#endif\n"), "#ifndef G_H\n#define G_H\nnamespace game { class A; class Scene; }\n" + gm + "#endif\n");
        Check("template の宣言・入れ子のクラスの宣言は並びではない", AddOne("#pragma once\nnamespace game {\ntemplate <class T>\nstruct L;\nclass P { struct Impl; };\n}\n" + gm), "#pragma once\n\nnamespace game {\nclass Scene;\n}\n\nnamespace game {\ntemplate <class T>\nstruct L;\nclass P { struct Impl; };\n}\n" + gm);
        Check("字下げは、ファイルの namespace に合わせる", AddOne("#pragma once\n#include <memory>\n\nnamespace game {\n\tclass G {\n\t\tScene* s_;\n\t};\n}\n"),
            "#pragma once\n#include <memory>\n\nnamespace game {\n\tclass Scene;\n}\n\nnamespace game {\n\tclass G {\n\t\tScene* s_;\n\t};\n}\n");
        Check("CRLF", AddOne("namespace game {\r\n\tclass A;\r\n}\r\nclass G { game::Scene* s_; };\r\n"), "namespace game {\r\n\tclass A;\r\n\tclass Scene;\r\n}\r\nclass G { game::Scene* s_; };\r\n");
        Check("もう前方宣言があれば変えない", AddOne("namespace game { class Scene; }\n" + gm), "namespace game { class Scene; }\n" + gm);
        Check("値のメンバーには足せない", AddOne("class G {\n  game::Scene s_;\n};\n"), "refused");
        Check("設定がオンなら、閉じる行にコメントを付ける", AddOne("#pragma once\n" + gm, true), "#pragma once\n\nnamespace game {\nclass Scene;\n}  // namespace game\n\n" + gm);
        Check("グローバルの並び", ForwardDecl.Add("struct ma;\nclass G { W* w_; };\n", ForwardDecl.Types("class W {};\n")[0], "\n", false, out _), "struct ma;\nclass W;\nclass G { W* w_; };\n");

        Console.WriteLine("fwd: pass=" + pass + " fail=" + fail);
        return fail == 0 ? 0 : 1;
    }
}
