using System;
using System.Collections.Generic;
using System.Linq;
using KCppAssist;

static class ReturnTests
{
    static int pass = 0, fail = 0;

    static void Check(string name, string got, string want)
    {
        if (got == want) { pass++; return; }
        fail++;
        Console.WriteLine("FAIL " + name + "\n  got : " + got.Replace("\n", "\\n") + "\n  want: " + want.Replace("\n", "\\n"));
    }

    /// <summary>src の最初の(相手になれる)関数の戻り値と const を、dst の n 番目の関数に写した文字。変えないなら "!"。</summary>
    static string Copy(string src, string dst, int si = 0, int di = 0)
    {
        var a = FunctionScan.Scan(src)[si];
        var b = FunctionScan.Scan(dst)[di];
        var edits = new[] { ReturnSync.PlanType(src, a, dst, b), ReturnSync.PlanConst(dst, b, a.IsConst) }.Where(x => x != null).ToList();
        if (edits.Count == 0) return "!";
        foreach (var e in edits.OrderByDescending(x => x.Item1)) dst = dst.Substring(0, e.Item1) + e.Item3 + dst.Substring(e.Item1 + e.Item2);
        return dst;
    }

    static string Type(string text)
    {
        var s = FunctionScan.Scan(text);
        if (s.Count == 0) return "!なし";
        var i = ReturnSync.Read(text, s[0]);
        return i == null ? "!" : i.Type + "|" + text.Substring(i.Start, i.Length);
    }

    /// <summary>色を付ける単位を「文字:種類」で並べる(括弧は深さも)。</summary>
    static string Colors(string line, string name, int depth)
    {
        return string.Join(" ", PeekColor.Split(line, name, depth).Select(p => line.Substring(p.Start, p.Length) + ":" + p.Kind + (p.Kind == PeekColor.Kind.Brace ? p.Depth.ToString() : "")));
    }

    static string H(string decl) { return "class A {\n public:\n  " + decl + "\n};\n"; }

