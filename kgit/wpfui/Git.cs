using System.Diagnostics;
using System.Text;
using System.Windows.Media;
using Wpf.Ui.Controls;

namespace KGit;

public sealed record GitResult(int Code, string Out, string Err)
{
    public bool Ok => Code == 0;
}

public static class Git
{
    // git.exe を呼ぶ（UI スレッドでは呼ばない）
    public static GitResult Run(string repo, params string[] args)
    {
        var psi = new ProcessStartInfo("git")
        {
            WorkingDirectory = repo,
            RedirectStandardOutput = true,
            RedirectStandardError = true,
            StandardOutputEncoding = Encoding.UTF8,
            StandardErrorEncoding = Encoding.UTF8,
            UseShellExecute = false,
            CreateNoWindow = true,
        };
        psi.Environment["GIT_TERMINAL_PROMPT"] = "0";
        psi.Environment["GIT_OPTIONAL_LOCKS"] = "0";
        foreach (var a in new[] { "-c", "core.quotepath=false", "-c", "color.ui=false" }) psi.ArgumentList.Add(a);
        foreach (var a in args) psi.ArgumentList.Add(a);
        using var p = Process.Start(psi)!;
        var err = p.StandardError.ReadToEndAsync();
        string o = p.StandardOutput.ReadToEnd();
        p.WaitForExit();
        return new GitResult(p.ExitCode, o, err.Result);
    }

    public static Task<GitResult> RunAsync(string repo, params string[] args) => Task.Run(() => Run(repo, args));
}

public sealed class FileChange
{
    public char X { get; set; }
    public char Y { get; set; }
    public string Path { get; set; } = "";
    public bool Conflicted;
    public bool Untracked => X == '?';
    public bool Staged => !Conflicted && X != ' ' && X != '?';
    public string Name => System.IO.Path.GetFileName(Path.TrimEnd('/')) + (Path.EndsWith('/') ? "/" : "");
    public string Dir => Path.TrimEnd('/').Contains('/') ? Path.TrimEnd('/')[..(Path.TrimEnd('/').LastIndexOf('/') + 1)] : "";
    public int Add { get; set; }
    public int Del { get; set; }
    public string Stat => (Add > 0 ? $"+{Add} " : "") + (Del > 0 ? $"−{Del}" : "");

    char Letter => Conflicted ? '!' : Untracked ? 'A' : (Staged && X != ' ' ? X : Y);
    public SymbolRegular Icon => Letter switch
    {
        'A' => SymbolRegular.Add24,
        'D' => SymbolRegular.Subtract24,
        'R' or 'C' => SymbolRegular.ArrowSwap24,
        '!' => SymbolRegular.Warning24,
        _ => SymbolRegular.Edit24,
    };
    static Color C(byte r, byte g, byte b) => Color.FromRgb(r, g, b);
    Color Tone => Letter switch
    {
        'A' => C(60, 190, 100),
        'D' => C(230, 80, 70),
        'R' or 'C' => C(76, 139, 245),
        '!' => C(232, 80, 60),
        _ => C(229, 170, 40),
    };
    public Brush IconBrush => new SolidColorBrush(Tone);
    public Brush BadgeBrush => new SolidColorBrush(Color.FromArgb(46, Tone.R, Tone.G, Tone.B));
    public Brush AddBrush => new SolidColorBrush(C(60, 190, 100));
}

public sealed class RefLabel
{
    public string Name { get; set; } = "";
    public int Kind { get; set; } // 0 ローカル、1 リモート、2 タグ
    public bool Head { get; set; }
    public string Text => (Head ? "● " : "") + Name;
    public Brush Back => new SolidColorBrush(Kind == 2 ? Color.FromArgb(70, 200, 160, 40) : Kind == 1 ? Color.FromArgb(60, 90, 140, 255) : Color.FromArgb(70, 40, 160, 90));
}

