using System;
using System.Collections.Generic;
using System.ComponentModel.Composition;
using System.IO;
using System.Linq;
using System.Threading.Tasks;
using System.Windows.Threading;
using Microsoft.VisualStudio.Editor;
using Microsoft.VisualStudio.Language.Intellisense.AsyncCompletion;
using Microsoft.VisualStudio.Shell;
using Microsoft.VisualStudio.Text;
using Microsoft.VisualStudio.Text.Editor;
using Microsoft.VisualStudio.Text.Operations;
using Microsoft.VisualStudio.Utilities;

namespace KCppAssist
{
    /// <summary>C/C++ のエディターが開くたびに、関数の引数の変更を相手(ヘッダー⇔cpp)へ写す監視を付ける。設定が Auto でなければ、何もしない。</summary>
    [Export(typeof(IWpfTextViewCreationListener))]
    [ContentType("C/C++")]
    [TextViewRole(PredefinedTextViewRoles.Document)]
    internal sealed class SignatureSyncListener : IWpfTextViewCreationListener
    {
        [Import] internal ITextDocumentFactoryService Documents { get; set; }
        [Import] internal ITextUndoHistoryRegistry Undo { get; set; }
        [Import] internal IAsyncCompletionBroker Completion { get; set; }
        [Import] internal IVsEditorAdaptersFactoryService Adapters { get; set; }

        public void TextViewCreated(IWpfTextView view)
        {
            try { new SignatureSyncSession(view, this); }
            catch (Exception ex) { KCppAssistPackage.Log("signature sync attach failed: " + ex); }
        }
    }

    /// <summary>
    /// 1 つのエディターについて、関数の引数の括弧を追跡する。引数が変わって入力が落ち着いたら、相手側の同じ関数の引数を書き換える。
    /// 相手が見つからない、複数ある、書きかけのときは、何もしない。相手が開いていなければ開いて書き換え、作業中のファイルへ戻る。
    /// </summary>
    internal sealed class SignatureSyncSession
    {
        private sealed class Item
        {
            public ITrackingSpan Inner;      // 括弧の中身
            public string Class, Name;
            public string Text;              // 変える前の中身
            public bool HasBody;
            public FunctionScan.Sig Sig;     // 変える前の関数(相手を選ぶ手がかり。位置は古い)
            public bool Reported;            // 「見つからない」を、もう知らせた(待っている間、何度も出さない)
        }

        /// <summary>相手へ写した結果。Pending は、変える前の引数を残して、あとでもう一度試す。</summary>
        private enum Outcome { Done, Pending, GaveUp }

        /// <summary>写せなかったときに、入力がなくても試し直す回数と間隔。</summary>
        private const int MaxRetries = 6;
        private const int RetryMs = 600;
        private int retries;

        private readonly IWpfTextView view;
        private readonly SignatureSyncListener owner;
        private readonly DispatcherTimer timer;
        private readonly string path;
        private List<Item> baseline;
        private DateTime lastChange = DateTime.MinValue;
        private bool busy;

        public SignatureSyncSession(IWpfTextView view, SignatureSyncListener owner)
        {
            this.view = view;
            this.owner = owner;
            ITextDocument doc;
            if (owner.Documents.TryGetTextDocument(view.TextBuffer, out doc)) path = doc.FilePath;
            timer = new DispatcherTimer(DispatcherPriority.ApplicationIdle, view.VisualElement.Dispatcher);
            timer.Tick += OnTick;
            view.TextBuffer.Changed += OnChanged;
            view.Closed += OnClosed;
        }

        private void OnClosed(object sender, EventArgs e)
        {
            timer.Stop();
            timer.Tick -= OnTick;
            view.TextBuffer.Changed -= OnChanged;
            view.Closed -= OnClosed;
            baseline = null;
        }

        /// <summary>最後の入力から、相手へ写すまでの待ち(ミリ秒)。設定で変えられる。</summary>
        private static int Delay
        {
            get { var o = SyncService.Options; return o == null ? 0 : Math.Max(0, o.SyncDelayMs); }
        }

        private static bool IsAuto
        {
            get { var o = SyncService.Options; return o != null && o.SyncMode == SyncMode.Auto; }
        }

