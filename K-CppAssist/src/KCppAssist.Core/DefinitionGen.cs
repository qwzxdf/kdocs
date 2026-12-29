using System;
using System.Collections.Generic;
using System.Linq;
using System.Text;
using System.Text.RegularExpressions;

namespace KCppAssist
{
    /// <summary>
    /// ヘッダーの宣言から cpp の定義の雛形を作り、cpp の定義からヘッダーのクラスに足す宣言を作る。VS に依存しない。
    /// 文字の編集(位置と文字)だけを返す。ファイルを開く・書くのは呼び出し側。
    /// </summary>
    internal static class DefinitionGen
    {
        public sealed class Edit
        {
            public int Position;
            public string Text;
        }

        private static readonly Regex CommentRx = new Regex(@"/\*.*?\*/|//[^\r\n]*", RegexOptions.Singleline | RegexOptions.Compiled);
        private static readonly Regex AttrRx = new Regex(@"\[\[[^\]]*\]\]", RegexOptions.Compiled);
        private static readonly Regex AccessRx = new Regex(@"^\s*(?:public|protected|private)\s*:(?!:)", RegexOptions.Compiled);
        private static readonly Regex ExportRx = new Regex(@"\b(?:[A-Z][A-Z0-9_]*_API|[A-Z][A-Z0-9_]*EXPORT[A-Z0-9_]*)\b|__declspec\s*\([^)]*\)", RegexOptions.Compiled);
        private static readonly Regex DeclOnlyWords = new Regex(@"\b(?:virtual|static|explicit|inline|__cdecl|_Use_decl_annotations_)\b", RegexOptions.Compiled);
        private static readonly Regex Refuse = new Regex(@"\b(?:friend|constexpr|consteval|template|typedef|using)\b", RegexOptions.Compiled);

        private static string Clean(string s)
        {
            s = CommentRx.Replace(s, " ");
            return Regex.Replace(s, @"\s+", " ").Trim();
        }

        // ---- 宣言 → 定義 ----