public sealed class CommitItem
{
    public string Hash { get; set; } = "";
    public string Author { get; set; } = "";
    public string Subject { get; set; } = "";
    public long Time { get; set; }
    public List<RefLabel> Refs { get; set; } = new();
    public string Initial => Author.Length > 0 ? Author[..1] : "?";
    static readonly Color[] Pal = { Color.FromRgb(0x4c, 0x8b, 0xf5), Color.FromRgb(0x3f, 0xb9, 0x7a), Color.FromRgb(0xe5, 0xa6, 0x28), Color.FromRgb(0xe0, 0x58, 0x4f), Color.FromRgb(0xa0, 0x78, 0xd8), Color.FromRgb(0x2f, 0xb5, 0xb0), Color.FromRgb(0xe6, 0x7e, 0x22), Color.FromRgb(0xd1, 0x6b, 0xa5) };
    public Brush Avatar
    {
        get
        {
            uint h = 0;
            foreach (char c in Author) h = h * 31 + c;
            return new SolidColorBrush(Pal[h % 8]);
        }
    }
    public string When => Rel(Time);
    public static string Rel(long t)
    {
        var d = DateTimeOffset.UtcNow.ToUnixTimeSeconds() - t;
        if (d < 60) return "たった今";
        if (d < 3600) return $"{d / 60} 分前";
        if (d < 86400) return $"{d / 3600} 時間前";
        if (d < 86400 * 30) return $"{d / 86400} 日前";
        return DateTimeOffset.FromUnixTimeSeconds(t).LocalDateTime.ToString("yyyy/MM/dd");
    }
}

public sealed class DiffLine
{
    public char Type = ' ';
    public int Old, New;
    public string Text = "";
    public string OldNo => Old > 0 ? Old.ToString() : "";
    public string NewNo => New > 0 ? New.ToString() : "";
    public string Shown => Type == '+' ? "+ " + Text : Type == '-' ? "- " + Text : Type == '@' || Type == 'h' ? Text : "  " + Text;
    public Brush Back => Type switch
    {
        '+' => new SolidColorBrush(Color.FromArgb(46, 60, 190, 80)),
        '-' => new SolidColorBrush(Color.FromArgb(46, 230, 70, 70)),
        '@' => new SolidColorBrush(Color.FromArgb(30, 80, 140, 255)),
        _ => Brushes.Transparent,
    };
    public Brush Bar => Type == '+' ? new SolidColorBrush(Color.FromRgb(60, 190, 100)) : Type == '-' ? new SolidColorBrush(Color.FromRgb(230, 80, 70)) : Brushes.Transparent;

    public static List<DiffLine> Parse(string diff, int max = 20000)
    {
        var res = new List<DiffLine>();
        int o = 0, n = 0;
        bool inHunk = false;
        foreach (var raw in diff.Split('\n'))
        {
            var l = raw.TrimEnd('\r');
            if (res.Count >= max) break;
            if (l.StartsWith("@@"))
            {
                var m = System.Text.RegularExpressions.Regex.Match(l, @"@@ -(\d+)(?:,\d+)? \+(\d+)");
                if (m.Success) { o = int.Parse(m.Groups[1].Value); n = int.Parse(m.Groups[2].Value); }
                inHunk = true;
                res.Add(new DiffLine { Type = '@', Text = l });
            }
            else if (!inHunk) continue;
            else if (l.StartsWith('+')) res.Add(new DiffLine { Type = '+', New = n++, Text = l[1..] });
            else if (l.StartsWith('-')) res.Add(new DiffLine { Type = '-', Old = o++, Text = l[1..] });
            else if (l.StartsWith('\\')) res.Add(new DiffLine { Type = 'h', Text = l });
            else if (l.StartsWith(' ')) res.Add(new DiffLine { Type = ' ', Old = o++, New = n++, Text = l[1..] });
        }
        return res;
    }
}

public sealed class RepoInfo
{
    public bool Ok = true;
    public string Error = "";
    public string Branch = "";
    public string Upstream = "";
    public bool Detached, NoCommits, Gone;
    public int Ahead, Behind;
    public bool Merging;
    public List<FileChange> Files = new();
    public List<CommitItem> Commits = new();
    public List<string> Local = new(), Remote = new();
    public List<string> Remotes = new();