    public static int Run()
    {
        // ---- cpp → ヘッダー ----
        Check("型だけ変わる", Copy("int A::F(int x) {}\n", H("bool F(int x = 0);")), H("int F(int x = 0);"));
        Check("virtual・属性・override は残る", Copy("int A::F() {}\n", H("[[nodiscard]] virtual bool F() override;")), H("[[nodiscard]] virtual int F() override;"));
        Check("static は残る", Copy("std::string A::F() {}\n", H("static int F();")), H("static std::string F();"));
        Check("export マクロは残る", Copy("int A::F() {}\n", H("ENGINE_API bool F();")), H("ENGINE_API int F();"));
        Check("知らないマクロも残る", Copy("int A::F() {}\n", H("MY_NODISCARD bool F();")), H("MY_NODISCARD int F();"));
        Check("呼び出し規約は残る", Copy("int __stdcall A::F() {}\n", H("bool __stdcall F();")), H("int __stdcall F();"));
        Check("ポインター", Copy("Foo* A::F() {}\n", H("int F();")), H("Foo* F();"));
        Check("ポインターが名前に付く書き方", Copy("Foo *A::F() {}\n", H("int F();")), H("Foo* F();"));
        Check("くっついた型から語の型へ", Copy("int A::F() {}\n", H("Foo*F();")), H("int F();"));
        Check("const 参照", Copy("const std::vector<int>& A::F() const {}\n", H("std::vector<int> F() const;")), H("const std::vector<int>& F() const;"));
        Check("テンプレートの中のカンマ", Copy("std::map<int, std::pair<A, B>> A::F() {}\n", H("void F();")), H("std::map<int, std::pair<A, B>> F();"));
        Check("クラスの修飾は外す", Copy("A::State A::F() {}\n", H("int F();")), H("State F();"));
        Check("クラスの修飾の違いは、変更ではない", Copy("A::State A::F() {}\n", H("State F();")), "!");
        Check("namespace つきの修飾も外す", Copy("n::A::State n::A::F() {}\n", "namespace n {\nclass A {\n  int F();\n};\n}\n"), "namespace n {\nclass A {\n  State F();\n};\n}\n");
        Check("ほかのクラスの修飾は残す", Copy("B::State A::F() {}\n", H("int F();")), H("B::State F();"));
        Check("const の位置の違いは、変更ではない", Copy("Foo const& A::F() {}\n", H("const Foo& F();")), "!");
        Check("空白の違いは、変更ではない", Copy("std::vector< int > A::F() {}\n", H("std::vector<int> F();")), "!");
        Check("純粋仮想", Copy("int A::F() {}\n", H("virtual bool F() = 0;")), H("virtual int F() = 0;"));
        Check("コメントは残る", Copy("int A::F() {}\n", H("/** doc bool */ bool F();  // bool")), H("/** doc bool */ int F();  // bool"));
        Check("前の行の宣言に触らない", Copy("int A::F() {}\n", "class A {\n  bool b_;\n  bool F();\n};\n"), "class A {\n  bool b_;\n  int F();\n};\n");
        Check("自由関数", Copy("float F(int x) {}\n", "int F(int x);\n"), "float F(int x);\n");

        // ---- ヘッダー → cpp ----
        string nested = "class A {\n public:\n  enum class State { kOn };\n  State F();\n};\n";
        Check("入れ子の型には、クラス名を付ける", Copy(nested, "int A::F() {\n  return 0;\n}\n"), "A::State A::F() {\n  return 0;\n}\n");
        Check("namespace の中の定義", Copy("namespace n {\n" + nested + "}\n", "namespace n {\nint A::F() {}\n}\n"), "namespace n {\nA::State A::F() {}\n}\n");
        Check("virtual・static は写さない", Copy(H("virtual int F();"), "bool A::F() {}\n"), "int A::F() {}\n");
        Check("入れ子の型の引数つき", Copy(nested.Replace("State F()", "std::vector<State> F()"), "int A::F() {}\n"), "std::vector<A::State> A::F() {}\n");

        // ---- 後置の戻り値 ----
        Check("後置から後置", Copy("auto A::F() -> int {}\n", H("auto F() -> bool;")), H("auto F() -> int;"));
        Check("後置から前置", Copy("auto A::F() -> int {}\n", H("bool F();")), H("int F();"));
        Check("前置から後置(override つき)", Copy("int A::F() {}\n", H("auto F() -> bool override;")), H("auto F() -> int override;"));
        Check("後置の先頭に入れ子の型", Copy(nested, "auto A::F() -> int {}\n"), "auto A::F() -> State {}\n");

        // ---- const ----
        Check("const を付ける", Copy("int A::F() const {}\n", H("int F();")), H("int F() const;"));
        Check("const を外す", Copy("int A::F() {}\n", H("int F() const;")), H("int F();"));
        Check("const を付ける(noexcept override の前)", Copy("int A::F() const noexcept {}\n", H("int F() noexcept override;")), H("int F() const noexcept override;"));
        Check("const を外す(後ろに override)", Copy("int A::F() {}\n", H("const Foo& F() const override;")), H("int F() override;"));
        Check("型と const を同時に", Copy("float A::F(const int& x) const {}\n", H("int F(const int& x);")), H("float F(const int& x) const;"));
        Check("純粋仮想に const", Copy("int A::F() const {}\n", H("virtual int F() = 0;")), H("virtual int F() const = 0;"));

        // ---- 書きかけは読まない ----
        Check("const だけ", Type("const A::F() {}\n"), "!");
        Check("前の行の書きかけが混ざる", Type("foo\nbool A::F() {}\n"), "!");
        Check("組み込みの型が 2 つ", Type("int float A::F() {}\n"), "!");
        Check("後置が書きかけ", Type("auto A::F() -> {}\n"), "!");
        Check("コンストラクター", Type("A::A() {}\n"), "!");
        Check("unsigned long long", Type("unsigned long long A::F() {}\n"), "unsigned long long|unsigned long long");
        Check("大文字の型", Type("UINT A::F() {}\n"), "UINT|UINT");
        Check("HRESULT と WINAPI", Type("HRESULT WINAPI F() {}\n"), "HRESULT|HRESULT");
        Check("template の関数", Type("template <class T, class U>\nT F(U u) {}\n"), "T|T");
        Check("SAL", Type("_Use_decl_annotations_\nbool A::F() {}\n"), "bool|bool");
        Check("declspec", Type("__declspec(dllexport) bool F();\n"), "bool|bool");
        Check("extern C", Type("extern \"C\" int F();\n"), "int|int");

        // ---- 小窓の 1 行 ----
        string h = "class A {\n public:\n  // doc\n  virtual int F(\n      float x,  // px\n      int y) const;\n};\n";
        var hs = FunctionScan.Scan(h)[0];
        var ri = ReturnSync.Read(h, hs);
        Check("1 行にする", string.Join("|", ReturnSync.HeadLine(h, hs, ri.Start, ri.Length)), "virtual |int| F( float x, int y) const;");
        string d = "int A::F(int x) const {\n  return 1;\n}\n";
        Check("定義は本体の手前まで", string.Join("|", ReturnSync.HeadLine(d, FunctionScan.Scan(d)[0], 9, 5)), "int A::F(|int x|) const");
        string lng = "void F(" + string.Join(", ", Enumerable.Range(0, 30).Select(i => "int a" + i)) + ", float z);\n";
        var lp = ReturnSync.HeadLine(lng, FunctionScan.Scan(lng)[0], lng.IndexOf("float z"), 7);
        Check("長い行は、変わった所を残して省く", (lp[0].StartsWith("…") && lp[1] == "float z" && lp[2] == ");" && string.Concat(lp).Length <= 112).ToString(), "True");

        // ---- 小窓の色 ----
        Check("色: メンバー関数", Colors("virtual std::vector<Enemy*> Find(const Foo& a, int b = 3) const;", "Find", 2),
            "virtual:Keyword std:Namespace :::Operator vector:Type <:Operator Enemy:Type *:Operator >:Operator Find:Function (:Brace2 const:Keyword Foo:Type &:Operator a:Parameter ,:Operator int:Keyword b:Parameter =:Operator 3:Number ):Brace2 const:Keyword ;:Operator");
        Check("色: 名前のない引数", Colors("void F(const Foo, Bar, int);", "F", 0), "void:Keyword F:Function (:Brace0 const:Keyword Foo:Type ,:Operator Bar:Type ,:Operator int:Keyword ):Brace0 ;:Operator");
        Check("色: 既定値と入れ子の括弧", Colors("void F(State s = State::Idle, V v = V(1, x), int n = 1.5e-3f)", "F", 1),
            "void:Keyword F:Function (:Brace1 State:Type s:Parameter =:Operator State:Type :::Operator Idle:Enumerator ,:Operator V:Type v:Parameter =:Operator V:Type (:Brace2 1:Number ,:Operator x:Text ):Brace2 ,:Operator int:Keyword n:Parameter =:Operator 1.5e-3f:Number ):Brace1");
        Check("色: cpp の定義", Colors("Player::State Player::Get(const std::string& s)", "Get", 0),
            "Player:Type :::Operator State:Type Player:Type :::Operator Get:Function (:Brace0 const:Keyword std:Namespace :::Operator string:Type &:Operator s:Parameter ):Brace0");
        Check("色: 後置の戻り値", Colors("auto F(int a) -> std::map<int, Foo>;", "F", 0),
            "auto:Keyword F:Function (:Brace0 int:Keyword a:Parameter ):Brace0 -:Operator >:Operator std:Namespace :::Operator map:Type <:Operator int:Keyword ,:Operator Foo:Type >:Operator ;:Operator");
        Check("色: デストラクター", Colors("~Foo() override;", "~Foo", 0), "~:Operator Foo:Function (:Brace0 ):Brace0 override:Keyword ;:Operator");
        Check("括弧の深さ", PeekColor.DepthAt("namespace N { // {\n class A { void G() {} int F(); };", 47).ToString(), "2");
        foreach (string bad in new[] { "", "\"", "'\\", "F(", ")))", "<<<", "::", "0x", "void F(int a = \"" }) PeekColor.Split(bad, "F", 0);

        Console.WriteLine("return: pass=" + pass + " fail=" + fail);
        return fail;
    }
}