        /// <summary>
        /// ヘッダーの宣言 decl(headerText の中)の、cpp の定義の雛形を足す編集を返す。作れないときは null で、理由を why に入れる。
        /// 置き場所は、同じクラスの前の宣言の定義の直後。なければ同じクラスの最後の定義の直後、それもなければ同じ namespace の定義の直後、最後は末尾。
        /// </summary>
        public static Edit PlanDefinition(string headerText, FunctionScan.Sig decl, string cppText, string eol, out string why, bool indented = false)
        {
            why = null;
            if (decl.HasBody) { why = L.T("本体のある関数です"); return null; }
            string inner = decl.Inner(headerText);
            if (SignatureSync.HasDirectives(inner)) { why = L.T("引数の途中に #if があるので、雛形を作れません"); return null; }
            var ps = SignatureSync.SplitParams(inner);
            if (ps == null) { why = L.T("引数を読めませんでした (書きかけかもしれません)"); return null; }

            // 戻り値の型
            // コメントは、Mask で空白にした文字から読む(長い /** ... */ の途中から切り出しても、中身が残らない)
            string before = CppText.Mask(headerText).Substring(decl.PrefixStart, Math.Max(0, decl.NameStart - decl.PrefixStart));
            while (AccessRx.IsMatch(before)) before = AccessRx.Replace(before, "", 1);
            if (Refuse.IsMatch(before)) { why = L.T("friend・constexpr・template の関数は、雛形を作りません"); return null; }
            // クラスに属さない static の関数は、そのファイルの中だけの関数。cpp に定義を置くと、ヘッダーを include したほかの cpp から見えない
            if (decl.Class == null && Regex.IsMatch(before, @"\bstatic\b")) { why = L.T("static の関数 (クラスに属さないもの) は、cpp に定義を作りません。static を外すか、inline にしてヘッダーに置いてください"); return null; }
            before = AttrRx.Replace(before, " ");
            before = ExportRx.Replace(before, " ");
            before = DeclOnlyWords.Replace(before, " ");
            string ret = Regex.Replace(before, @"\s+", " ").Trim();
            bool ctor = decl.Class != null && (decl.Name == decl.Class || decl.Name == "~" + decl.Class);     // 戻り値の型がないもの
            if (ret.Length == 0 && !ctor) { why = L.T("戻り値の型を読めませんでした"); return null; }

            // 引数(既定値と SAL 注釈は除く)
            var cleaned = new List<string>();
            foreach (string p in ps)
            {
                string def;
                string core = SignatureSync.StripDefault(SignatureSync.StripComments(p), out def);
                cleaned.Add(Regex.Replace(core, @"\s+", " ").Trim());
            }

            // ')' のあと(const・noexcept・-> T)。override・final は定義に書かない
            string tail = Clean(headerText.Substring(decl.Close + 1, Math.Max(0, decl.End - decl.Close - 1)));
            if (Regex.IsMatch(tail, @"=\s*(?:0|default|delete)\b")) { why = L.T("純粋仮想・= default・= delete の関数は、定義を作りません"); return null; }
            tail = Regex.Replace(tail, @"\b(?:override|final)\b", " ");
            tail = Regex.Replace(tail, @"\s+", " ").Trim();

            // 置き場所と、名前の修飾
            var cppSigs = FunctionScan.ScanWithDestructors(cppText).Where(s => s.HasBody && !s.InClass).ToList();
            var headerSigs = FunctionScan.ScanWithDestructors(headerText);
            FunctionScan.Sig anchor = null;

            // ヘッダーの宣言の順に合わせる。同じクラス(か同じ namespace)で、この宣言より前の宣言の定義(近い順)の後ろ。
            // 前に定義がなければ、後ろの宣言の定義(近い順)の前
            var siblings = headerSigs.Where(s => !s.HasBody && s.InClass == decl.InClass && s.Chain.SequenceEqual(decl.Chain)).ToList();
            Func<FunctionScan.Sig, FunctionScan.Sig> definitionOf = sib =>
            {
                var sk = SignatureSync.KeyVariants(sib.Inner(headerText));
                return cppSigs.Where(d => SyncPlan.Counterpart(d, sib, true) > 0 && SyncPlan.SameKeysAny(SignatureSync.KeyVariants(d.Inner(cppText)), sk)).OrderByDescending(d => SyncPlan.Counterpart(d, sib, true)).FirstOrDefault();
            };
            FunctionScan.Sig next = null;
            foreach (var sib in siblings.Where(s => s.Open < decl.Open).OrderByDescending(s => s.Open))
                if ((anchor = definitionOf(sib)) != null) break;
            // operator と「= default」のデストラクターは上の一覧にないので、別に見る。前の定義より、ヘッダーで後ろ(この宣言より前)にあれば、そちらの後ろに置く
            int afterSpecial = AfterSpecialMembers(headerText, decl, cppText, anchor);
            if (anchor == null && afterSpecial < 0)
                foreach (var sib in siblings.Where(s => s.Open > decl.Open).OrderBy(s => s.Open))
                    if ((next = definitionOf(sib)) != null) break;
            if (anchor == null && next != null) anchor = next;
            if (anchor == null)
                anchor = cppSigs.Where(d => d.Class == decl.Class && SyncPlan.ChainScore(d.Chain, decl.Chain) > 0).OrderByDescending(d => d.End).FirstOrDefault();
            if (anchor == null)
                anchor = cppSigs.Where(d => d.Enclosing > 0 && d.Enclosing <= decl.Chain.Count && d.Chain.Take(d.Enclosing).SequenceEqual(decl.Chain.Take(d.Enclosing))).OrderByDescending(d => d.End).FirstOrDefault();

            // anchor が namespace の中にあれば、その分は修飾しない
            int skip = anchor != null && anchor.Enclosing > 0 && anchor.Enclosing <= decl.Chain.Count && anchor.Chain.Take(anchor.Enclosing).SequenceEqual(decl.Chain.Take(anchor.Enclosing)) ? anchor.Enclosing : 0;

            // 置き場所の定義がない(新しい cpp で、namespace の枠だけある)ときは、同じ namespace の枠の中の末尾に置く。
            // 枠の外の末尾に「Prest::Foo::Foo()」と書くより、枠の中に「Foo::Foo()」と書くほうが、ふつうの書き方
            Scopes.Scope nsBox = null;
            string newNs = null;
            if (anchor == null)
            {
                int ownClasses = decl.Class != null ? 1 : 0;
                int nsCount = decl.Chain.Count - ownClasses;
                nsBox = Scopes.Parse(cppText)
                    .Where(s => !s.IsClass && s.Name != null)
                    .Where(s => { var c = s.Chain(); return c.Count > 0 && c.Count <= nsCount && c.SequenceEqual(decl.Chain.Take(c.Count)); })
                    .OrderByDescending(s => s.Chain().Count).ThenByDescending(s => s.Open)
                    .FirstOrDefault();
                if (nsBox != null) skip = nsBox.Chain().Count;
                // cpp に namespace の枠がなければ、末尾に枠を作って、その中に書く(「Prest::Foo::Bar()」と修飾して書かない)
                else if (nsCount > 0) { skip = nsCount; newNs = string.Join("::", decl.Chain.Take(nsCount)); }
            }
            var quals = decl.Chain.Skip(skip).ToList();
            string name = (quals.Count > 0 ? string.Join("::", quals) + "::" : "") + decl.Name;

            // 戻り値の型が、クラスの中で定義した型(enum class State など)なら、クラス名で修飾する。
            // 定義の戻り値はクラスの外で読まれるので、「State Player::GetState()」は通らない(引数と後置の戻り値は、クラスの中で読まれる)
            if (decl.Class != null && quals.Count > 0)
            {
                string prefix = string.Join("::", quals) + "::";
                foreach (string nested in NestedTypes(headerText, decl))
                    ret = Regex.Replace(ret, @"(?<![\w:])" + Regex.Escape(nested) + @"\b(?!\s*::)", prefix + nested);
            }

            var sb = new StringBuilder();
            if (ret.Length > 0) sb.Append(ret).Append(' ');
            sb.Append(name).Append('(').Append(string.Join(", ", cleaned)).Append(')');
            if (tail.Length > 0) sb.Append(' ').Append(tail);
            sb.Append(eol).Append('{').Append(eol);
            if (!ctor) sb.Append(ReturnLine(ret, eol, CppText.IndentUnit(cppText, headerText)));
            sb.Append('}');

            // 字下げは、隣に置く定義の行に合わせる。隣がなければ、ヘッダーのクラス(自由関数は宣言)の行に合わせる
            string indent = !indented ? "" : anchor != null ? LineIndent(cppText, anchor.NameStart)
                : nsBox != null || newNs != null ? HeaderIndent(headerText, decl) : "";
            string stub = string.Join(eol, sb.ToString().Split(new[] { eol }, StringSplitOptions.None).Select(l => l.Length == 0 ? l : indent + l));

            if (afterSpecial >= 0)
                return new Edit { Position = afterSpecial, Text = eol + eol + stub };
            if (next != null)
                return new Edit { Position = DefinitionStart(cppText, next), Text = stub + eol + eol };
            if (anchor != null)
                return new Edit { Position = anchor.End + 1, Text = eol + eol + stub };
            if (nsBox != null)
            {
                // 枠の中の最後の中身(なければ「{」)の後ろ。空の枠なら「{」と「}」の間に、空行で挟んで置く
                string cm = CppText.Mask(cppText);
                int last = nsBox.Close - 1;
                while (last > nsBox.Open && char.IsWhiteSpace(cm[last])) last--;
                if (last == nsBox.Open)
                {
                    // 「{」と「}」の間の改行を数えて、前後に空行が 1 行ずつ残る位置に、挿入だけで入れる
                    var nls = new List<int>();
                    for (int i = nsBox.Open + 1; i < nsBox.Close; i++) if (cppText[i] == '\n') nls.Add(i);
                    if (nls.Count >= 3) return new Edit { Position = nls[1] + 1, Text = stub + eol };
                    if (nls.Count == 2) return new Edit { Position = nls[1] + 1, Text = stub + eol + eol };
                    if (nls.Count == 1) return new Edit { Position = nls[0] + 1, Text = eol + stub + eol + eol };
                    return new Edit { Position = nsBox.Open + 1, Text = eol + eol + stub + eol + eol };
                }
                return new Edit { Position = last + 1, Text = eol + eol + stub };
            }
            bool endsWithNewline = cppText.EndsWith("\n");
            if (newNs != null)
                return new Edit { Position = cppText.Length, Text = (cppText.Length == 0 ? "" : (endsWithNewline ? eol : eol + eol)) + "namespace " + newNs + " {" + eol + eol + stub + eol + eol + "}  // namespace " + newNs + eol };
            return new Edit { Position = cppText.Length, Text = (cppText.Length == 0 ? "" : (endsWithNewline ? eol : eol + eol)) + stub + eol };
        }