    public static RepoInfo Read(string path)
    {
        var info = new RepoInfo();
        var tStatus = Task.Run(() => Git.Run(path, "status", "--porcelain=v1", "-b"));
        var tLog = Task.Run(() => Git.Run(path, "log", "--exclude=refs/stash", "--all", "--topo-order", "-n", "400", "--format=%H%x1f%an%x1f%at%x1f%D%x1f%s%x1e"));
        var tRefs = Task.Run(() => Git.Run(path, "for-each-ref", "--format=%(refname)", "refs/heads", "refs/remotes"));
        var tRem = Task.Run(() => Git.Run(path, "remote"));
        var tDir = Task.Run(() => Git.Run(path, "rev-parse", "--absolute-git-dir"));
        Task.WaitAll(tStatus, tLog, tRefs, tRem, tDir);
        var st = tStatus.Result;
        if (!st.Ok) { info.Ok = false; info.Error = st.Err.Trim(); return info; }
        foreach (var l in st.Out.Split('\n', StringSplitOptions.RemoveEmptyEntries))
        {
            var line = l.TrimEnd('\r');
            if (line.StartsWith("## "))
            {
                var b = line[3..];
                if (b.StartsWith("No commits yet on ")) { info.NoCommits = true; info.Branch = b["No commits yet on ".Length..]; continue; }
                if (b.StartsWith("HEAD (no branch)")) { info.Detached = true; continue; }
                int br = b.IndexOf(" [", StringComparison.Ordinal);
                string names = br < 0 ? b : b[..br];
                int dots = names.IndexOf("...", StringComparison.Ordinal);
                info.Branch = dots < 0 ? names : names[..dots];
                if (dots >= 0) info.Upstream = names[(dots + 3)..];
                if (br >= 0)
                {
                    var tag = b[(br + 2)..].TrimEnd(']');
                    foreach (var part in tag.Split(", "))
                    {
                        if (part.StartsWith("ahead ")) info.Ahead = int.Parse(part[6..]);
                        else if (part.StartsWith("behind ")) info.Behind = int.Parse(part[7..]);
                        else if (part == "gone") info.Gone = true;
                    }
                }
                continue;
            }
            if (line.Length < 4) continue;
            char x = line[0], y = line[1];
            string p = line[3..];
            int arrow = p.IndexOf(" -> ", StringComparison.Ordinal);
            if (arrow >= 0) p = p[(arrow + 4)..];
            bool conflict = x == 'U' || y == 'U' || (x == 'A' && y == 'A') || (x == 'D' && y == 'D');
            info.Files.Add(new FileChange { X = x, Y = y, Path = p.Trim('"'), Conflicted = conflict });
        }
        foreach (var rec in tLog.Result.Out.Split('\u001e', StringSplitOptions.RemoveEmptyEntries))
        {
            var f = rec.Trim('\n', '\r').Split('\u001f');
            if (f.Length < 5) continue;
            var c = new CommitItem { Hash = f[0], Author = f[1], Time = long.TryParse(f[2], out var t) ? t : 0, Subject = f[4] };
            foreach (var r in f[3].Split(", ", StringSplitOptions.RemoveEmptyEntries))
            {
                if (r.StartsWith("HEAD -> ")) c.Refs.Add(new RefLabel { Name = r[8..], Head = true });
                else if (r == "HEAD") continue;
                else if (r.StartsWith("tag: ")) c.Refs.Add(new RefLabel { Name = r[5..], Kind = 2 });
                else c.Refs.Add(new RefLabel { Name = r, Kind = r.Contains('/') ? 1 : 0 });
            }
            info.Commits.Add(c);
        }
        foreach (var r in tRefs.Result.Out.Split('\n', StringSplitOptions.RemoveEmptyEntries))
        {
            if (r.StartsWith("refs/heads/")) info.Local.Add(r[11..]);
            else if (r.StartsWith("refs/remotes/") && !r.EndsWith("/HEAD")) info.Remote.Add(r[13..]);
        }
        info.Remotes = tRem.Result.Out.Split('\n', StringSplitOptions.RemoveEmptyEntries).Select(s => s.Trim()).ToList();
        var gd = tDir.Result.Out.Trim();
        info.Merging = gd.Length > 0 && System.IO.File.Exists(System.IO.Path.Combine(gd, "MERGE_HEAD"));
        return info;
    }
}
