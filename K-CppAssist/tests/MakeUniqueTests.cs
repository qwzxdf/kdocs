using System;
using KCppAssist;

// 「std::make_u」まで打ったときの補完(MakeUniqueGen)のテスト
static class MakeUniqueTests
{
    static int pass, fail;

    const string Header =
        "#pragma once\n" +
        "class JobExecutors {\n public:\n  JobExecutors();\n  ~JobExecutors();\n  JobExecutors(const JobExecutors&) = delete;\n  JobExecutors& operator=(const JobExecutors&) = delete;\n  JobExecutors(JobExecutors&&) = default;\n  void Run(int n);\n private:\n  int n_ = 0;\n};\n";
    const string WithArgs = "class Pool {\n public:\n  Pool() = default;\n  explicit Pool(int n);\n};\n";
    const string Owner =
        "#pragma once\n#include <memory>\nclass JobExecutors;\nclass Pool;\n" +
        "using PoolPtr = std::unique_ptr<Pool>;\n" +
        "class Base {\n protected:\n  std::unique_ptr<JobExecutors> base_jobs_;\n};\n" +
        "class Game : public Base {\n public:\n  void Init();\n private:\n  std::unique_ptr<JobExecutors> job_executors_;\n  std::unique_ptr<Pool> pool_;\n  PoolPtr alias_;\n  std::shared_ptr<Pool> shared_;\n  std::unique_ptr<int[]> buf_;\n  std::vector<std::unique_ptr<JobExecutors>> list_;\n  std::vector<std::shared_ptr<Pool>> pools_;\n  JobExecutors* raw_;\n  Pool* raw_pool_;\n  int* ints_;\n  std::unique_ptr<IRender> render_;\n  IRender* raw_render_;\n  std::unique_ptr<Plain> plain_;\n  std::unique_ptr<Unknown> unknown_;\n  int n_;\n};\n";

    static string Find(string name)
    {
        if (name == "JobExecutors") return Header;
        if (name == "Pool") return WithArgs;
        if (name == "Game" || name == "Base") return Owner;
        if (name == "IRender") return "class IRender {\n public:\n  virtual ~IRender() = default;\n  virtual void Draw() const = 0;\n};\n";
        if (name == "Plain") return "struct Plain { int a; int b; };\n";
        return null;
    }

    static void Check(string name, string code, string expected)
    {
        int caret = code.IndexOf('|');
        string text = code.Remove(caret, 1);
        var p = MakeUniqueGen.Make(text, caret, Find);
        string got = p == null ? null : p.Text;
        if (got == expected) pass++; else { fail++; Console.WriteLine("FAIL: " + name + " => " + (got ?? "(null)")); }
    }

    static void Body(string name, string line, string expected)
    {
        Check(name, "#include \"game.h\"\nvoid Game::Init() {\n  " + line + "\n}\n", expected);
    }