        private static string LineIndent(string text, int pos)
        {
            int start = pos <= 0 ? 0 : text.LastIndexOf('\n', Math.Min(pos, text.Length) - 1) + 1;
            int i = start;
            while (i < text.Length && (text[i] == ' ' || text[i] == '\t')) i++;
            return text.Substring(start, i - start);
        }

        private static string HeaderIndent(string header, FunctionScan.Sig decl)
        {
            if (decl.Class != null)
            {
                var cls = Scopes.Parse(header).Where(s => s.IsClass && s.Name == decl.Class && s.Open < decl.Open && decl.Open < s.Close)
                    .OrderByDescending(s => s.Open).FirstOrDefault();
                if (cls != null) return LineIndent(header, cls.Open);
            }
            return LineIndent(header, decl.NameStart);
        }

        /// <summary>定義の頭の行の位置。直前のコメント・template・戻り値の型だけの行も含める。</summary>
        private static int DefinitionStart(string text, FunctionScan.Sig def)
        {
            int start = text.LastIndexOf('\n', def.NameStart) + 1;
            while (start > 1)
            {
                int prev = text.LastIndexOf('\n', start - 2) + 1;
                string line = text.Substring(prev, start - prev).Trim();
                bool comment = line.StartsWith("//") || line.StartsWith("/*") || line.StartsWith("*");
                if (line.Length == 0 || line.StartsWith("#") || (!comment && (line.EndsWith("{") || line.EndsWith("}") || line.EndsWith(";")))) break;
                start = prev;
            }
            return start;
        }