        private void Arm(int ms)
        {
            timer.Interval = TimeSpan.FromMilliseconds(Math.Max(1, ms));
            timer.Stop();
            timer.Start();
        }

        private void OnChanged(object sender, TextContentChangedEventArgs e)
        {
            try { OnChangedCore(e); }
            catch (Exception ex) { KCppAssistPackage.Log("sync OnChanged failed: " + ex.Message); }
        }

        private void OnChangedCore(TextContentChangedEventArgs e)
        {
            if (path == null || !IsAuto) return;
            // 相手の編集としてこちらに写された変更は、また相手へ戻さない
            if (e.EditTag is string && (string)e.EditTag == SyncService.EditTag) { baseline = Build(e.After); return; }
            // 名前の変更が、作業中でないファイルを書き換えた。引数は変わっていないので、ここでは追わない
            // (フォーカスのない窓でタイマーを回すと、フォーカスが戻るまで空回りする)
            if (e.EditTag is string && (string)e.EditTag == SymbolService.EditTag && !view.HasAggregateFocus) { baseline = null; return; }
            if (baseline == null) baseline = Build(e.Before);
            lastChange = DateTime.UtcNow;
            retries = 0;
            Arm(Delay);
        }

        /// <summary>いまの文字から、引数を追跡する関数の一覧を作る(クラスの中に本体のある関数は、相手がないので除く)。</summary>
        private List<Item> Build(ITextSnapshot snap)
        {
            var list = new List<Item>();
            try
            {
                foreach (var s in FunctionScan.Scan(snap.GetText()))
                {
                    if (s.HasBody && s.InClass) continue;
                    list.Add(new Item
                    {
                        Inner = snap.CreateTrackingSpan(s.Open + 1, s.Close - s.Open - 1, SpanTrackingMode.EdgeInclusive),
                        Class = s.Class,
                        Name = s.Name,
                        HasBody = s.HasBody,
                        Sig = s,
                        Text = snap.GetText(s.Open + 1, s.Close - s.Open - 1),
                    });
                }
            }
            catch (Exception ex) { KCppAssistPackage.Log("sync build failed: " + ex.Message); }
            return list;
        }

        private async void OnTick(object sender, EventArgs e)
        {
            timer.Stop();
            if (busy) { Arm(Delay); return; }       // 前の反映が終わっていなければ、終わってからもう一度
            busy = true;
            try { await TickAsync(); }
            catch (Exception ex) { KCppAssistPackage.Log("signature sync failed: " + ex); }
            finally { busy = false; }
        }

        private async Task TickAsync()
        {
            if (!IsAuto || baseline == null) { if (!IsAuto) baseline = null; return; }
            if (SyncService.IsBusy(view, null)) { Arm(Delay); return; }      // 補完リストが出ていても写す(相手は別のバッファー)

            ITextSnapshot snap = view.TextSnapshot;
            string text = snap.GetText();
            var sigs = FunctionScan.Scan(text);

            var changed = new List<KeyValuePair<Item, FunctionScan.Sig>>();
            foreach (Item b in baseline)
            {
                SnapshotSpan span = b.Inner.GetSpan(snap);
                // 同じ括弧の関数を探す。名前は比べない(名前と引数を続けて変えたとき、引数の変更を落とさないため)
                var cs = sigs.FirstOrDefault(s => s.Open == span.Start.Position - 1 && s.Close == span.End.Position && s.Class == b.Class);
                if (cs == null) continue;
                if (SignatureSync.Norm(span.GetText()) != SignatureSync.Norm(b.Text)) changed.Add(new KeyValuePair<Item, FunctionScan.Sig>(b, cs));
            }
            if (changed.Count == 0) { baseline = Build(snap); return; }

            var keep = new List<Item>();
            foreach (var c in changed.Take(3))
            {
                SnapshotSpan span = c.Key.Inner.GetSpan(snap);
                if (await SyncOneAsync(c.Key, c.Value, span.GetText()) == Outcome.Pending) keep.Add(c.Key);
            }
            // 写したのは snap の時点の引数。調べている間に打った分は、次の回に差分として写すので、baseline は snap で作る
            // (いまの文字で作ると、その分が「変わっていない」ことになり、相手へ写らない)
            var next = Build(snap);
            // 写せなかった関数は、変える前の引数と名前を残す。ここで捨てると、相手は古い引数のまま、二度と追いつかない
            // (書きかけの引数、名前の変更がまだ相手に届いていない、閉じたファイルの書き換えを待っている、など)
            foreach (Item k in keep)
            {
                SnapshotSpan ks = k.Inner.GetSpan(snap);
                Item n = next.FirstOrDefault(x => x.Sig.Open == ks.Start.Position - 1 && x.Sig.Close == ks.End.Position);
                if (n == null) continue;
                n.Text = k.Text;
                n.Sig = k.Sig;
                n.Reported = k.Reported;
            }
            baseline = next;
            // 入力が止まっても、名前の変更が相手に届くのを待って、少しの間だけ試し直す
            if (keep.Count > 0 && retries < MaxRetries) { retries++; Arm(Math.Max(Delay, RetryMs)); }
        }