    static int Main()
    {
        Body("no args", "job_executors_ = std::make_u|", "nique<JobExecutors>();");
        Body("this->", "this->job_executors_ = std::make_u|", "nique<JobExecutors>();");
        Body("typed more", "job_executors_ = std::make_uni|", "que<JobExecutors>();");
        Body("typed all", "job_executors_ = std::make_unique|", "<JobExecutors>();");
        Body("with args", "pool_ = std::make_u|", "nique<Pool>(");
        Body("alias", "alias_ = std::make_u|", "nique<Pool>(");
        Body("base member", "base_jobs_ = std::make_u|", "nique<JobExecutors>();");
        Body("no ctor", "plain_ = std::make_u|", "nique<Plain>();");
        Body("unknown class", "unknown_ = std::make_u|", "nique<Unknown>(");
        Body("array", "buf_ = std::make_u|", "nique<int[]>(");
        Body("shared_ptr with make_u", "shared_ = std::make_u|", null);
        Body("shared", "shared_ = std::make_s|", "hared<Pool>(");
        Body("shared decl", "std::shared_ptr<JobExecutors> s = std::make_sha|", "red<JobExecutors>();");
        Body("new", "raw_ = new|", " JobExecutors();");
        Body("new space", "raw_ = new |", "JobExecutors();");
        Body("new with args", "raw_pool_ = new |", "Pool(");
        Body("new decl", "JobExecutors* j = new |", "JobExecutors();");
        Body("new int", "ints_ = new |", null);
        Body("new abstract", "raw_render_ = new |", null);
        Body("new on unique", "job_executors_ = new |", null);
        Body("abstract", "render_ = std::make_u|", "nique<");
        Body("push_back", "list_.push_back(std::make_u|", "nique<JobExecutors>());");
        Body("emplace_back closed", "list_.emplace_back(std::make_u|);", "nique<JobExecutors>()");
        Body("push args", "pools_.push_back(std::make_s|)", "hared<Pool>(");
        Body("push local", "std::vector<std::unique_ptr<Pool>> v;\n  v.push_back(std::make_u|", "nique<Pool>(");
        Check("return", "std::unique_ptr<JobExecutors> Make() {\n  return std::make_u|\n}\n", "nique<JobExecutors>();");
        Check("return method", "std::shared_ptr<Pool> Game::Create() const {\n  return std::make_s|\n}\n", "hared<Pool>(");
        Check("return in lambda", "std::unique_ptr<JobExecutors> Make() {\n  auto f = [] {\n    return std::make_u|\n  };\n}\n", null);
        Check("init list", "Game::Game() : job_executors_(std::make_u|) {}\n", "nique<JobExecutors>()");
        Check("init list 2", "Game::Game()\n    : n_(f(1)),\n      job_executors_(std::make_u|\n", "nique<JobExecutors>())");
        Check("call arg", "void Game::Init() {\n  Use(std::make_u|\n}\n", null);
        Body("int", "n_ = std::make_u|", null);
        Body("missing name", "nope_ = std::make_u|", null);
        Body("make_s", "job_executors_ = std::make_s|", null);
        Body("no std", "job_executors_ = make_u|", null);
        Body("compare", "if (job_executors_ == std::make_u|", null);
        Body("comment", "// job_executors_ = std::make_u|", null);
        Body("text after", "job_executors_ = std::make_u| ;", null);
        Body("declaration", "std::unique_ptr<JobExecutors> jobs = std::make_u|", "nique<JobExecutors>();");
        Body("local variable", "std::unique_ptr<Pool> job_executors_;\n  job_executors_ = std::make_u|", "nique<Pool>(");
        Check("parameter", "void F(std::unique_ptr<JobExecutors>& out) {\n  out = std::make_u|\n}\n", "nique<JobExecutors>();");
        Check("inline", "struct A {\n  void F() {\n    p_ = std::make_u|\n  }\n  std::unique_ptr<Pool> p_;\n};\n", "nique<Pool>(");
        Check("same file, ns", "namespace g {\nstruct B {};\n}\nvoid F() {\n  std::unique_ptr<g::B> b;\n  b = std::make_u|\n}\n", "nique<g::B>();");
        Check("default argument", "struct C { C(int n = 1); };\nvoid F() {\n  std::unique_ptr<C> c = std::make_u|\n}\n", "nique<C>(");
        Check("template ctor", "struct D { template <class... A> D(A&&... a); };\nvoid F() {\n  std::unique_ptr<D> d = std::make_u|\n}\n", "nique<D>(");
        Check("deleted arg ctor", "struct E { E() = default; E(int) = delete; };\nvoid F() {\n  std::unique_ptr<E> e = std::make_u|\n}\n", "nique<E>();");
        Check("inherited", "struct F1 : Base { using Base::Base; };\nvoid F() {\n  std::unique_ptr<F1> f = std::make_u|\n}\n", "nique<F1>(");
        Check("std type", "void F() {\n  std::unique_ptr<std::string> s = std::make_u|\n}\n", "nique<std::string>(");

        Console.WriteLine("makeunique: " + pass + " passed, " + fail + " failed");
        return fail == 0 ? 0 : 1;
    }
}
