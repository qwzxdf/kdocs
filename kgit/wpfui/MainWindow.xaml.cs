using System.IO;
using System.Windows;
using System.Windows.Controls.Primitives;
using System.Windows.Input;
using Wpf.Ui.Controls;
using WpfMenu = System.Windows.Controls.ContextMenu;
using WpfMenuItem = System.Windows.Controls.MenuItem;

namespace KGit;

public partial class MainWindow : FluentWindow
{
    readonly List<string> repos = new();
    int active;
    string? cur;
    RepoInfo info = new();
    bool loaded, busy;
    int gen;
    long lastFetch;
    string selPath = "";
    string cFilter = "", hFilter = "";
    int syncMode;
    List<FileChange> shownChanges = new();
    Dictionary<string, (int a, int d)> numstat = new();

    public MainWindow()
    {
        InitializeComponent();
        LoadSettings();
        Loaded += (_, _) => { if (repos.Count > 0) SwitchTo(Math.Clamp(active, 0, repos.Count - 1)); else Refresh(); };
        InputBindings.Add(new KeyBinding(new Cmd(() => OnCommit(null!, null!)), Key.Enter, ModifierKeys.Control));
        InputBindings.Add(new KeyBinding(new Cmd(() => _ = LoadAsync()), Key.F5, ModifierKeys.None));
    }

    sealed class Cmd : ICommand
    {
        readonly Action a;
        public Cmd(Action a) => this.a = a;
        public event EventHandler? CanExecuteChanged { add { } remove { } }
        public bool CanExecute(object? p) => true;
        public void Execute(object? p) => a();
    }

