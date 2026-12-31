using System;
using System.Collections.Generic;
using System.Linq;
using KCppAssist;

static class Tests
{
    static int fail = 0, pass = 0;
    static void Eq(string name, object got, object want)
    {
        string g = got == null ? "<null>" : got.ToString(), w = want == null ? "<null>" : want.ToString();
        if (g == w) pass++; else { fail++; Console.WriteLine("FAIL " + name + ": got [" + g + "] want [" + w + "]"); }
    }

    static AssignScan.Assign At(string src)
    {
        int c = src.IndexOf('|');
        string text = src.Remove(c, 1);
        return AssignScan.Find(text, c);
    }

    // 型の推定を、部分の型を辞書で与えて組み立てる(Quick Info の代わり)
    static string Infer(string expr, Dictionary<string, string> known)
    {
        int off;
        expr = ExprType.StripParens(expr, out off);
        if (known.ContainsKey(expr)) return known[expr];
        var t = TypeInference.FromExpression(expr);
        if (t != null) return t;
        var b = ExprType.SplitBinary(expr);
        if (b != null) return ExprType.BinaryResult(b, b.Operands.Select(o => Infer(o.Key, known)).ToList());
        string op; int uo;
        var u = ExprType.Unary(expr, out op, out uo);
        if (u != null) return ExprType.UnaryResult(op, Infer(u, known));
        return ExprType.CastType(expr);
    }

