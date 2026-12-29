using System;
using System.Runtime.InteropServices;
using Microsoft.VisualStudio.Shell;

namespace KCppAssist.BuildStack
{
    /// <summary>コンパイル エラーの呼び出し履歴の窓。下の欄に、「エラー一覧」「問題の詳細」と並ぶタブとして入る。</summary>
    [Guid(GuidText)]
    public sealed class BuildStackWindow : ToolWindowPane
    {
        internal const string GuidText = "3f0c7f5e-93d5-4a0b-8a57-5c1f0d8f6a42";

        internal BuildStackView View { get; private set; }

        public BuildStackWindow() : base(null)
        {
            Caption = L.T("コンパイル呼び出し履歴");
            View = new BuildStackView();
            Content = View;
        }

        public override void OnToolWindowCreated()
        {
            base.OnToolWindowCreated();
            var package = Package as KCppAssistPackage;
            if (package != null) package.AttachBuildStack(View);
        }
    }
}