        /// <summary>
        /// decl より前にあるデストラクター・operator のうち、cpp に定義があるものの終わり(の後ろ)の位置。
        /// after(これより前に選んだ定義)より後ろにあるものがなければ -1。
        /// </summary>
        private static int AfterSpecialMembers(string header, FunctionScan.Sig decl, string cpp, FunctionScan.Sig after)
        {
            if (decl.Class == null) return -1;
            var cls = Scopes.Parse(header).Where(s => s.IsClass && s.Name == decl.Class && s.Open < decl.Open && decl.Open < s.Close)
                .OrderByDescending(s => s.Open).FirstOrDefault();
            if (cls == null) return -1;
            string h = CppText.Mask(header), c = CppText.Mask(cpp);
            string head = h.Substring(cls.Open, decl.Open - cls.Open);
            int best = -1;
            string name = Regex.Escape(decl.Class);
            foreach (Match x in Regex.Matches(c, @"\b" + name + @"\s*::\s*(~\s*" + name + @"|operator\s*[^\s(]+)\s*\("))
            {
                string member = Regex.Replace(x.Groups[1].Value, @"\s+", "");
                string pattern = member[0] == '~' ? @"~\s*" + name + @"\s*\(" : Regex.Escape("operator") + @"\s*" + Regex.Escape(member.Substring(8)) + @"\s*\(";
                if (!Regex.IsMatch(head, pattern)) continue;
                int end = DefinitionEnd(c, x.Index + x.Length - 1);
                if (end > best) best = end;
            }
            return best >= 0 && (after == null || best > after.End + 1) ? best : -1;
        }

        /// <summary>引数の「(」から、定義の終わり(「}」か「= default;」の「;」)の後ろの位置。なければ -1。</summary>
        private static int DefinitionEnd(string mask, int open)
        {
            int close = FunctionScan.MatchClose(mask, open, '(', ')');
            if (close < 0) return -1;
            for (int i = close + 1; i < mask.Length; i++)
            {
                if (mask[i] == ';') return i + 1;
                if (mask[i] == '{')
                {
                    int e = FunctionScan.MatchClose(mask, i, '{', '}');
                    return e < 0 ? -1 : e + 1;
                }
            }
            return -1;
        }

        private static readonly Regex NestedHead = new Regex(@"(?<!\bfriend\s{1,8})\b(?:enum(?:\s+(?:class|struct))?|class|struct|union)\s+(?:[A-Z][A-Z0-9_]*_API\s+)?([A-Za-z_]\w*)", RegexOptions.Compiled);
        private static readonly Regex NestedUsing = new Regex(@"\busing\s+([A-Za-z_]\w*)\s*=", RegexOptions.Compiled);
        private static readonly Regex NestedTypedef = new Regex(@"\btypedef\b[^;]*?\b([A-Za-z_]\w*)\s*;", RegexOptions.Compiled);

        /// <summary>decl が属するクラスの本体の直下で定義している型の名前(入れ子の class / struct / enum、using、typedef)。</summary>
        public static List<string> NestedTypes(string text, FunctionScan.Sig decl)
        {
            var list = new List<string>();
            if (decl.Class == null) return list;
            string m = CppText.Mask(text);
            var cls = Scopes.Parse(text).Where(s => s.IsClass && s.Name == decl.Class && s.Open < decl.Open && decl.Open < s.Close)
                .OrderByDescending(s => s.Open).FirstOrDefault();
            if (cls == null) return list;
            string d0 = ClassPlace.Depth0(m, cls.Open, cls.Close);
            foreach (Match x in NestedHead.Matches(d0)) if (!list.Contains(x.Groups[1].Value)) list.Add(x.Groups[1].Value);
            foreach (Match x in NestedUsing.Matches(d0)) if (!list.Contains(x.Groups[1].Value)) list.Add(x.Groups[1].Value);
            foreach (Match x in NestedTypedef.Matches(d0)) if (!list.Contains(x.Groups[1].Value)) list.Add(x.Groups[1].Value);
            list.Remove(decl.Class);
            return list;
        }

        /// <summary>戻り値の型に合わせた、仮の return 文(void・参照・auto は何も書かない)。</summary>
        private static string ReturnLine(string ret, string eol, string unit = "  ")
        {
            string r = Regex.Replace(ret, @"\b(?:const|volatile|__cdecl|__stdcall|__fastcall|__vectorcall|XM_CALLCONV)\b", " ");
            r = Regex.Replace(r, @"\s+", " ").Trim();
            if (r == "void" || r.Length == 0 || r.Contains("&") || r == "auto" || r.StartsWith("decltype")) return "";
            if (r.EndsWith("*") || Regex.IsMatch(r, @"\b(?:unique_ptr|shared_ptr|weak_ptr|optional|function)\b")) return unit + "return " + (r.EndsWith("*") ? "nullptr" : "{}") + ";" + eol;
            if (r == "bool") return unit + "return false;" + eol;
            if (Regex.IsMatch(r, @"^(?:unsigned |signed )?(?:int|long|short|char|long long|size_t|float|double|u?int(?:8|16|32|64)_t|[A-Z][A-Z0-9_]*)$")) return unit + "return 0;" + eol;
            return unit + "return {};" + eol;
        }

