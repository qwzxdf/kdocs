using System;
using System.ComponentModel.Composition;
using Microsoft.VisualStudio.Language.Intellisense.AsyncCompletion;
using Microsoft.VisualStudio.Text.Editor;
using Microsoft.VisualStudio.Utilities;

namespace KHlsl.Vsix
{
    /// <summary>
    /// 補完の一覧が出ている途中で、全角の文字(IME の変換中を含む)を打ったら、一覧を閉じる。
    /// 一度出た一覧は VS が持っているので、サーバーが候補を返さなくても残る。
    /// 残したままだと、変換を確定する Enter で、関係のない候補が入る。
    /// </summary>
    [Export(typeof(IWpfTextViewCreationListener))]
    [ContentType(KHlslContentType.Name)]
    [TextViewRole(PredefinedTextViewRoles.Editable)]
    internal sealed class KHlslImeGuard : IWpfTextViewCreationListener
    {
        [Import] internal IAsyncCompletionBroker Broker { get; set; }

        public void TextViewCreated(IWpfTextView view)
        {
            EventHandler changed = (s, e) =>
            {
                try
                {
                    var session = Broker.GetSession(view);
                    if (session == null || session.IsDismissed) return;
                    var caret = view.Caret.Position.BufferPosition;
                    // 変換中の文字は、キャレットの前だけでなく後ろに置かれることもある
                    if (caret.Position > 0 && (caret - 1).GetChar() > 127
                        || caret.Position < caret.Snapshot.Length && caret.GetChar() > 127) session.Dismiss();
                }
                catch (Exception) { }
            };
            view.TextBuffer.PostChanged += changed;
            view.Closed += (s, e) => view.TextBuffer.PostChanged -= changed;
        }
    }
}
