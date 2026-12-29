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
    /// 相手が見つからない、複数ある、書きかけのときは、何もしない。相手が開いていなければ、開かずにファイルの上で書き換えて保存する。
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
            public string Problem;           // 写せない理由(同じ名前の相手はあるのに、引数が合わないとき)
        }

        /// <summary>相手へ写した結果。Pending は、変える前の引数を残して、あとでもう一度試す。</summary>
        private enum Outcome { Done, Pending, GaveUp, Wait }

        /// <summary>閉じている相手は、入力がこの時間止まってから書く(1 文字ごとにファイルへ保存しないため)。Wait は、それを待っている。</summary>
        private const int ClosedIdleMs = 400;
        private bool StillTyping { get { return (DateTime.UtcNow - lastChange).TotalMilliseconds < ClosedIdleMs; } }

        /// <summary>写せなかったときに、入力がなくても試し直す回数と間隔。</summary>
        private const int MaxRetries = 6;
        private const int RetryMs = 600;
        private int retries;

        /// <summary>戻り値の型と、後ろの const を追跡する 1 つの関数。</summary>
        private sealed class ReturnItem
        {
            public ITrackingPoint Open;      // 「(」の位置
            public string Class;
            public string Type;              // 相手と合っていたときの型(SignatureSync ではなく ReturnSync.Key の形)。読めなければ null
            public bool IsConst;
            public int Tries;                // 相手が見つからずに試し直した回数
            public DateTime NextTry;
        }

        /// <summary>型の上にカーソルがある間は、入力がこの時間止まるまで写さない(「int」の途中の「in」を写さないため)。</summary>
        private const int ReturnIdleMs = 700;
        private List<ReturnItem> returns;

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
            returns = null;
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
            if (e.EditTag is string && (string)e.EditTag == SyncService.EditTag) { string t = e.After.GetText(); baseline = Build(e.After, t); returns = BuildReturns(e.After, t); return; }
            if (e.EditTag is string && (string)e.EditTag == SymbolService.EditTag) returns = null;
            // 名前の変更が、作業中でないファイルを書き換えた。引数は変わっていないので、ここでは追わない
            // (フォーカスのない窓でタイマーを回すと、フォーカスが戻るまで空回りする)
            if (e.EditTag is string && (string)e.EditTag == SymbolService.EditTag && !view.HasAggregateFocus) { baseline = null; return; }
            if (baseline == null || returns == null)
            {
                string t = e.Before.GetText();
                if (baseline == null) baseline = Build(e.Before, t);
                if (returns == null) returns = BuildReturns(e.Before, t);
            }
            lastChange = DateTime.UtcNow;
            retries = 0;
            Arm(Delay);
        }

        /// <summary>いまの文字から、引数を追跡する関数の一覧を作る(クラスの中に本体のある関数は、相手がないので除く)。</summary>
        private List<Item> Build(ITextSnapshot snap, string text = null)
        {
            var list = new List<Item>();
            try
            {
                foreach (var s in FunctionScan.Scan(text ?? snap.GetText()))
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
            try { await TickAsync(); await TickReturnsAsync(); }
            catch (Exception ex) { KCppAssistPackage.Log("signature sync failed: " + ex); }
            finally { busy = false; }
        }

        private async Task TickAsync()
        {
            if (!IsAuto || baseline == null) { if (!IsAuto) { baseline = null; returns = null; } return; }
            if (SyncService.IsBusy(view, null)) { Arm(Math.Max(Delay, 100)); return; }      // 補完リストが出ていても写す(相手は別のバッファー)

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
            if (changed.Count == 0) { baseline = Build(snap, text); return; }

            var keep = new List<Item>();
            bool waiting = false;
            foreach (var c in changed.Take(3))
            {
                SnapshotSpan span = c.Key.Inner.GetSpan(snap);
                Outcome r = await SyncOneAsync(c.Key, c.Value, span.GetText());
                if (r == Outcome.Pending || r == Outcome.Wait) keep.Add(c.Key);
                if (r == Outcome.Wait) waiting = true;
            }
            // 写したのは snap の時点の引数。調べている間に打った分は、次の回に差分として写すので、baseline は snap で作る
            // (いまの文字で作ると、その分が「変わっていない」ことになり、相手へ写らない)
            var next = Build(snap, text);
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
            if (waiting) Arm(ClosedIdleMs);
            else if (keep.Count > 0 && retries < MaxRetries) { retries++; Arm(Math.Max(Delay, RetryMs)); }
            // 試し直しても写せなかった。理由を小窓で知らせる(宣言がまだない関数は、左の印で分かるので出さない)
            else if (keep.Count > 0)
            {
                Item k = keep.FirstOrDefault(x => x.Problem != null);
                if (k != null) ShowProblem(k.Inner.GetStartPoint(view.TextSnapshot).Position - 1, k.Problem);
            }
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
                b.Problem = targets.Count == 0 ? null : L.F("{0} に写せません: 引数の合う{1}がありません (Alt+S で合わせられます)", Path.GetFileName(targets[0].File), wantDef ? L.T("定義") : L.T("宣言"));
                return Outcome.Pending;
            }
            if (matches.Count > 1) { IncludeService.Status(L.F("{0} の{1}が複数あるので、引数を写せませんでした (Alt+S で選べます)", label, (wantDef ? L.T("定義") : L.T("宣言")))); ShowProblem(cur.Open, ManyMessage(matches, wantDef)); return Outcome.GaveUp; }

            var t0 = matches[0];
            if (editedHasIf || SignatureSync.HasDirectives(t0.Inner))
            {
                ShowProblem(cur.Open, L.F("{0} の引数の途中に #if があるので、自動では書き換えません。{1} は手で合わせてください", label, Path.GetFileName(t0.File)));
                IncludeService.Status(L.F("{0} の引数の途中に #if があるので、自動では書き換えません。{1} は手で合わせてください", label, Path.GetFileName(t0.File)));
                return Outcome.GaveUp;
            }
            var oldList = SignatureSync.SplitParams(b.Text);
            var newList = SignatureSync.SplitParams(curInner);
            ITextBuffer buf = t0.Buffer;
            bool opened = false;
            string closedAfter = null;      // 閉じている相手を、開かずに書き換えたあとの文字
            string closedInner = null;
            if (buf == null)
            {
                if (StillTyping) return Outcome.Wait;
                var closedList = SignatureSync.SplitParams(t0.Inner);
                if (closedList != null)
                {
                    closedInner = SignatureSync.Rebuild(oldList, newList, closedList, !wantDef, t0.Inner);
                    if (closedInner == t0.Inner) return Outcome.Done;       // 引数の名前だけの変更など、相手の文字は変わらない(保存もしない)
                    closedAfter = await SyncService.WriteClosedAsync(t0, new List<Tuple<int, int, string>> { Tuple.Create(t0.Sig.Open + 1, t0.Sig.Close - t0.Sig.Open - 1, closedInner) });
                    if (view.IsClosed) return Outcome.Done;
                }
            }
            if (buf == null && closedAfter == null)
            {
                // 直接は書けなかったので、開いて書き換える(開くと相手がアクティブになるので、あとで作業中のファイルへ戻す)
                buf = SyncService.OpenForEdit(t0.File, owner.Adapters);
                opened = true;
                if (buf == null) { IncludeService.Status(L.F("{0} を開けませんでした。Alt+S で {1} の引数を写せます", Path.GetFileName(t0.File), label)); return Outcome.GaveUp; }
            }
            var cpList = SignatureSync.SplitParams(t0.Inner);
            if (closedAfter == null && (cpList == null || buf.CurrentSnapshot.Length != t0.Text.Length))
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
            string newInner = closedInner != null && closedAfter != null ? closedInner : SignatureSync.Rebuild(oldList, newList, cpList, !wantDef, t0.Inner);
            if (closedAfter == null && newInner != t0.Inner) SyncService.Replace(buf, t0.Sig.Open + 1, t0.Sig.Close - t0.Sig.Open - 1, newInner, owner.Undo, L.T("K-Cpp: 引数を合わせる"), false);
            if (opened) ReturnToWork();
            int anchor = SyncPreview.NameStart(view.TextSnapshot, b.Inner.GetStartPoint(view.TextSnapshot).Position - 1);
            SyncPreview.Show(view, anchor, Path.GetFileName(t0.File), closedAfter == null ? buf.CurrentSnapshot : null, t0.Sig.Open, newInner.Length, t0.Inner);
            var diff = SyncService.Diff(t0.Inner, newInner);
            if (diff.Count > 0)
                SyncPeek.ShowTarget(view, HeadStart(b.Inner.GetStartPoint(view.TextSnapshot).Position - 1), t0.File, closedAfter ?? buf.CurrentSnapshot.GetText(), t0.Sig.Open, t0.Sig.Open + 1 + diff[0].Item1, diff[0].Item3.Length);
            string warn = "";
            var written = SignatureSync.SplitParams(newInner);
            if (!wantDef && written != null && SignatureSync.DefaultsOutOfOrder(written)) warn = L.T("(注意: 既定値のある引数のあとに、既定値のない引数があります)");
            IncludeService.Status(L.F("{0} の引数を {1} に写しました{2}", label, Path.GetFileName(t0.File), warn));
            return Outcome.Done;
        }

        private static string ManyMessage(List<SyncService.Target> matches, bool wantDef)
        {
            return L.F("{0} に写せません: {1}が {2} つあります", Path.GetFileName(matches[0].File), wantDef ? L.T("定義") : L.T("宣言"), matches.Count);
        }

        private void ShowProblem(int open, string message)
        {
            if (!view.IsClosed) SyncPeek.ShowProblem(view, HeadStart(open), message);
        }

        /// <summary>「(」が open にある関数の頭(戻り値の型の先頭。なければ名前)の位置。小窓を、その行の上に出す。</summary>
        private int HeadStart(int open)
        {
            string text = view.TextSnapshot.GetText();
            var s = FunctionScan.Scan(text).FirstOrDefault(x => x.Open == open);
            if (s == null) return Math.Max(0, open);
            var info = ReturnSync.Read(text, s);
            return info == null || info.Trailing ? s.NameStart : info.Start;
        }

        // ---- 戻り値の型と const ----

        private static string TypeKey(string text, FunctionScan.Sig s)
        {
            var info = ReturnSync.Read(text, s);
            return info == null ? null : ReturnSync.Key(info.Type, s);
        }

        private static ReturnItem NewReturn(ITextSnapshot snap, string text, FunctionScan.Sig s)
        {
            return new ReturnItem { Open = snap.CreateTrackingPoint(s.Open, PointTrackingMode.Positive), Class = s.Class, Type = TypeKey(text, s), IsConst = s.IsConst };
        }

        private List<ReturnItem> BuildReturns(ITextSnapshot snap, string text)
        {
            try { return FunctionScan.Scan(text).Where(s => !(s.HasBody && s.InClass)).Select(s => NewReturn(snap, text, s)).ToList(); }
            catch (Exception ex) { KCppAssistPackage.Log("return build failed: " + ex.Message); return new List<ReturnItem>(); }
        }

        /// <summary>
        /// 戻り値の型か const が変わった関数を、相手へ写す。型を消して打ち直す間は、関数として読めなくなる。
        /// その間も変える前の型を残しておき、読めるようになってから比べる。
        /// </summary>
        private async Task TickReturnsAsync()
        {
            var list = returns;
            if (!IsAuto || list == null) return;
            if (SyncService.IsBusy(view, null)) { Arm(Math.Max(Delay, 100)); return; }
            ITextSnapshot snap = view.TextSnapshot;
            string text = snap.GetText();
            var sigs = FunctionScan.Scan(text).Where(s => !(s.HasBody && s.InClass)).ToList();
            var byOpen = new Dictionary<int, FunctionScan.Sig>();
            foreach (var s in sigs) byOpen[s.Open] = s;

            int caret = view.Caret.Position.BufferPosition.Position;
            bool idle = (DateTime.UtcNow - lastChange).TotalMilliseconds >= ReturnIdleMs;
            bool completing = false;
            try { completing = owner.Completion.IsCompletionActive(view); } catch (Exception swallowed) { Safe.Ignore(swallowed); }

            int wait = 0;
            var known = new HashSet<int>();
            foreach (ReturnItem r in list.ToList())
            {
                int open = r.Open.GetPosition(snap);
                FunctionScan.Sig cur;
                if (open >= snap.Length || snap[open] != '(' || !known.Add(open)) { list.Remove(r); continue; }
                if (!byOpen.TryGetValue(open, out cur)) continue;                                   // 型を打ち直している途中
                if (cur.Class != r.Class) { list.Remove(r); known.Remove(open); continue; }
                var info = ReturnSync.Read(text, cur);
                string key = info == null ? null : ReturnSync.Key(info.Type, cur);
                bool typeChanged = r.Type != null && key != null && key != r.Type;
                bool constChanged = cur.Class != null && cur.IsConst != r.IsConst;
                if (r.Type == null && key != null) r.Type = key;                                    // 初めて読めた(新しく書いた関数)
                if (!typeChanged && !constChanged) continue;
                if (typeChanged && (completing || !idle && caret >= info.Start && caret <= info.Start + info.Length)) { wait = 100; continue; }
                if (r.Tries > 0 && DateTime.UtcNow < r.NextTry) { wait = Math.Max(wait, 200); continue; }

                switch (await SyncReturnAsync(text, cur, r.IsConst, constChanged))
                {
                    case Outcome.Wait:
                        wait = Math.Max(wait, ClosedIdleMs);
                        continue;
                    case Outcome.Pending:
                        if (++r.Tries <= MaxRetries) { r.NextTry = DateTime.UtcNow.AddMilliseconds(RetryMs); wait = Math.Max(wait, RetryMs); continue; }
                        break;
                }
                r.Type = key ?? r.Type;
                r.IsConst = cur.IsConst;
                r.Tries = 0;
                if (view.IsClosed) return;
            }
            if (!ReferenceEquals(returns, list)) return;        // 待っている間に作り直された
            foreach (var s in sigs) if (!known.Contains(s.Open)) list.Add(NewReturn(snap, text, s));
            if (view.TextSnapshot != snap) wait = Math.Max(wait, 100);      // 待っている間に打たれた分
            if (wait > 0 && !timer.IsEnabled) Arm(wait);
        }

        private async Task<Outcome> SyncReturnAsync(string text, FunctionScan.Sig cur, bool oldConst, bool constChanged)
        {
            var keys = SignatureSync.KeyVariants(cur.Inner(text));
            if (keys.Count == 0) return Outcome.Pending;
            var opt = SyncService.Options;
            bool wantDef = !cur.HasBody;
            string root = IncludeService.RootFor(path);
            var skip = IncludeService.SkipDirs(opt);
            List<string> files = await Task.Run(() =>
            {
                if (!wantDef) IncludeService.Index.Refresh(root, skip, false);
                return SyncService.Candidates(path, cur.Class, root, wantDef, opt);
            });
            await ThreadHelper.JoinableTaskFactory.SwitchToMainThreadAsync();
            if (view.IsClosed) return Outcome.GaveUp;

            // 相手の const は、まだ変える前のまま。変える前の const で探し、なければ今の const で探す
            Func<IEnumerable<string>, bool, List<SyncService.Target>> find = (fs, isConst) =>
            {
                var look = new FunctionScan.Sig { Name = cur.Name, Class = cur.Class, IsConst = isConst, HasBody = cur.HasBody, InClass = cur.InClass };
                look.Chain.AddRange(cur.Chain);
                return SyncPlan.MatchesAny(SyncService.FindTargets(fs, wantDef, look, owner.Adapters), t => t.Score, t => SignatureSync.KeyVariants(t.Inner), keys);
            };
            bool targetConst = oldConst;
            var matches = find(files, oldConst);
            if (constChanged)
            {
                var other = find(files, cur.IsConst);
                if (matches.Count == 0) { matches = other; targetConst = cur.IsConst; }
                else if (other.Count > 0) return Outcome.GaveUp;         // F() と F() const の両方がある。どちらの相手か決められない
            }
            if (matches.Count == 0) return Outcome.Pending;
            if (matches.Count > 1) { ShowProblem(cur.Open, ManyMessage(matches, wantDef)); return Outcome.GaveUp; }

            var t0 = matches[0];
            var edits = SyncService.HeadEdits(text, cur, t0);
            if (edits.Count == 0) return Outcome.Done;
            string closedAfter = null;
            if (t0.Buffer == null)
            {
                if (StillTyping) return Outcome.Wait;
                closedAfter = await SyncService.WriteClosedAsync(t0, edits);
                if (view.IsClosed) return Outcome.Done;
            }
            if (t0.Buffer == null && closedAfter == null)
            {
                bool ok = SyncService.OpenForEdit(t0.File, owner.Adapters) != null;
                var again = ok ? find(new[] { t0.File }, targetConst) : new List<SyncService.Target>();
                if (again.Count != 1 || again[0].Buffer == null)
                {
                    ReturnToWork();
                    ShowProblem(cur.Open, L.F("{0} を開けないので、戻り値の型を写せませんでした", Path.GetFileName(t0.File)));
                    return Outcome.GaveUp;
                }
                t0 = again[0];
                edits = SyncService.HeadEdits(text, cur, t0);
                if (edits.Count > 0) SyncService.ApplyHead(t0, edits, owner.Undo);
                ReturnToWork();
            }
            else if (closedAfter == null) SyncService.ApplyHead(t0, edits, owner.Undo);
            if (edits.Count > 0) SyncService.PeekHead(view, HeadStart(cur.Open), t0, edits, closedAfter);
            IncludeService.Status(L.F("{0} の戻り値と const を {1} に写しました", (cur.Class == null ? "" : cur.Class + "::") + cur.Name, Path.GetFileName(t0.File)));
            return Outcome.Done;
        }
    }
}