        // ---- 定義 → 宣言 ----

        /// <summary>
        /// cpp の定義 def(cppText の中)の、ヘッダーのクラスに足す宣言 1 行(「型 名前(引数) const;」)を返す。
        /// クラスのメンバー関数の定義でなければ null で、理由を why に入れる。
        /// </summary>
        public static string DeclarationFor(string cppText, FunctionScan.Sig def, out string why)
        {
            why = null;
            if (!def.HasBody) { why = L.T("本体のない関数です"); return null; }
            if (def.InClass) { why = L.T("クラスの中に書いた関数です"); return null; }
            if (def.Class == null || def.Chain.Count <= def.Enclosing) { why = L.T("Class::Func の形の定義ではありません"); return null; }
            string inner = def.Inner(cppText);
            if (SignatureSync.HasDirectives(inner)) { why = L.T("引数の途中に #if があるので、宣言を作れません"); return null; }
            var ps = SignatureSync.SplitParams(inner);
            if (ps == null) { why = L.T("引数を読めませんでした (書きかけかもしれません)"); return null; }

            string before = CppText.Mask(cppText).Substring(def.PrefixStart, Math.Max(0, def.NameStart - def.PrefixStart));
            if (Refuse.IsMatch(before)) { why = L.T("template・constexpr などの関数は、宣言を作りません"); return null; }
            before = AttrRx.Replace(before, " ");
            before = Regex.Replace(before, @"\b(?:static|inline|virtual|_Use_decl_annotations_)\b", " ");
            string ret = Regex.Replace(before, @"\s+", " ").Trim();
            bool ctor = def.Name == def.Class || def.Name == "~" + def.Class;
            if (ret.Length == 0 && !ctor) { why = L.T("戻り値の型を読めませんでした"); return null; }

            // ')' のあと、本体の「{」か初期化子リストの「:」の手前まで
            int j = def.Close + 1;
            while (j < cppText.Length)
            {
                char c = cppText[j];
                if (c == '{' || c == ';') break;
                if (c == ':')
                {
                    if (j + 1 < cppText.Length && cppText[j + 1] == ':') { j += 2; continue; }
                    break;
                }
                j++;
            }
            string tail = Clean(cppText.Substring(def.Close + 1, Math.Max(0, j - def.Close - 1)));

            var sb = new StringBuilder();
            if (ret.Length > 0) sb.Append(ret).Append(' ');
            sb.Append(def.Name).Append('(').Append(string.Join(", ", ps.Select(p => Regex.Replace(SignatureSync.StripComments(p), @"\s+", " ").Trim()))).Append(')');
            if (tail.Length > 0) sb.Append(' ').Append(tail);
            sb.Append(';');
            return sb.ToString();
        }

        // ---- クラスの public の末尾に足す ----

        /// <summary>
        /// open の「{」で始まるクラスの本体の、public の区画の末尾に、メンバー 1 行(宣言)を入れる編集を返す。
        /// public: がなければ、末尾に作る(struct は先頭から public)。読めなければ null。
        /// </summary>
        // ---- 並び順つきの挿入 ----
        // クラスの中の並びは、コンストラクター → デストラクター → コピー → ムーブ → 関数 → メンバー変数。
        // 区画の末尾に足すだけだと、この順が崩れる(public: にメンバー変数があるとき、関数が変数の後ろに入る、など)。

        public sealed class Item
        {
            public int Rank;            // -1: 型・using・friend・定数(static constexpr) / 0: コンストラクター / 1: デストラクター / 2: コピー / 3: ムーブ / 4: 関数 / 5: メンバー変数
            public string Text;         // 宣言(字下げなし。Raw なら、字下げ済みで複数行でもよい)
            public bool Raw;
            public bool Before;         // true: 同じ種類の宣言の「前」に置く(定数をメンバー変数の直前に置くとき)
        }

        private static int Group(int rank) { return rank < 0 ? 0 : rank <= 3 ? 1 : rank == 4 ? 2 : 3; }

