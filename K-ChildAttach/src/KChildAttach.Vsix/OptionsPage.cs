using System.ComponentModel;
using Microsoft.VisualStudio.Shell;

namespace KChildAttach
{
    /// <summary>ツール → オプション → K-ChildAttach → 全般</summary>
    public class OptionsPage : DialogPage
    {
        [Category("全般")]
        [DisplayName("子プロセスに自動でアタッチする")]
        [Description("True のとき、デバッグ中のプロセスが子プロセスを起動したら、そのプロセスにも自動でデバッガーをアタッチします。")]
        public bool Enabled { get; set; } = true;

        [Category("対象")]
        [DisplayName("アタッチする exe 名")]
        [Description("アタッチする exe のファイル名。ワイルドカード（* と ?）が使えます。複数は ; で区切ります（例: Game*.exe;Tool.exe）。* はすべて。")]
        public string IncludeNames { get; set; } = "*";

        [Category("対象")]
        [DisplayName("アタッチしない exe 名")]
        [Description("アタッチしない exe のファイル名（; 区切り、ワイルドカード可）。「アタッチする exe 名」より優先します。ここに入れた exe の子プロセスは、見つけて、条件に合えばアタッチします。")]
        public string ExcludeNames { get; set; } = "conhost.exe;cmd.exe;WerFault.exe;vsjitdebugger.exe;msvsmon.exe;vsdbg.exe;vsdbg-ui.exe;vswhere.exe;MSBuild.exe;cl.exe;link.exe;lib.exe;rc.exe;mt.exe;cvtres.exe;mspdbsrv.exe;mspdbcmf.exe;vctip.exe;Tracker.exe;dxc.exe;fxc.exe;cmake.exe;ninja.exe;vcpkg*.exe;git.exe;where.exe;xcopy.exe;robocopy.exe;powershell.exe;pwsh.exe";

        [Category("対象")]
        [DisplayName(".NET のプロセスにもアタッチする")]
        [Description("False（初期値）のとき、ネイティブ（C++ など）のプロセスだけにアタッチします。True にすると、.NET のプロセスにも、デバッガーの種類を自動で選んでアタッチします。")]
        public bool AttachManaged { get; set; } = false;

        [Category("動作")]
        [DisplayName("アタッチが終わるまで子プロセスを止める")]
        [Description("True（初期値）のとき、子プロセスを見つけたらすぐ一時停止し、アタッチが終わってから再開します。main の先頭のブレークポイントにも止まりやすくなります。False にすると止めませんが、短い処理は、アタッチ前に終わることがあります。")]
        public bool SuspendUntilAttached { get; set; } = true;

        [Category("動作")]
        [DisplayName("子プロセスを探す間隔 (ミリ秒)")]
        [Description("プロセスの一覧を調べる間隔。短いほど早く見つかりますが、デバッグ中の CPU を少し使います。5〜1000。")]
        public int PollIntervalMs { get; set; } = 15;

        [Category("動作")]
        [DisplayName("出力ウィンドウにログを書く")]
        [Description("True のとき、出力ウィンドウの「K-ChildAttach」に、見つけた子プロセスとアタッチの結果を書きます。")]
        public bool Log { get; set; } = true;
    }
}