    static void Main()
    {
        // ---- 言語 ----
        {
            var before = L.Current;
            L.Current = UiLanguage.English;
            Eq("lang: en", L.T("Getter を作る"), "Generate Getter");
            Eq("lang: en format", L.F("#include {0} を追加", "Foo"), "Add #include Foo");
            Eq("lang: missing key stays ja", L.T("訳のない文"), "訳のない文");
            L.Current = UiLanguage.Korean;
            Eq("lang: ko", L.T("やめる"), "취소");
            L.Current = UiLanguage.English;
            Eq("lang: phrases", L.Phrases("UTF-8 (BOM なし) → UTF-8 (BOM 付き)、改行 LF → CRLF"), "UTF-8 (no BOM) → UTF-8 (with BOM), Line ending LF → CRLF");
            Eq("lang: phrases whole", L.Phrases("そのまま"), "Unchanged");
            Eq("lang: phrases prefix", L.Phrases("読めない: access denied"), "Unreadable: access denied");
            L.Current = UiLanguage.Korean;
            L.Current = UiLanguage.English;
            Eq("lang: option description", L.T("True のとき、std::vector → <vector> のような、組み込みの対応表で、ヘッダーを決めます。"), "When True, decides the header from a built-in table such as std::vector → <vector>.");
            Eq("lang: description with path", L.T("True のとき、動作の記録を %LOCALAPPDATA%\\K-CppAssist\\vsix.log に書きます。不具合のとき、これを見ると原因が分かります。").StartsWith("When True, writes an activity log to %LOCALAPPDATA%\\K-CppAssist") ? "ok" : "ng", "ok");
            L.Current = UiLanguage.Japanese;
            Eq("lang: ja", L.T("やめる"), "やめる");
            Eq("lang: culture ja", L.FromCulture(new System.Globalization.CultureInfo("ja-JP")).ToString(), "Japanese");
            Eq("lang: culture zh", L.FromCulture(new System.Globalization.CultureInfo("zh-CN")).ToString(), "ChineseSimplified");
            Eq("lang: culture it -> en", L.FromCulture(new System.Globalization.CultureInfo("it-IT")).ToString(), "English");
            Eq("lang: culture de", L.FromCulture(new System.Globalization.CultureInfo("de-DE")).ToString(), "German");
            Eq("lang: culture pt-BR", L.FromCulture(new System.Globalization.CultureInfo("pt-BR")).ToString(), "Portuguese");
            L.Current = before;
        }

        // ---- Getter だけ・Setter だけ ----
        {
            string h = "class A {\n public:\n private:\n  int hp_;\n  const int max_;\n};\n";
            var c = AccessorEditor.ClassAt(h, h.IndexOf("hp_"));
            string refused; var skipped = new System.Collections.Generic.List<string>();
            var both = AccessorEditor.MakeLines(h, c, "hp_", "int", false, false, skipped, out refused);
            Eq("accessor: both", string.Join("|", both), "int GetHp() const { return hp_; }|void SetHp(int value) { hp_ = value; }");
            var g = AccessorEditor.MakeLines(h, c, "hp_", "int", false, false, skipped, out refused, true, false);
            Eq("accessor: getter only", string.Join("|", g), "int GetHp() const { return hp_; }");
            var s = AccessorEditor.MakeLines(h, c, "hp_", "int", false, false, skipped, out refused, false, true);
            Eq("accessor: setter only", string.Join("|", s), "void SetHp(int value) { hp_ = value; }");
            var ro = AccessorEditor.MakeLines(h, c, "max_", "int", true, false, skipped, out refused, false, true);
            Eq("accessor: setter of const refused", ro == null ? refused : "made", "max_ は const なので、Setter は作れません");
        }

        // ---- 文の切り出し ----
        // 整数リテラルは、値が収まる型にする
        Eq("lit int max", TypeInference.FromExpression("2147483647"), "int");
        Eq("lit over int", TypeInference.FromExpression("2147483648"), "long long");
        Eq("lit 5e9", TypeInference.FromExpression("5000000000"), "long long");
        Eq("lit 5e9u", TypeInference.FromExpression("5000000000u"), "unsigned long long");
        Eq("lit hex int", TypeInference.FromExpression("0x7FFFFFFF"), "int");
        Eq("lit hex uint", TypeInference.FromExpression("0xFFFFFFFF"), "unsigned int");
        Eq("lit hex long long", TypeInference.FromExpression("0x1FFFFFFFF"), "long long");
        Eq("lit hex ull", TypeInference.FromExpression("0xFFFFFFFFFFFFFFFF"), "unsigned long long");
        // 右辺の文字列リテラルに空白があっても、右辺の頭がずれない
        Eq("rhs string with space", At("void F() {\n  na|me = \"hello world\";\n}").Rhs, "\"hello world\"");
        Eq("rhs string concat with space", At("void F() {\n  na|me = \"a b\" + s;\n}").Rhs, "\"a b\" + s");
        Eq("rhs after comment", At("void F() {\n  na|me = /* c */ 5;\n}").Rhs, "5");
        Eq("rhs after line comment", At("void F() {\n  na|me = // c\n 5;\n}").Rhs, "5");
        var a = At("void A::F() {\n  stri|de_ = 3;\n}");
        Eq("single", a == null ? null : a.Name + "=" + a.Rhs, "stride_=3");
        a = At("void A::F() {\n  stride_ = 3;|\n}");
        Eq("after semicolon", a == null ? null : a.Name + "=" + a.Rhs, "stride_=3");
        a = At("void A::F() {\n  total_ = a +\n      b |+ c;\n}");
        Eq("multiline cont op", a == null ? null : a.Rhs.Replace("\n", "\\n").Replace(" ", ""), "a+\\nb+c");
        a = At("void A::F() {\n  v_ = Foo(a,\n         b|);\n  y = 2;\n}");
        Eq("multiline call", a == null ? null : a.Name + "=" + a.Rhs.Replace("\n", "").Replace(" ", ""), "v_=Foo(a,b)");
        a = At("void A::F() {\n  x_ = c\n      ? 1\n      : |2;\n}");
        Eq("multiline ternary", a == null ? null : a.Rhs.Replace("\n", "").Replace(" ", ""), "c?1:2");
        a = At("void A::F() {\n  auto f = [this] { count_ = 1|; };\n}");
        Eq("lambda one line", a == null ? null : a.Name + "=" + a.Rhs, "count_=1");
        a = At("void A::F() {\n  auto f = [this] {\n    count_ = comp|ute();\n  };\n}");
        Eq("lambda multi", a == null ? null : a.Name + "=" + a.Rhs, "count_=compute()");
        a = At("void A::F() {\n  if (x) { y_ = 2; }\n  z_ |= 5;\n}");
        Eq("second stmt after block", a == null ? null : a.Name + "=" + a.Rhs, "z_=5");
        a = At("void A::F() {\n  int x |= 0;\n}");
        Eq("already typed", a, null);
        a = At("void A::F() {\n  x_ += |1;\n}");
        Eq("compound", a, null);
        a = At("void A::F() {\n  this->w_ = 4|;\n}");
        Eq("this", a == null ? a : (object)(a.HasThis + a.Name), "Truew_");
        a = At("void A::F() {\n  m_ = Foo{1, 2}|;\n}");
        Eq("init list", a == null ? null : a.Rhs, "Foo{1, 2}");
        a = At("void A::F() {\n  m_ = foo()|\n  n_ = 2;\n}");
        Eq("no semicolon", a == null ? null : a.Rhs, "foo()");
        a = At("void A::F() {\n  // c\n  p_ = 1|; // trailing\n}");
        Eq("comment", a == null ? null : a.Rhs, "1");
        a = At("void A::F() {\n  case_ = 1; default: q_ = 2|;\n}");
        Eq("label", a == null ? null : a.Name, "q_");

        // ---- 式の型 ----
        var k = new Dictionary<string, string> {
            {"a","int"}, {"b","int"}, {"f","float"}, {"d","double"}, {"u","UINT"}, {"u2","UINT"}, {"n","size_t"}, {"s","std::string"},
            {"v","XMFLOAT3"}, {"p","char*"}, {"c","char"}, {"flag","bool"}, {"o", "std::chrono::steady_clock::time_point"}
        };
        Eq("int+int", Infer("a + b", k), "int");
        Eq("int+float", Infer("a + f", k), "float");
        Eq("float*double", Infer("f * d", k), "double");
        Eq("UINT+UINT", Infer("u + u2", k), "UINT");
        Eq("int+UINT", Infer("a + u", k), "unsigned int");
        Eq("size_t*2", Infer("n * 2", k), "unsigned long long");
        Eq("size_t*size_t", Infer("n * n", k), "size_t");
        Eq("char+char", Infer("c + c", k), "int");
        Eq("cmp", Infer("a < b", k), "bool");
        Eq("cmp==", Infer("a == b", k), "bool");
        Eq("logic", Infer("flag && a > 0", k), "bool");
        Eq("!x", Infer("!flag", k), "bool");
        Eq("-x", Infer("-a", k), "int");
        Eq("shift", Infer("u << 2", k), "UINT");
        Eq("string+lit", Infer("s + \"x\"", k), "std::string");
        Eq("lit+string", Infer("\"x\" + s", k), "std::string");
        Eq("vec*float", Infer("v * f", k), "XMFLOAT3");
        Eq("float*vec", Infer("f * v", k), "XMFLOAT3");
        Eq("ptr+int", Infer("p + 2", k), "char*");
        Eq("ptr-ptr", Infer("p - p", k), "ptrdiff_t");
        Eq("time-time", Infer("o - o", k), null);
        Eq("a+b*f", Infer("a + b * f", k), "float");
        Eq("parens", Infer("(a + b) * d", k), "double");
        Eq("float lit", Infer("a * 1.5f", k), "float");
        Eq("double lit", Infer("a / 2.0", k), "double");
        Eq("cast", Infer("(float)a", k), "float");
        Eq("cast+op", Infer("(float)a + 1", k), "float");
        Eq("exp", Infer("1e-3 * a", k), "double");
        Eq("template no op", Infer("std::make_unique<Foo>(a)", k), "std::unique_ptr<Foo>");
        Eq("addr", Infer("&a", k), "int*");
        Eq("unknown", Infer("zzz + a", k), null);

        // ---- クラス ----
        string cpp = "namespace game {\nvoid Outer::Inner::Func() {\n  x_ = 1;\n}\n}\n";
        var r = CppScan.EnclosingClassRef(cpp, cpp.IndexOf("x_"));
        Eq("nested ref", r == null ? null : r.Qualified + "|" + string.Join(",", r.Namespaces), "Outer::Inner|game");

        string hdr = "namespace game {\nclass Outer {\n public:\n  class Inner { int a_; };\n};\n}\nnamespace ui {\nclass Inner { int b_; };\nclass Outer { public: class Inner { int c_; }; };\n}\n";
        var ms = Scopes.Matches(hdr, r);
        Eq("matches count", ms.Count, 2);
        Eq("pick game::Outer::Inner", string.Join("::", ms[0].Key.Chain()), "game::Outer::Inner");

        string cpp2 = "namespace ui {\nvoid Inner::Func() {\n  x_ = 1;\n}\n}\n";
        var r2 = CppScan.EnclosingClassRef(cpp2, cpp2.IndexOf("x_"));
        var ms2 = Scopes.Matches(hdr, r2);
        Eq("ui::Inner first", string.Join("::", ms2[0].Key.Chain()), "ui::Inner");

        string inclass = "class W {\n public:\n  void Set() {\n    count_ = 1;\n  }\n private:\n  int count_;\n};\n";
        var r3 = CppScan.EnclosingClassRef(inclass, inclass.IndexOf("count_ = 1"));
        Eq("in-class", r3 == null ? null : r3.Name + "@" + r3.InFileOpen, "W@" + (inclass.IndexOf('{')));

        string lam = "void W::Run() {\n  auto f = [this] {\n    count_ = 2;\n  };\n}\n";
        var r4 = CppScan.EnclosingClassRef(lam, lam.IndexOf("count_ = 2"));
        Eq("lambda in member", r4 == null ? null : r4.Name, "W");

        string nonmember = "void Free() {\n  x = 1;\n}\n";
        Eq("free function", CppScan.EnclosingClassRef(nonmember, nonmember.IndexOf("x = 1")), null);


        // ---- 挿入位置: 同名の入れ子クラスのうち、選んだほうに入る ----
        var game = ms[0].Key;
        var ed = HeaderEditor.PlanAt(hdr, game.Open, "int z_;", "\n");
        Eq("insert inside game::Outer::Inner", ed != null && ed.Position > game.Open && ed.Position <= game.Close, true);
        var ui = ms2[0].Key;
        var ed2 = HeaderEditor.PlanAt(hdr, ui.Open, "int z_;", "\n");
        Eq("insert inside ui::Inner", ed2 != null && ed2.Position > ui.Open && ed2.Position <= ui.Close, true);

        // ---- 文の切り出しの追加ケース ----
        a = At("void A::F() {\n  x_ = a\n      + b\n      +| c;\n}");
        Eq("leading-op continuation", a == null ? null : a.Rhs.Replace("\n", "").Replace(" ", ""), "a+b+c");
        a = At("void A::F() {\n  foo(1);\n  |y_ = bar();\n}");
        Eq("caret at indent", a == null ? null : a.Name, "y_");
        a = At("void A::F() {\n  while (x) {\n    y_ = 1|;\n  }\n}");
        Eq("in while block", a == null ? null : a.Name, "y_");
        a = At("void A::F() {\n  std::sort(v.begin(), v.end(), [](int a, int b) { return a < b; });\n  |z_ = 3;\n}");
        Eq("after lambda call", a == null ? null : a.Name, "z_");
        a = At("void A::F() {\n  foo(1);|\n}");
        Eq("not assignment", a, null);
        // 右辺が文字列リテラル(Mask で空白になる)でも切り出せる
        a = At("void F() {\n  if (c) {\n    res|ult = \"NOT_FOUND\";\n  }\n}");
        Eq("string literal rhs", a == null ? null : a.Name + "=" + a.Rhs, "result=\"NOT_FOUND\"");
        a = At("void F() {\n  switch (k) {\n    case kOk:\n      ty|pe = \"OK\";\n  }\n}");
        Eq("string literal rhs after case",a == null ? null : a.Name + "=" + a.Rhs, "type=\"OK\"");
        a = At("void F() {\n  if (SUCCEEDED(hr))\n    p|Staging = temp;\n}");
        Eq("braceless if body", a == null ? null : a.Name + "=" + a.Rhs, "pStaging=temp");
        a = At("void F() {\n  if (x) y = 1;\n  else z|z = 2;\n}");
        Eq("braceless else body", a == null ? null : a.Name + "=" + a.Rhs, "zz=2");
        a = At("void F() {\n  if (SUC|CEEDED(hr))\n    pStaging = temp;\n}");
        Eq("caret in condition", a, null);
        a = At("void F() {\n  switch (k) {\n    case Pad::AXES:\n      re|sX = 1;\n  }\n}");
        Eq("case label with ::", a == null ? null : a.Name + "=" + a.Rhs, "resX=1");
        a = At("void F() {\n  switch (k) {\n    case kA:\n    case kB:\n    case kC:\n      ke|ep = true;\n  }\n}");
        Eq("stacked case labels", a == null ? null : a.Name + "=" + a.Rhs, "keep=true");

        Console.WriteLine("pass=" + pass + " fail=" + fail);
        int f2 = SyncTests.Run() + DefTests.Run() + MoveTests.Run() + TidyTests.Run() + FwdTests.Run() + GenTests.Run() + SymbolTests.Run() + RefactorTests.Run() + ReturnTests.Run() + GitTests.Run();
        Environment.Exit(fail == 0 && f2 == 0 ? 0 : 1);
    }
}