        /// <summary>クラス本体の直下の宣言 1 つ(「;」までか、本体の「}」まで)の種類。Item.Rank の値を返す。</summary>
        public static int RankOf(string stmt, string cls)
        {
            string s = Regex.Replace(stmt ?? "", @"\s+", " ").Trim();
            s = AttrRx.Replace(s, "").Trim();
            if (Regex.IsMatch(s, @"^(?:using|typedef|enum|class|struct|union|friend|static_assert)\b")) return -1;
            if (Regex.IsMatch(s, @"^template\b") && Regex.IsMatch(s, @"\b(?:using|class|struct)\s+\w+\s*(?:=|\{|;)")) return -1;
            // 定数(static constexpr / static const の変数)は、型・using と同じ先頭の区画に置く(Google スタイルの並び: 型 → 定数 → コンストラクター → 関数 → メンバー変数)
            string pre = s;
            int eq = pre.IndexOfAny(new[] { '=', '{', ';' });
            if (eq >= 0) pre = pre.Substring(0, eq);
            if (pre.IndexOf('(') < 0 && Regex.IsMatch(pre, @"\bstatic\b") && Regex.IsMatch(pre, @"\b(?:constexpr|const)\b")) return -1;
            string t = Regex.Replace(s, @"^(?:(?:explicit|virtual|inline|constexpr|consteval|static|\w+_API|__declspec\s*\([^)]*\))\s+)*", "");
            int p = t.IndexOf('(');
            if (p < 0) return 5;
            string head = t.Substring(0, p);
            if (Regex.IsMatch(Regex.Replace(head, @"operator\s*[^\s(\w]+|operator\s*\w+", " "), @"[={]")) return 5;
            string rest = t.Substring(p);
            string cn = string.IsNullOrEmpty(cls) ? null : Regex.Escape(cls);
            if (Regex.IsMatch(head, @"operator\s*=\s*$"))
            {
                if (cn != null && Regex.IsMatch(rest, @"^\(\s*(?:const\s+)?(?:[\w:]*::)?" + cn + @"\s*&&")) return 3;
                if (cn != null && Regex.IsMatch(rest, @"^\(\s*(?:const\s+)?(?:[\w:]*::)?" + cn + @"\s*&")) return 2;
                return 4;
            }
            var nm = Regex.Match(head, @"(~?)\s*(\w+)\s*$");
            if (cn != null && nm.Success && nm.Groups[2].Value == cls)
            {
                if (nm.Groups[1].Value.Length > 0) return 1;
                if (Regex.IsMatch(rest, @"^\(\s*(?:const\s+)?" + cn + @"\s*&&")) return 3;
                if (Regex.IsMatch(rest, @"^\(\s*(?:const\s+)?" + cn + @"\s*&")) return 2;
                return 0;
            }
            return 4;
        }

        /// <summary>open の「{」で始まるクラスの名前(直前の class / struct の名前)。読めなければ null。</summary>
        public static string ClassNameAt(string text, int open)
        {
            string head = CppText.Mask(text).Substring(0, open);
            Match last = null;
            foreach (Match x in Regex.Matches(head, @"\b(?:class|struct)\s+(?:[A-Z][A-Z0-9_]*_API\s+)?([A-Za-z_]\w*)")) last = x;
            return last == null ? null : last.Groups[1].Value;
        }

        private static int LineEndOf(string text, int pos)
        {
            while (pos < text.Length && text[pos] != '\n' && text[pos] != '\r') pos++;
            return pos;
        }

        private static string LeadIndent(string text, int pos)
        {
            int a = pos;
            while (a > 0 && text[a - 1] != '\n') a--;
            int e = a;
            while (e < text.Length && (text[e] == ' ' || text[e] == '\t')) e++;
            return text.Substring(a, e - a);
        }

        private sealed class Stmt { public int Start, CodeStart, End, Rank; }