    // ---- 設定（ImGui / WinUI 版と同じ %APPDATA%\KGit\settings.txt を読む）
    static string DataDir()
    {
        var o = Environment.GetEnvironmentVariable("KGIT_DATA_DIR");
        return !string.IsNullOrEmpty(o) ? o : Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData), "KGit");
    }

    void LoadSettings()
    {
        try
        {
            foreach (var line in File.ReadAllLines(Path.Combine(DataDir(), "settings.txt")))
            {
                var l = line.TrimStart('﻿').TrimEnd();
                int eq = l.IndexOf('=');
                if (eq < 0) continue;
                string k = l[..eq], v = l[(eq + 1)..];
                if (k == "repo" && v.Length > 2 && v[1] == '|') repos.Add(v[2..]);
                else if (k == "active") int.TryParse(v, out active);
            }
        }
        catch { }
    }

    void SaveSettings()
    {
        // 試作では、リポジトリの一覧と選択だけを書く（WinUI 版の設定は上書きしない）
        if (Environment.GetEnvironmentVariable("KGIT_DATA_DIR") == null) return;
    }

    // ---- 読み込み
    void SwitchTo(int i)
    {
        if (i < 0 || i >= repos.Count) return;
        active = i;
        cur = repos[i];
        gen++;
        loaded = false;
        info = new RepoInfo();
        selPath = "";
        DiffList.ItemsSource = null;
        DiffEmpty.Visibility = Visibility.Visible;
        DiffTitle.Text = DiffAdd.Text = DiffDel.Text = "";
        Refresh();
        _ = LoadAsync();
    }

    async Task LoadAsync()
    {
        if (cur == null) return;
        int g = gen;
        string path = cur;
        var r = await Task.Run(() => RepoInfo.Read(path));
        if (g != gen) return;
        info = r;
        loaded = true;
        if (!r.Ok) SetStatus("リポジトリを開けません：" + r.Error, true);
        Refresh();
        _ = LoadNumstatAsync(g, path);
    }

    async Task LoadNumstatAsync(int g, string path)
    {
        if (info.Files.Count == 0) { numstat.Clear(); return; }
        var res = await Git.RunAsync(path, "diff", info.NoCommits ? "--cached" : "HEAD", "--numstat");
        if (g != gen) return;
        var m = new Dictionary<string, (int, int)>();
        foreach (var line in res.Out.Split('\n', StringSplitOptions.RemoveEmptyEntries))
        {
            var p = line.Split('\t');
            if (p.Length < 3) continue;
            int.TryParse(p[0], out int a);
            int.TryParse(p[1], out int d);
            m[p[2]] = (a, d);
        }
        numstat = m;
        foreach (var f in info.Files) if (m.TryGetValue(f.Path, out var v)) { f.Add = v.Item1; f.Del = v.Item2; }
        RebuildChanges();
    }

    void SetStatus(string t, bool err = false)
    {
        StatusText.Text = t;
        StatusText.Opacity = err ? 1 : 0.7;
    }

    // ---- 画面の更新
    void Refresh()
    {
        bool has = cur != null && loaded && info.Ok;
        RepoText.Text = cur == null ? "選んでください" : Path.GetFileName(cur.TrimEnd('\\', '/'));
        BranchText.Text = has ? (info.Detached ? "(detached)" : info.Branch) : "—";
        BranchBtn.IsEnabled = has;
        string big = "Fetch", sub = "リモートを確認します";
        var icon = SymbolRegular.ArrowSync24;
        string remote = info.Remotes.Contains("origin") ? "origin" : info.Remotes.FirstOrDefault() ?? "origin";
        syncMode = 0;
        if (has)
        {
            bool published = info.Upstream.Length > 0 && !info.Gone;
            if (!published && info.Remotes.Count > 0 && !info.Detached && !info.NoCommits) { syncMode = 2; icon = SymbolRegular.ArrowUpload24; big = "ブランチを公開（Push）"; sub = $"このブランチは、まだ {remote} にありません"; }
            else if (info.Behind > 0) { syncMode = 1; icon = SymbolRegular.ArrowDownload24; big = $"Pull  ↓{info.Behind}"; sub = info.Ahead > 0 ? $"手元にも、まだ送っていない ↑{info.Ahead} 件があります" : $"{remote} に新しい変更があります"; }
            else if (info.Ahead > 0) { syncMode = 2; icon = SymbolRegular.ArrowUpload24; big = $"Push  ↑{info.Ahead}"; sub = "まだ送っていないコミットがあります"; }
            else { big = "Fetch " + remote; sub = lastFetch > 0 ? "最終 Fetch：" + CommitItem.Rel(lastFetch) : "まだ Fetch していません"; }
        }
        SyncIcon.Symbol = icon;
        SyncMain.Text = big;
        SyncSub.Text = sub;
        SyncBtn.IsEnabled = has && info.Remotes.Count > 0;
        ChangesTab.Header = "変更" + (info.Files.Count > 0 ? "  " + info.Files.Count : "");
        RebuildChanges();
        RebuildHistory();
        bool amend = Amend.IsChecked == true;
        CommitBtn.IsEnabled = has && (info.Files.Count > 0 || amend);
        CommitPushBtn.IsEnabled = CommitBtn.IsEnabled && info.Remotes.Count > 0;
        CommitBtn.Content = has && !info.Detached ? info.Branch + " にコミット" : "コミット";
        StageAll.IsEnabled = has && info.Files.Count > 0;
        StageAll.IsChecked = info.Files.Count > 0 && info.Files.All(f => f.Staged);
    }

    void RebuildChanges()
    {
        shownChanges = info.Files.Where(f => cFilter.Length == 0 || f.Path.Contains(cFilter, StringComparison.OrdinalIgnoreCase)).ToList();
        ChangeList.ItemsSource = shownChanges;
        var sel = shownChanges.FindIndex(f => f.Path == selPath);
        if (sel >= 0) { suppress = true; ChangeList.SelectedIndex = sel; suppress = false; }
        bool empty = shownChanges.Count == 0 && (loaded || cur == null);
        ChangeEmpty.Visibility = empty ? Visibility.Visible : Visibility.Collapsed;
        if (cur == null) { ChangeEmptyTitle.Text = "リポジトリがありません"; ChangeEmptySub.Text = "上の「リポジトリ」からフォルダーを開いてください"; }
        else if (cFilter.Length > 0) { ChangeEmptyTitle.Text = "一致するファイルがありません"; ChangeEmptySub.Text = "絞り込みの文字を変えてみてください"; }
        else { ChangeEmptyTitle.Text = "変更はありません"; ChangeEmptySub.Text = "作業ツリーはきれいです。ファイルを編集すると、ここに出ます"; }
    }

    void RebuildHistory()
    {
        HistoryList.ItemsSource = info.Commits.Where(c => hFilter.Length == 0 ||
            (c.Subject + " " + c.Author + " " + c.Hash + " " + string.Join(' ', c.Refs.Select(r => r.Name))).Contains(hFilter, StringComparison.OrdinalIgnoreCase)).ToList();
    }

    bool suppress;

    // ---- 差分
    async void ShowDiff(string title, params string[] args)
    {
        if (cur == null) return;
        int g = gen;
        DiffTitle.Text = title;
        var res = await Git.RunAsync(cur, args);
        if (g != gen) return;
        var lines = await Task.Run(() => DiffLine.Parse(res.Out));
        if (lines.Count == 0) lines.Add(new DiffLine { Type = 'h', Text = "（差分はありません。バイナリのときは、テキストの差分として表示できません）" });
        DiffList.ItemsSource = lines;
        DiffEmpty.Visibility = Visibility.Collapsed;
        int a = lines.Count(l => l.Type == '+'), d = lines.Count(l => l.Type == '-');
        DiffAdd.Text = a > 0 ? "+" + a : "";
        DiffDel.Text = d > 0 ? "−" + d : "";
    }

    void OnChangeSelected(object sender, System.Windows.Controls.SelectionChangedEventArgs e)
    {
        if (suppress || ChangeList.SelectedItem is not FileChange f) return;
        selPath = f.Path;
        if (f.Untracked) ShowDiff(f.Path, "diff", "--no-index", "--no-color", "--", "NUL", f.Path);
        else ShowDiff(f.Path, "diff", info.NoCommits ? "--cached" : "HEAD", "--no-color", "--", f.Path);
    }

    void OnCommitSelected(object sender, System.Windows.Controls.SelectionChangedEventArgs e)
    {
        if (HistoryList.SelectedItem is not CommitItem c) return;
        ShowDiff(c.Hash[..7] + "  " + c.Subject, "show", "--format=", "-p", "--no-color", c.Hash);
    }

    void OnCFilter(object sender, System.Windows.Controls.TextChangedEventArgs e) { cFilter = CFilter.Text.Trim(); if (IsLoaded) RebuildChanges(); }
    void OnHFilter(object sender, System.Windows.Controls.TextChangedEventArgs e) { hFilter = HFilter.Text.Trim(); if (IsLoaded) RebuildHistory(); }

    void OnSummaryChanged(object sender, System.Windows.Controls.TextChangedEventArgs e)
    {
        int n = Summary.Text.Length;
        Counter.Text = n + " / 72";
        Counter.Opacity = n > 72 ? 1 : 0.5;
        Counter.Foreground = n > 72 ? System.Windows.Media.Brushes.Orange : Foreground;
    }

    // ---- 操作
    async Task RunOp(string label, IEnumerable<string[]> cmds, Action? after = null)
    {
        if (cur == null || busy) return;
        busy = true;
        Busy.Visibility = Visibility.Visible;
        SetStatus(label + "…");
        string path = cur;
        string? fail = null;
        await Task.Run(() =>
        {
            foreach (var c in cmds)
            {
                var r = Git.Run(path, c);
                if (!r.Ok) { fail = (r.Err.Length > 0 ? r.Err : r.Out).Trim(); if (fail.Length == 0) fail = "git " + c[0] + " が失敗しました"; break; }
                if (c[0] == "fetch") lastFetch = DateTimeOffset.UtcNow.ToUnixTimeSeconds();
            }
        });
        busy = false;
        Busy.Visibility = Visibility.Collapsed;
        await LoadAsync();
        if (fail != null) { SetStatus(label + "に失敗しました", true); await Msg(label + "に失敗しました", fail); }
        else { SetStatus(label + "が終わりました"); after?.Invoke(); }
    }

    static async Task Msg(string title, string text)
    {
        var mb = new Wpf.Ui.Controls.MessageBox { Title = title, Content = new System.Windows.Controls.TextBlock { Text = text, TextWrapping = TextWrapping.Wrap, MaxWidth = 460 }, CloseButtonText = "閉じる" };
        await mb.ShowDialogAsync();
    }

    void OnSync(object sender, RoutedEventArgs e)
    {
        string remote = info.Remotes.Contains("origin") ? "origin" : info.Remotes.FirstOrDefault() ?? "origin";
        if (syncMode == 0) _ = RunOp("Fetch", new[] { new[] { "fetch", "--all", "--prune" } });
        else if (syncMode == 1) _ = RunOp("Pull", new[] { new[] { "pull", "--ff-only" } });
        else _ = RunOp("Push", new[] { info.Upstream.Length > 0 && !info.Gone ? new[] { "push" } : new[] { "push", "-u", remote, "HEAD" } });
    }

    void OnStageClick(object sender, RoutedEventArgs e)
    {
        if (sender is not System.Windows.Controls.CheckBox cb || cb.DataContext is not FileChange f) return;
        if (cb.IsChecked == true) _ = RunOp("ステージ", new[] { new[] { "add", "--", f.Path } });
        else if (info.NoCommits) _ = RunOp("ステージ解除", new[] { new[] { "rm", "--cached", "-r", "--", f.Path } });
        else _ = RunOp("ステージ解除", new[] { new[] { "restore", "--staged", "--", f.Path } });
    }

    void OnStageAll(object sender, RoutedEventArgs e)
    {
        if (StageAll.IsChecked == true) _ = RunOp("すべてステージ", new[] { new[] { "add", "-A" } });
        else _ = RunOp("ステージを全部解除", new[] { new[] { "reset", "-q" } });
    }

    void OnAmend(object sender, RoutedEventArgs e) => Refresh();
    void OnCommit(object sender, RoutedEventArgs e) => DoCommit(false);
    void OnCommitPush(object sender, RoutedEventArgs e) => DoCommit(true);

    void DoCommit(bool push)
    {
        if (cur == null || !loaded) return;
        string sum = Summary.Text.Trim(), body = Description.Text.Trim();
        bool amend = Amend.IsChecked == true;
        if (sum.Length == 0 && !amend) { SetStatus("コミットの要約（1 行目）を書いてください", true); return; }
        if (info.Files.Any(f => f.Conflicted)) { SetStatus("競合が残っています。先に解決してください", true); return; }
        var cmds = new List<string[]>();
        if (!info.Files.Any(f => f.Staged) && info.Files.Count > 0) cmds.Add(new[] { "add", "-A" });
        var c = new List<string> { "commit" };
        if (amend) c.Add("--amend");
        if (sum.Length == 0) c.Add("--no-edit"); else { c.Add("-m"); c.Add(sum); }
        if (sum.Length > 0 && body.Length > 0) { c.Add("-m"); c.Add(body); }
        cmds.Add(c.ToArray());
        if (push) cmds.Add(info.Upstream.Length > 0 && !info.Gone ? new[] { "push" } : new[] { "push", "-u", info.Remotes.FirstOrDefault() ?? "origin", "HEAD" });
        _ = RunOp(push ? "コミットして Push" : "コミット", cmds, () => { Summary.Text = ""; Description.Text = ""; Amend.IsChecked = false; });
    }

    // ---- メニュー
    static void Open(WpfMenu m, FrameworkElement target)
    {
        m.PlacementTarget = target;
        m.Placement = PlacementMode.Bottom;
        m.IsOpen = true;
    }

    static WpfMenuItem Item(string text, SymbolRegular icon, Action fn)
    {
        var mi = new WpfMenuItem { Header = text, Icon = new SymbolIcon(icon) };
        mi.Click += (_, _) => fn();
        return mi;
    }

    void OnRepoMenu(object sender, RoutedEventArgs e)
    {
        var m = new WpfMenu();
        for (int i = 0; i < repos.Count; i++)
        {
            int k = i;
            m.Items.Add(Item(Path.GetFileName(repos[i].TrimEnd('\\', '/')), k == active ? SymbolRegular.Checkmark24 : SymbolRegular.Folder24, () => SwitchTo(k)));
        }
        if (repos.Count > 0) m.Items.Add(new System.Windows.Controls.Separator());
        m.Items.Add(Item("フォルダーを開く…", SymbolRegular.FolderOpen24, () =>
        {
            var dlg = new Microsoft.Win32.OpenFolderDialog();
            if (dlg.ShowDialog(this) == true) { repos.Add(dlg.FolderName); SwitchTo(repos.Count - 1); }
        }));
        Open(m, RepoBtn);
    }

    void OnBranchMenu(object sender, RoutedEventArgs e)
    {
        var m = new WpfMenu();
        foreach (var b in info.Local)
            m.Items.Add(Item(b, b == info.Branch ? SymbolRegular.Checkmark24 : SymbolRegular.BranchFork24, () => _ = RunOp("ブランチを切り替え", new[] { new[] { "switch", b } })));
        if (info.Remote.Count > 0) m.Items.Add(new System.Windows.Controls.Separator());
        foreach (var b in info.Remote)
            m.Items.Add(Item(b, SymbolRegular.CloudArrowDown24, () => _ = RunOp("ブランチを切り替え", new[] { new[] { "switch", "--track", b } })));
        Open(m, BranchBtn);
    }

    void OnMoreMenu(object sender, RoutedEventArgs e)
    {
        var m = new WpfMenu();
        m.Items.Add(Item("更新して読み直す（F5）", SymbolRegular.ArrowClockwise24, () => _ = LoadAsync()));
        m.Items.Add(Item("エクスプローラーで開く", SymbolRegular.Folder24, () => { if (cur != null) System.Diagnostics.Process.Start("explorer.exe", cur); }));
        Open(m, (FrameworkElement)sender);
    }
}
