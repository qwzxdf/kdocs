using System;
using System.ComponentModel.Composition;
using System.Runtime.InteropServices;
using Microsoft.VisualStudio;
using Microsoft.VisualStudio.Editor;
using Microsoft.VisualStudio.OLE.Interop;
using Microsoft.VisualStudio.Shell;
using Microsoft.VisualStudio.Text.Editor;
using Microsoft.VisualStudio.TextManager.Interop;
using Microsoft.VisualStudio.Utilities;

namespace KCppAssist
{
    /// <summary>設定「Insert キーを無効にする」。C++ だけでなく、すべてのテキスト エディターで効く。</summary>
    [Export(typeof(IVsTextViewCreationListener))]
    [ContentType("text")]
    [TextViewRole(PredefinedTextViewRoles.Editable)]
    internal sealed class InsertKeyListener : IVsTextViewCreationListener
    {
        [Import] internal IVsEditorAdaptersFactoryService Adapters { get; set; }

        public void VsTextViewCreated(IVsTextView textViewAdapter)
        {
            ThreadHelper.ThrowIfNotOnUIThread();
            var view = Adapters.GetWpfTextView(textViewAdapter);
            if (view == null) return;
            var filter = new Filter { View = view };
            IOleCommandTarget next;
            if (ErrorHandler.Succeeded(textViewAdapter.AddCommandFilter(filter, out next))) filter.Next = next;
        }

        /// <summary>
        /// キーではなく「上書きモードの切り替え」のコマンドを止める。Shift+Insert(貼り付け)と Ctrl+Insert(コピー)は別のコマンドなので、そのまま使える。
        /// </summary>
        private sealed class Filter : IOleCommandTarget
        {
            public IWpfTextView View;
            public IOleCommandTarget Next;

            public int QueryStatus(ref Guid group, uint count, OLECMD[] cmds, IntPtr text)
            {
                ThreadHelper.ThrowIfNotOnUIThread();
                return Next == null ? (int)Constants.OLECMDERR_E_NOTSUPPORTED : Next.QueryStatus(ref group, count, cmds, text);
            }

            public int Exec(ref Guid group, uint id, uint option, IntPtr input, IntPtr output)
            {
                ThreadHelper.ThrowIfNotOnUIThread();
                if (id == (uint)VSConstants.VSStd2KCmdID.TOGGLE_OVERTYPE_MODE && group == VSConstants.VSStd2K && Disabled())
                {
                    // 設定を変える前から上書きモードだったら、挿入に戻す
                    if (View.Options.GetOptionValue(DefaultTextViewOptions.OverwriteModeId)) View.Options.SetOptionValue(DefaultTextViewOptions.OverwriteModeId, false);
                    return VSConstants.S_OK;
                }
                return Next == null ? (int)Constants.OLECMDERR_E_NOTSUPPORTED : Next.Exec(ref group, id, option, input, output);
            }

            private static bool Disabled()
            {
                var opt = IncludeService.Options;
                return opt != null && opt.DisableInsertKey;
            }
        }
    }
}