        /// <summary>
        /// 最後の public: の区画(struct で指定子がなければ先頭から)に、項目を、種類の並び順を守って入れる編集を返す(位置ごとに 1 つ)。
        /// 区画に宣言が 1 つもない・public: がないときは null(呼び出し側が、末尾か先頭に作る)。
        /// </summary>
        public static List<Edit> TryPlanRanked(string text, int open, bool isStruct, IList<Item> items, string eol, string access = "public")
        {
            string m = CppText.Mask(text);
            int close = Scopes.MatchBrace(m, open);
            if (close < 0 || items.Count == 0) return null;
            int rs, re;
            if (!PublicRegion(m, open, close, isStruct, out rs, out re, access)) return null;
            string cls = ClassNameAt(text, open);

            // 区画の中の宣言を 1 つずつ(「;」か、本体の「}」まで)
            var stmts = new List<Stmt>();
            int depth = 0, codeStart = -1;
            for (int i = rs; i < re; i++)
            {
                char c = m[i];
                if (depth == 0 && codeStart < 0 && !char.IsWhiteSpace(c)) codeStart = i;
                bool end = false;
                int endAt = i;
                if (c == '{') depth++;
                else if (c == '}')
                {
                    if (--depth == 0)
                    {
                        int j = i + 1;
                        while (j < re && char.IsWhiteSpace(m[j])) j++;
                        if (j < re && (m[j] == ',' || m[j] == '{')) continue;      // 初期化子リストの {} の続き
                        end = true;
                        if (j < re && m[j] == ';') endAt = j;
                    }
                    if (depth < 0) depth = 0;
                }
                else if (c == ';' && depth == 0) end = true;
                if (!end) continue;
                if (codeStart >= 0)
                {
                    var st = new Stmt { CodeStart = codeStart, End = endAt };
                    st.Rank = RankOf(m.Substring(codeStart, endAt - codeStart + 1), cls);
                    // 直前のコメントの行は、この宣言の一部として、一緒に動かす
                    int ls = codeStart;
                    while (ls > 0 && text[ls - 1] != '\n') ls--;
                    st.Start = ls;
                    while (st.Start > rs)
                    {
                        int pe = st.Start - 1;
                        if (pe > 0 && text[pe - 1] == '\r') pe--;
                        int ps = pe;
                        while (ps > 0 && text[ps - 1] != '\n') ps--;
                        string prev = text.Substring(ps, pe - ps).Trim();
                        if (ps < rs || !(prev.StartsWith("//") || prev.StartsWith("/*") || prev.StartsWith("*"))) break;
                        st.Start = ps;
                    }
                    stmts.Add(st);
                }
                codeStart = -1;
                i = endAt;
            }
            if (stmts.Count == 0) return null;

            // 項目ごとに、置く位置を決める(同じ位置のものは、種類の順にまとめる)
            var groups = new SortedDictionary<int, List<Item>>();
            var after = new Dictionary<int, Stmt>();
            foreach (var it in items.OrderBy(x => x.Rank))
            {
                int g = it.Before ? stmts.FindIndex(x => x.Rank >= it.Rank) : stmts.FindIndex(x => x.Rank > it.Rank);
                int anchor = g < 0 ? stmts.Count - 1 : g - 1;
                int pos = anchor >= 0 ? LineEndOf(text, stmts[anchor].End + 1) : stmts[0].Start;
                if (!groups.ContainsKey(pos)) { groups[pos] = new List<Item>(); after[pos] = anchor >= 0 ? stmts[anchor] : null; }
                groups[pos].Add(it);
            }

            var edits = new List<Edit>();

            // 「同じ種類の前」に置く項目(定数をメンバー変数の直前に置く)は、その宣言の行の頭に入れる。
            // 前の宣言との間に空行がなければ、種類が違うときだけ空行を足す(元の空行は、定数の前に残る)
            foreach (var it in items.Where(x => x.Before).ToList())
            {
                int g = stmts.FindIndex(x => x.Rank >= it.Rank);
                if (g < 0) continue;
                var nxt0 = stmts[g];
                var prev0 = g > 0 ? stmts[g - 1] : null;
                string ind = LeadIndent(text, nxt0.CodeStart);
                string gap0 = prev0 == null ? "" : text.Substring(Math.Min(prev0.End + 1, nxt0.Start), Math.Max(0, nxt0.Start - prev0.End - 1));
                bool needBlank = prev0 != null && Group(prev0.Rank) != Group(it.Rank) && !Regex.IsMatch(gap0, @"\n[ \t]*\r?\n");
                edits.Add(new Edit { Position = nxt0.Start, Text = (needBlank ? eol : "") + ind + it.Text + eol });
            }
            if (edits.Count > 0 && items.All(x => x.Before)) return edits;

            foreach (var kv in groups)
            {
                int pos = kv.Key;
                var anc = after[pos];
                Stmt nxt = anc == null ? stmts[0] : stmts.FirstOrDefault(x => x.Start > anc.End);
                string indent = LeadIndent(text, (anc ?? stmts[0]).CodeStart);
                var sb = new StringBuilder();
                foreach (var it in kv.Value)
                {
                    string body = it.Raw ? it.Text.TrimEnd('\r', '\n') : indent + it.Text;
                    if (anc != null) sb.Append(eol).Append(body); else sb.Append(body).Append(eol);
                }
                string head = "", tail = "";
                int firstGroup = Group(kv.Value[0].Rank), lastGroup = Group(kv.Value[kv.Value.Count - 1].Rank);
                // 前の宣言と種類が違えば、空行で分ける
                if (anc != null && Group(anc.Rank) != firstGroup && !(anc.Rank < 0 && firstGroup == 0)) head = eol;
                if (nxt != null && Group(nxt.Rank) != lastGroup)
                {
                    // 次の宣言との間に空行がなければ、足す
                    int from = anc == null ? nxt.Start : pos;
                    string gap = text.Substring(Math.Min(from, nxt.Start), Math.Max(0, nxt.Start - from));
                    if (anc == null || !Regex.IsMatch(gap, @"\n[ \t]*\r?\n")) tail = eol;
                }
                edits.Add(new Edit { Position = pos, Text = head + sb.ToString() + tail });
            }
            return edits;
        }

