using System;
using KCppAssist;

// 「for (images」まで打ったときの下書き(RangeForGen)のテスト
static class RangeForTests
{
    static int pass, fail;

    static string Find(string name)
    {
        if (name == "Model") return "struct Model {\n  std::vector<Image> images;\n  std::map<int, int> table;\n  int count;\n};\n";
        if (name == "Game") return "class Game {\n  void Init();\n  std::vector<Enemy> enemies_;\n  std::unique_ptr<Model> model_;\n  Model* raw_;\n};\n";
        return null;
    }

    static void Eq(string name, string got, string expected)
    {
        if (got == expected) pass++; else { fail++; Console.WriteLine("FAIL: " + name + " => " + (got ?? "(null)")); }
    }

    /// <summary>line の「|」がキャレット。書いたあとの for の行を比べる。</summary>
    static void Check(string name, string line, bool asked, string expected)
    {
        string code = "void Game::Init(const Model& in_model, Model* ptr, int count) {\r\n  std::vector<int> values;\r\n  auto made = Make();\r\n  " + line + "\r\n}\r\n";
        int caret = code.IndexOf('|');
        string text = code.Remove(caret, 1);
        var p = RangeForGen.Make(text, caret, asked, "  ", Find);
        string got = null;
        if (p != null)
        {
            string done = text.Remove(p.Position, p.Length).Insert(p.Position, p.Text);
            int at = done.LastIndexOf('\n', p.Position) + 1;
            got = done.Substring(at, done.IndexOf('\r', at) - at).Trim();
            // キャレットは、波括弧の中の、字下げした空の行。閉じ波括弧は for とそろう
            Eq(name + " (body)", done.Substring(0, p.Position + p.Caret).EndsWith("{\r\n    ") && done.Substring(p.Position + p.Caret).StartsWith("\r\n  }\r\n}") ? "ok" : done, "ok");
        }
        Eq(name, got, expected);
    }

    static int Main()
    {
        Check("local", "for(values|)", false, "for(const auto& value : values) {");
        Check("no close", "for (values|", false, "for (const auto& value : values) {");
        Check("right of close", "for (values)|", false, "for (const auto& value : values) {");
        Check("member", "for (enemies_|)", false, "for (const auto& enemy : enemies_) {");
        Check("this", "for (this->enemies_|)", false, "for (const auto& enemy : this->enemies_) {");
        Check("dot", "for (in_model.images|)", false, "for (const auto& image : in_model.images) {");
        Check("member of a parameter", "for (images|)", false, "for (const auto& image : ptr->images) {");
        Check("map", "for (in_model.table|)", false, "for (const auto& [key, value] : in_model.table) {");
        Check("smart pointer", "for (model_->images|)", false, "for (const auto& image : model_->images) {");
        Check("number", "for (count|)", true, null);
        Check("number member", "for (in_model.count|)", true, null);
        Check("unknown", "for (things|)", false, null);
        Check("unknown, asked", "for (things)|", true, "for (const auto& thing : things) {");
        Check("auto", "for (made|)", false, null);
        Check("auto, asked", "for (made|)", true, "for (const auto& item : made) {");
        Check("index loop", "for (int i|)", true, null);
        Check("keyword", "for (int|)", true, null);
        Check("already written", "for (auto& x : values|)", true, null);
        Check("call", "before(values|)", true, null);
        Check("comment", "// for (values|)", true, null);

        foreach (var p in new[] { "images:image", "m_meshes:mesh", "entries_:entry", "indices:index", "image_list:item", "data:item", "a.boxes:box", "s:item" })
            Eq(p, RangeForGen.ElementName(p.Split(':')[0]), p.Split(':')[1]);
        Eq("small_vector", RangeForGen.RangeKind("small_vector<u32, 4>").ToString(), "False");
        Eq("umap", RangeForGen.RangeKind("const std::unordered_map<int, int>&").ToString(), "True");
        Eq("pointer", RangeForGen.RangeKind("std::vector<int>*").ToString(), "");
        Console.WriteLine("range for: " + pass + " passed, " + fail + " failed");
        return fail == 0 ? 0 : 1;
    }
}
