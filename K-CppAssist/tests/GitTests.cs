using System;
using System.IO;
using KCppAssist;

static class GitTests
{
    static int fail = 0, pass = 0;
    static void Eq(string name, object got, object want)
    {
        string g = got == null ? "<null>" : got.ToString(), w = want == null ? "<null>" : want.ToString();
        if (g == w) pass++; else { fail++; Console.WriteLine("FAIL " + name + ": got [" + g + "] want [" + w + "]"); }
    }

    static string Count(string z)
    {
        var c = GitCommit.ParseStatus(z);
        return c.Staged + "/" + c.Total + "/" + c.Conflicts + " " + GitCommit.Decide(c, false);
    }

    public static int Run()
    {
        Eq("git: clean", Count(""), "0/0/0 Nothing");
        Eq("git: unstaged only", Count(" M a.cpp\0?? b c.h\0 D d.h\0"), "0/3/0 StageAll");
        Eq("git: staged wins", Count("M  a.cpp\0 M b.cpp\0MM c.cpp\0"), "2/3/0 StagedOnly");
        Eq("git: rename has two names", Count("R  new.h\0old.h\0?? x\0"), "1/2/0 StagedOnly");
        Eq("git: conflicts", Count("UU a\0AA b\0DD c\0M  d\0"), "1/4/3 Conflict");
        Eq("git: merge without changes", GitCommit.Decide(GitCommit.ParseStatus(""), true), GitCommit.Plan.Merge);
        Repository();

        Console.WriteLine("git: pass=" + pass + " fail=" + fail);
        return fail == 0 ? 0 : 1;
    }

    // 本物の git で、一時フォルダーのリポジトリと、その push 先を使う(利用者のリポジトリには触らない)
    static void Repository()
    {
        string dir = Path.Combine(Path.GetTempPath(), "kcpp-git-test-" + Guid.NewGuid().ToString("N"));
        string repo = Path.Combine(dir, "work"), remote = Path.Combine(dir, "remote.git");
        Directory.CreateDirectory(repo);
        try
        {
            Func<string, GitCommit.Result> git = a => GitCommit.Run("git", repo, a, GitCommit.QuickTimeout);
            if (!git("--version").Ok) { Console.WriteLine("git: not found, repository tests skipped"); return; }
            git("init -q");
            git("config user.name test");
            git("config user.email test@example.invalid");
            git("config commit.gpgsign false");
            git("config core.autocrlf false");
            git("config core.hooksPath no-hooks");
            git("config push.default current");

            GitCommit.Result failure;
            File.WriteAllText(Path.Combine(repo, "a.txt"), "a\n");
            File.WriteAllText(Path.Combine(repo, "b.txt"), "b\n");
            var state = GitCommit.Read("git", repo, out failure);
            Eq("git: new repo plan", state == null ? (object)failure.Message : state.Plan, GitCommit.Plan.StageAll);
            Eq("git: stage all", GitCommit.StageAll("git", state.Root).Ok, true);
            Eq("git: commit", GitCommit.Commit("git", state.Root, "日本語の \"Commit\"").Ok, true);
            Eq("git: message kept", git("log -1 --format=%s").Output.Trim(), "日本語の \"Commit\"");

            File.WriteAllText(Path.Combine(repo, "a.txt"), "a2\n");
            File.WriteAllText(Path.Combine(repo, "b.txt"), "b2\n");
            git("add a.txt");
            state = GitCommit.Read("git", repo, out failure);
            Eq("git: staged only plan", state.Plan, GitCommit.Plan.StagedOnly);
            GitCommit.Commit("git", state.Root, "Commit");
            Eq("git: unstaged stays", git("status --porcelain").Output.Trim(), "M b.txt");

            Eq("git: push without remote fails", GitCommit.Push("git", repo).Ok, false);
            Eq("git: unpushed without remote", GitCommit.Unpushed("git", repo), 2);
            git("init -q --bare \"" + remote + "\"");
            git("remote add origin \"" + remote + "\"");
            var push = GitCommit.Push("git", repo);
            Eq("git: push", push.Ok ? "ok" : push.Message, "ok");
            Eq("git: nothing left to push", GitCommit.Unpushed("git", repo), 0);

            var none = GitCommit.Commit("git", repo, "Commit");
            Eq("git: nothing staged fails with text", !none.Ok && none.Message.Length > 0, true);
        }
        finally
        {
            try
            {
                foreach (string f in Directory.GetFiles(dir, "*", SearchOption.AllDirectories)) File.SetAttributes(f, FileAttributes.Normal);
                Directory.Delete(dir, true);
            }
            catch (Exception ex) { Console.WriteLine("git: could not delete " + dir + ": " + ex.Message); }
        }
    }
}