        /// <summary>最後の public: の区画の範囲。struct で指定子がなければ先頭から。public がなければ false。</summary>
        private static bool PublicRegion(string m, int open, int close, bool isStruct, out int regionStart, out int regionEnd, string access = "public")
        {
            regionStart = -1; regionEnd = close;
            var specs = ClassPlace.Labels(m, open, close);
            int last = specs.FindLastIndex(x => x.Name == access);
            if (last >= 0)
            {
                regionStart = specs[last].End;
                if (last + 1 < specs.Count) regionEnd = specs[last + 1].Start;
                return true;
            }
            // struct は、指定子がなければ public。class は、指定子がなければ private(最初の指定子の前まで)
            if ((isStruct && access == "public") || (!isStruct && access == "private"))
            {
                regionStart = open + 1;
                if (specs.Count > 0) regionEnd = specs[0].Start;
                return true;
            }
            return false;
        }

        public static Edit PlanPublicMember(string text, int open, bool isStruct, string declaration, string eol)
        {
            string m = CppText.Mask(text);
            int close = Scopes.MatchBrace(m, open);
            if (close < 0) return null;
            if (declaration.IndexOf('\n') < 0)
            {
                var ranked = TryPlanRanked(text, open, isStruct, new[] { new Item { Rank = RankOf(declaration, ClassNameAt(text, open)), Text = declaration } }, eol);
                if (ranked != null && ranked.Count == 1) return ranked[0];
            }

            var specs = ClassPlace.Labels(m, open, close);

            int lineStart = close;
            while (lineStart > 0 && text[lineStart - 1] != '\n') lineStart--;
            bool braceFirst = text.Substring(lineStart, close - lineStart).Trim().Length == 0;
            string closeIndent = braceFirst ? text.Substring(lineStart, close - lineStart) : "";
            string memberIndent = closeIndent + CppText.IndentUnit(text);

            int regionStart = -1, regionEnd = close;
            int last = specs.FindLastIndex(s => s.Name == "public");
            if (last >= 0)
            {
                regionStart = specs[last].End;
                if (last + 1 < specs.Count) regionEnd = specs[last + 1].Start;
            }
            else if (isStruct)
            {
                regionStart = open + 1;
                if (specs.Count > 0) regionEnd = specs[0].Start;
            }

            if (regionStart < 0)
            {
                // public: がない。クラスの先頭(「{」の次の行)に public: を作る。
                // その下に、もともとあったメンバー(指定子なしの class では private)が続くなら、private: を足して、private のまま残す
                string label = closeIndent + CppText.LabelOffset(text);
                int nlOpen = text.IndexOf('\n', open);
                if (braceFirst && nlOpen > open && nlOpen < close && m.Substring(open + 1, nlOpen - open - 1).Trim().Length == 0)
                {
                    int firstSpec = specs.Count > 0 ? specs[0].Start : close;
                    bool implicitPrivate = m.Substring(open + 1, firstSpec - open - 1).Trim().Length > 0;
                    var top = new StringBuilder();
                    top.Append(label).Append("public:").Append(eol).Append(memberIndent).Append(declaration).Append(eol);
                    if (implicitPrivate) top.Append(eol).Append(label).Append("private:").Append(eol);
                    else if (specs.Count > 0) top.Append(eol);
                    return new Edit { Position = nlOpen + 1, Text = top.ToString() };
                }
                // 「class A { int x; };」のように 1 行で書いたクラスは、末尾に作る
                var sb = new StringBuilder();
                sb.Append(eol).Append(closeIndent).Append(CppText.LabelOffset(text)).Append("public:").Append(eol).Append(memberIndent).Append(declaration).Append(eol);
                return new Edit { Position = braceFirst ? lineStart : close, Text = braceFirst ? sb.ToString() : eol + sb.ToString() };
            }

            int lastNonWs = regionEnd - 1;
            while (lastNonWs >= regionStart && char.IsWhiteSpace(m[lastNonWs])) lastNonWs--;
            bool hasMember = lastNonWs >= regionStart;
            if (!hasMember) lastNonWs = regionStart - 1;

            if (hasMember)
            {
                int ls = lastNonWs;
                while (ls > 0 && text[ls - 1] != '\n') ls--;
                string line = text.Substring(ls, lastNonWs - ls + 1);
                memberIndent = line.Substring(0, line.Length - line.TrimStart().Length);
            }

            int nl = text.IndexOf('\n', Math.Max(0, lastNonWs + 1));
            if (nl < 0 || nl > close) nl = close;
            else if (nl > 0 && text[nl - 1] == '\r') nl--;
            return new Edit { Position = nl, Text = eol + memberIndent + declaration };
        }
    }
}
