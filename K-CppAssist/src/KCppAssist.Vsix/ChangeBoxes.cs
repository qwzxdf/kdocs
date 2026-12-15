using System;
using System.Collections.Generic;
using System.Linq;
using System.Windows.Threading;
using Microsoft.VisualStudio.Shell;
using Microsoft.VisualStudio.Text;

namespace KCppAssist
{
    /// <summary>
    /// ほかの場所を書き換えたとき(宣言や定義を足した、#include を足した、関数を移した、など)、足した・変えた文字を、青い点線の枠で囲む。
    /// 枠は、名前の変更の「一緒に変わる場所」と同じ見た目(RenameMarks の点線)。しばらくして(約 8 秒)消える。
    /// 書き換えたファイルがいまのタブでなくても、そのファイルのバッファーに付くので、あとでそのタブを開いても見える(消えるまでの間だけ)。
    /// </summary>
    internal static class ChangeBoxes
    {
        private const int ShowMs = 8000;
        private static object current;               // いま出している枠の持ち主(新しい書き換えが来たら、前の枠は消す)
        private static DispatcherTimer timer;

        /// <summary>edits(適用前のスナップショットの位置)を適用したあとの、書き換えた文字の範囲(適用後の位置と長さ)。</summary>
        public static List<Tuple<int, int>> Resulting(List<Tuple<int, int, string>> edits)
        {
            var list = new List<Tuple<int, int>>();
            int delta = 0;
            foreach (var e in edits.OrderBy(x => x.Item1))
            {
                if (!string.IsNullOrEmpty(e.Item3)) list.Add(Tuple.Create(e.Item1 + delta, e.Item3.Length));
                delta += (e.Item3 ?? "").Length - e.Item2;
            }
            return list;
        }

        /// <summary>適用後の buffer で、spans(位置, 長さ)を枠で囲む。前後の空白と改行は、枠から外す。</summary>
        public static void Mark(ITextBuffer buffer, IEnumerable<Tuple<int, int>> spans)
        {
            try
            {
                ThreadHelper.ThrowIfNotOnUIThread();
                var o = SyncService.Options;
                if (o == null || !o.ShowSyncPreview || buffer == null) return;
                ITextSnapshot snap = buffer.CurrentSnapshot;
                var refs = new List<KeyValuePair<ITextBuffer, ITrackingSpan>>();
                foreach (var sp in spans)
                {
                    int s = Math.Max(0, Math.Min(sp.Item1, snap.Length));
                    int e = Math.Max(s, Math.Min(sp.Item1 + sp.Item2, snap.Length));
                    while (s < e && char.IsWhiteSpace(snap[s])) s++;
                    while (e > s && char.IsWhiteSpace(snap[e - 1])) e--;
                    if (e <= s) continue;
                    refs.Add(new KeyValuePair<ITextBuffer, ITrackingSpan>(buffer, snap.CreateTrackingSpan(s, e - s, SpanTrackingMode.EdgeExclusive)));
                }
                if (refs.Count == 0) return;
                Clear();
                var owner = new object();
                current = owner;
                RenameMarks.Set(owner, null, null, refs);
                timer = new DispatcherTimer { Interval = TimeSpan.FromMilliseconds(ShowMs) };
                timer.Tick += (sender, ev) =>
                {
                    ((DispatcherTimer)sender).Stop();
                    if (current == owner) Clear();
                };
                timer.Start();
            }
            catch (Exception ex) { KCppAssistPackage.Log("change box failed: " + ex.Message); }
        }

        /// <summary>position に text を挿入したあと(Insert 用)。</summary>
        public static void MarkInsert(ITextBuffer buffer, int position, string text)
        {
            if (string.IsNullOrEmpty(text)) return;
            Mark(buffer, new[] { Tuple.Create(position, text.Length) });
        }

        public static void Clear()
        {
            if (timer != null) { timer.Stop(); timer = null; }
            object old = current;
            current = null;
            if (old != null) RenameMarks.Clear(old);
        }
    }
}