        /// <summary>相手を開いたあとで、作業中のファイルをアクティブに戻す。</summary>
        private void ReturnToWork()
        {
            try
            {
                Microsoft.VisualStudio.Shell.Interop.IVsUIHierarchy hier; uint id; Microsoft.VisualStudio.Shell.Interop.IVsWindowFrame frame;
                VsShellUtilities.OpenDocument(ServiceProvider.GlobalProvider, path, Guid.Empty, out hier, out id, out frame);
                if (frame != null) frame.Show();
                // タブが戻っても、キー入力の行き先が戻らないことがある(Backspace が効かなくなる)
                if (!view.IsClosed) view.VisualElement.Focus();
                KCppAssistPackage.Log("sync: returned to " + Path.GetFileName(path));
            }
            catch (Exception ex) { KCppAssistPackage.Log("return to work failed: " + ex.Message); }
        }

        private async Task<Outcome> SyncOneAsync(Item b, FunctionScan.Sig cur, string curInner)
        {
            // 引数の途中に #if があるものは、枝の選び方ごとの型の並びで相手を探す(書き換えはしない)
            var oldKeys = SignatureSync.KeyVariants(b.Text);
            var newKeys = SignatureSync.KeyVariants(curInner);
            if (oldKeys.Count == 0 || newKeys.Count == 0) return Outcome.Pending;    // 書きかけ(打ち終わったら、変える前の引数から写す)
            bool editedHasIf = SignatureSync.HasDirectives(b.Text) || SignatureSync.HasDirectives(curInner);

            var opt = SyncService.Options;
            bool wantDef = !b.HasBody;                               // 宣言を変えたなら定義を、定義を変えたなら宣言を探す
            string root = IncludeService.RootFor(path);
            var skip = IncludeService.SkipDirs(opt);
            List<string> files = await Task.Run(() =>
            {
                if (!wantDef) IncludeService.Index.Refresh(root, skip, false);
                return SyncService.Candidates(path, b.Class, root, wantDef, opt);
            });
            await ThreadHelper.JoinableTaskFactory.SwitchToMainThreadAsync();

            string label = (b.Class == null ? "" : b.Class + "::") + cur.Name;
            Func<SyncService.Target, List<List<string>>> keysOf = t => SignatureSync.KeyVariants(t.Inner);
            // 相手は、いまの名前で探す。名前も変えていて、相手がまだ古い名前のまま(名前の変更が届く前)なら、古い名前でも探す
            FunctionScan.Sig lookup = cur;
            var targets = SyncService.FindTargets(files, wantDef, cur, owner.Adapters);
            var matches = SyncPlan.MatchesAny(targets, t => t.Score, keysOf, oldKeys);
            if (matches.Count == 0 && b.Sig.Name != cur.Name)
            {
                var byOld = SyncService.FindTargets(files, wantDef, b.Sig, owner.Adapters);
                var m2 = SyncPlan.MatchesAny(byOld, t => t.Score, keysOf, oldKeys);
                targets = targets.Concat(byOld).ToList();
                if (m2.Count > 0) { matches = m2; lookup = b.Sig; }
            }
            if (matches.Count == 0)
            {
                if (targets.Any(t => SyncPlan.SameKeysAny(keysOf(t), newKeys))) return Outcome.Done;       // もう合っている
                if (!b.Reported) IncludeService.Status(L.F("{0} の{1}が見つからないので、引数を写せませんでした", label, (wantDef ? L.T("定義") : L.T("宣言"))));
                b.Reported = true;
                return Outcome.Pending;
            }
            if (matches.Count > 1) { IncludeService.Status(L.F("{0} の{1}が複数あるので、引数を写せませんでした (Alt+S で選べます)", label, (wantDef ? L.T("定義") : L.T("宣言")))); return Outcome.GaveUp; }

            var t0 = matches[0];
            if (editedHasIf || SignatureSync.HasDirectives(t0.Inner))
            {
                IncludeService.Status(L.F("{0} の引数の途中に #if があるので、自動では書き換えません。{1} は手で合わせてください", label, Path.GetFileName(t0.File)));
                return Outcome.GaveUp;
            }
            var oldList = SignatureSync.SplitParams(b.Text);
            var newList = SignatureSync.SplitParams(curInner);
            ITextBuffer buf = t0.Buffer;
            bool opened = false;
            if (buf == null)
            {
                // 相手が開いていなければ、開いて書き換える(開くと相手がアクティブになるので、あとで作業中のファイルへ戻す)
                buf = SyncService.OpenForEdit(t0.File, owner.Adapters);
                opened = true;
                if (buf == null) { IncludeService.Status(L.F("{0} を開けませんでした。Alt+S で {1} の引数を写せます", Path.GetFileName(t0.File), label)); return Outcome.GaveUp; }
            }
            var cpList = SignatureSync.SplitParams(t0.Inner);
            if (cpList == null || buf.CurrentSnapshot.Length != t0.Text.Length)
            {
                // 閉じていたファイルを、ディスクから読んだ文字(エンコードの読み違いなど)と、エディターで開いた文字がずれた。
                // 開いたあとの文字で、相手を探し直す(以前は、ここで黙って止まっていた)
                var again = SyncPlan.MatchesAny(SyncService.FindTargets(new[] { t0.File }, wantDef, lookup, owner.Adapters), t => t.Score, keysOf, oldKeys);
                if (again.Count == 1 && SignatureSync.SplitParams(again[0].Inner) != null && again[0].Buffer != null && again[0].Buffer.CurrentSnapshot.Length == again[0].Text.Length)
                {
                    t0 = again[0];
                    buf = t0.Buffer;
                    cpList = SignatureSync.SplitParams(t0.Inner);
                }
                else
                {
                    if (opened) ReturnToWork();
                    IncludeService.Status(L.F("{0} の引数を {1} に写せませんでした。Alt+S で合わせられます", label, Path.GetFileName(t0.File)));
                    KCppAssistPackage.Log("sync: target text mismatch " + t0.File);
                    return Outcome.Pending;
                }
            }
            string newInner = SignatureSync.Rebuild(oldList, newList, cpList, !wantDef, t0.Inner);
            SyncService.Replace(buf, t0.Sig.Open + 1, t0.Sig.Close - t0.Sig.Open - 1, newInner, owner.Undo, L.T("K-Cpp: 引数を合わせる"), false);
            if (opened) ReturnToWork();
            int anchor = SyncPreview.NameStart(view.TextSnapshot, b.Inner.GetStartPoint(view.TextSnapshot).Position - 1);
            SyncPreview.Show(view, anchor, Path.GetFileName(t0.File), buf.CurrentSnapshot, t0.Sig.Open, newInner.Length, t0.Inner);
            string warn = "";
            var written = SignatureSync.SplitParams(newInner);
            if (!wantDef && written != null && SignatureSync.DefaultsOutOfOrder(written)) warn = L.T("(注意: 既定値のある引数のあとに、既定値のない引数があります)");
            IncludeService.Status(L.F("{0} の引数を {1} に写しました{2}", label, Path.GetFileName(t0.File), warn));
            return Outcome.Done;
        }
    }
}
