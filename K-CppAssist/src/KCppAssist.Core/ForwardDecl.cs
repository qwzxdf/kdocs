using System;
using System.Collections.Generic;
using System.Linq;
using System.Text;
using System.Text.RegularExpressions;

namespace KCppAssist
{
    /// <summary>
    /// ヘッダーの #include を、前方宣言に置き換える(cpp 側に #include を移す)。VS に依存しない。
    /// ポインター・参照・shared_ptr / weak_ptr / unique_ptr の中でしか使っていない型だけが対象で、少しでも怪しければ、作らない。
    /// unique_ptr のときは、呼び出し側が MoveSpecialsOut でコンストラクター・デストラクターを cpp に移す。
    /// </summary>
    internal static class ForwardDecl
    {
        public sealed class TypeInfo
        {
            public string Name;
            public string Kind;                         // "class" か "struct"
            public List<string> Namespaces = new List<string>();
        }

        public sealed class Result
        {
            public string NewText;                      // 前方宣言に置き換えたヘッダー
            public string CppToken;                     // cpp に足す #include(「"foo.h"」の形)
            public List<string> Names = new List<string>();
        }

        private static readonly Regex Ptr = new Regex(@"\G\s*(?:const\s+)?[*&]", RegexOptions.Compiled);
        // 「Foo* name」「Foo& name」「shared_ptr<Foo> name」の name(ポインター・参照で持っている名前)
        private static readonly Regex PtrName = new Regex(@"\G\s*(?:const\s+)?[*&]+\s*(?:const\s+)?([A-Za-z_]\w*)", RegexOptions.Compiled);
        private static readonly Regex SmartName = new Regex(@"\G\s*>\s*&?\s*([A-Za-z_]\w*)", RegexOptions.Compiled);
        private static readonly Regex SmartBefore = new Regex(@"(?:shared_ptr|weak_ptr|unique_ptr)\s*<\s*(?:const\s+)?$", RegexOptions.Compiled);

        /// <summary>#include foo.h を前方宣言にできるか。できなければ null で、理由を why に入れる。</summary>
        public static Result Make(string text, IncludeTidy.Item inc, List<TypeInfo> types, ISet<string> otherNames, string eol, out string why, bool nsComment = false)
        {
            why = null;
            string m = CppText.Mask(text);
            string noInc = m;       // Mask は、# の行も消している
            var used = IncludeTidy.Used(text);

            var usedTypes = types.Where(t => used.Contains(t.Name)).GroupBy(t => t.Name).Select(g => g.First()).ToList();
            if (usedTypes.Count == 0) { why = L.T("このヘッダーの型を、使っていません"); return null; }
            var typeNames = new HashSet<string>(types.Select(t => t.Name));
            foreach (string o in otherNames) if (!typeNames.Contains(o) && used.Contains(o)) { why = L.F("型以外の名前 {0} を使っているので、前方宣言にできません", o); return null; }

            why = Blocker(text, noInc, usedTypes);
            if (why != null) return null;

            string removed = text.Substring(0, inc.Start) + text.Substring(inc.End);
            removed = Insert(removed, usedTypes, eol, nsComment);
            return new Result { NewText = removed, CppToken = inc.Token, Names = usedTypes.Select(t => t.Name).ToList() };
        }

        /// <summary>
        /// #include していない型 t の前方宣言を、ヘッダーに足す。前方宣言では足りない使い方(値のメンバー・継承など)なら null で、理由を why に入れる。
        /// すでに前方宣言があれば、text をそのまま返す。
        /// </summary>
        public static string Add(string text, TypeInfo t, string eol, bool nsComment, out string why)
        {
            var one = new List<TypeInfo> { t };
            why = Blocker(text, CppText.Mask(text), one);
            return why != null ? null : Insert(text, one, eol, nsComment);
        }

        /// <summary>usedTypes のどれかを、完全な型が要る形で使っていれば、その理由。前方宣言で足りるなら null。</summary>
        private static string Blocker(string text, string noInc, List<TypeInfo> usedTypes)
        {
            // 本体({ ... })の範囲(関数の中の使い方は、完全な型が要るかもしれない)
            var bodies = FunctionScan.Scan(text).Where(s => s.HasBody).Select(s => new[] { s.BodyOpen, s.End }).ToList();

            var holders = new Dictionary<string, string>(StringComparer.Ordinal);    // ポインター・参照で持っている名前 → 型
            foreach (var t in usedTypes)
            {
                foreach (Match o in Regex.Matches(noInc, @"(?<!\w)" + Regex.Escape(t.Name) + @"(?!\w)"))
                {
                    int line = text.Take(o.Index).Count(c => c == '\n') + 1;
                    string beforeAll = noInc.Substring(0, o.Index);
                    // 「class Foo;」の前方宣言そのもの
                    if (Regex.IsMatch(beforeAll, @"\b(?:class|struct)\s+$") && Regex.IsMatch(noInc.Substring(o.Index + o.Length, Math.Min(20, noInc.Length - o.Index - o.Length)), @"^\s*;")) continue;
                    if (bodies.Any(b => o.Index > b[0] && o.Index < b[1])) { return L.F("{0} を、関数の本体の中で使っています ({1} 行目)", t.Name, line); }
                    int after = o.Index + o.Length;
                    if (Ptr.IsMatch(noInc, after))
                    {
                        Match pn = PtrName.Match(noInc, after);
                        if (pn.Success) holders[pn.Groups[1].Value] = t.Name;
                        continue;
                    }
                    string before = beforeAll.Substring(Math.Max(0, beforeAll.Length - 60));
                    before = Regex.Replace(before, @"(?:[A-Za-z_]\w*\s*::\s*)+$", "");     // game::Scene の「game::」は飛ばす
                    if (SmartBefore.IsMatch(before))
                    {
                        var close = Regex.Match(noInc.Substring(after, Math.Min(10, noInc.Length - after)), @"^\s*>");
                        if (close.Success)
                        {
                            Match sn = SmartName.Match(noInc, after);
                            if (sn.Success) holders[sn.Groups[1].Value] = t.Name;
                            continue;
                        }
                    }
                    return L.F("{0} を、ポインター・参照以外で使っています ({1} 行目)", t.Name, line);
                }
            }

            // インライン関数の本体が、ポインター・参照の先を使っている(target_->Move() など)と、型名が書かれていなくても完全な型が要る
            foreach (var h in holders)
                foreach (var b in bodies)
                {
                    string body = noInc.Substring(b[0], Math.Max(0, b[1] - b[0]));
                    Match use = Regex.Match(body, @"(?<![\w.>])" + Regex.Escape(h.Key) + @"\s*(?:->|\.(?!\.))|\*\s*" + Regex.Escape(h.Key) + @"\b");
                    if (!use.Success) continue;
                    int line = text.Take(b[0] + use.Index).Count(c => c == '\n') + 1;
                    return L.F("{0} ({1}) の中身を、関数の本体で使っています ({2} 行目)。前方宣言では型の中身が見えません", h.Key, h.Value, line);
                }
            return null;
        }

        private static readonly Regex Decl = new Regex(@"(?<!\bfriend\s+)\b(?:class|struct)\s+([A-Za-z_]\w*)\s*;", RegexOptions.Compiled);

        /// <summary>
        /// types の前方宣言を足す(すでにあるものは除く)。同じ namespace の前方宣言がもう並んでいれば、その並びの最後に足す。
        /// なければ、#include の最後のあと(なければ #pragma once のあと、なければ先頭)に、namespace ごとのブロックを作る。
        /// </summary>
        private static string Insert(string text, List<TypeInfo> types, string eol, bool nsComment)
        {
            var fresh = new StringBuilder();
            string indent = NamespaceIndent(text);
            foreach (var g in types.GroupBy(t => string.Join("::", t.Namespaces)))
            {
                string noInc = CppText.Mask(text);
                var already = new HashSet<string>(Decl.Matches(noInc).Cast<Match>().Select(x => x.Groups[1].Value), StringComparer.Ordinal);
                var need = g.Where(t => !already.Contains(t.Name)).ToList();
                if (need.Count == 0) continue;
                string joined = AppendToRun(text, noInc, need);
                if (joined != null) { text = joined; continue; }
                if (g.Key.Length > 0) fresh.Append("namespace ").Append(g.Key).Append(" {").Append(eol);
                foreach (var t in need) fresh.Append(g.Key.Length > 0 ? indent : "").Append(t.Kind).Append(' ').Append(t.Name).Append(';').Append(eol);
                if (g.Key.Length > 0) fresh.Append("}").Append(nsComment ? "  // namespace " + g.Key : "").Append(eol);
            }
            if (fresh.Length == 0) return text;

            int at = 0;
            var rest = IncludeTidy.Parse(text).Where(i => i.Depth == 0).ToList();
            if (rest.Count > 0) at = rest[rest.Count - 1].End;
            else
            {
                var pragma = Regex.Match(text, @"(?m)^[ \t]*#[ \t]*pragma[ \t]+once[^\r\n]*\r?\n?");
                if (pragma.Success) at = pragma.Index + pragma.Length;
            }
            string tail = text.Substring(at);
            bool nextIsBlank = tail.Length == 0 || tail.StartsWith(eol) || tail.StartsWith("\n");
            return text.Substring(0, at) + (at > 0 ? eol : "") + fresh + (nextIsBlank ? "" : eol) + tail;
        }

        /// <summary>同じ namespace に前方宣言が並んでいれば、最初の並びの最後に need を足す。ないか、並びが最初に使う場所より後ろなら null。</summary>
        private static string AppendToRun(string text, string noInc, List<TypeInfo> need)
        {
            var ns = need[0].Namespaces;
            var scopes = Scopes.Parse(text);
            int firstUse = need.Select(t => Regex.Match(noInc, @"(?<!\w)" + Regex.Escape(t.Name) + @"(?!\w)")).Where(x => x.Success).Select(x => x.Index).DefaultIfEmpty(noInc.Length).Min();
            Match last = null;
            Scopes.Scope home = null;
            foreach (Match d in Decl.Matches(noInc))
            {
                if (d.Index > firstUse) break;
                var inner = scopes.Where(s => s.Open < d.Index && d.Index < s.Close).OrderByDescending(s => s.Open).FirstOrDefault();
                // 並びが続いている間は、最後のものを覚える(間に空白しかない)
                if (last != null)
                {
                    int e = last.Index + last.Length;
                    if (inner != home || noInc.Substring(e, d.Index - e).Trim().Length > 0 || Regex.IsMatch(text.Substring(e, d.Index - e), @"\n[ \t]*#")) break;
                    last = d;
                    continue;
                }
                // namespace の中にそのまま書いたものだけ。クラスの中・無名 namespace・「{」が開いたままの所・#if の中は使わない
                bool ok = true;
                for (var s = inner; s != null; s = s.Parent) if (s.IsClass || s.Name == null) ok = false;
                if (!ok || !(inner == null ? new List<string>() : inner.Chain()).SequenceEqual(ns)) continue;
                string head = noInc.Substring(0, d.Index);
                if (head.Count(c => c == '{') - head.Count(c => c == '}') != scopes.Count(s => s.Open < d.Index && d.Index < s.Close)) continue;
                // template <...> struct X; や friend class X; は、前方宣言の並びではない
                string before = head.TrimEnd();
                if (before.Length > 0 && before[before.Length - 1] != ';' && before[before.Length - 1] != '{' && before[before.Length - 1] != '}') continue;
                if (InConditional(text, d.Index)) continue;
                last = d;
                home = inner;
            }
            if (last == null) return null;
            int at = last.Index + last.Length;
            int ls = text.LastIndexOf('\n', last.Index) + 1;
            string lead = text.Substring(ls, last.Index - ls);
            // 「namespace a { class A; }」のように 1 行に書いてあれば、同じ行に続ける
            string sep = lead.Trim().Length > 0 ? " " : null;
            string add;
            if (sep != null) add = string.Concat(need.Select(t => sep + t.Kind + " " + t.Name + ";"));
            else
            {
                // 行の後ろのコメントは、前の宣言のもの。その行の終わりに足す
                while (at < text.Length && text[at] != '\n' && text[at] != '\r') { if (noInc[at] == '}') return null; at++; }
                add = string.Concat(need.Select(t => CppText.Eol(text) + lead + t.Kind + " " + t.Name + ";"));
            }
            return text.Substring(0, at) + add + text.Substring(at);
        }

        /// <summary>pos が #if ～ #endif の中か(インクルード ガードは除く)。</summary>
        private static bool InConditional(string text, int pos)
        {
            int depth = 0;
            string guard = null;
            foreach (Match x in Regex.Matches(text.Substring(0, pos), @"(?m)^[ \t]*#[ \t]*(ifdef|ifndef|if|endif|define)\b[ \t]*(\w*)"))
            {
                string k = x.Groups[1].Value;
                if (k == "define") { if (guard != null && guard == x.Groups[2].Value) { depth--; guard = null; } continue; }
                guard = k == "ifndef" && depth == 0 ? x.Groups[2].Value : null;
                depth += k == "endif" ? -1 : 1;
            }
            return depth > 0;
        }

        /// <summary>このファイルが namespace の中を字下げしていれば、その 1 段。していなければ空。</summary>
        private static string NamespaceIndent(string text)
        {
            foreach (var s in Scopes.Parse(text).Where(x => !x.IsClass && x.Parent == null))
            {
                var line = Regex.Match(CppText.Mask(text).Substring(s.Open + 1, s.Close - s.Open - 1), @"\n([ \t]*)[^\s#]");
                if (line.Success) return line.Groups[1].Value;
            }
            return "";
        }

        /// <summary>ヘッダーの文字から、前方宣言に使える型(class / struct の名前と、囲む namespace)を集める。</summary>
        public static List<TypeInfo> Types(string headerText)
        {
            var list = new List<TypeInfo>();
            foreach (var s in Scopes.Parse(headerText))
            {
                if (!s.IsClass) continue;
                var chain = s.Chain();
                if (chain.Count == 0) continue;
                // 入れ子のクラス(クラスの中のクラス)は、前方宣言できないので除く
                if (s.Parent != null && s.Parent.IsClass) continue;
                // template のクラスは、template<...> を付けた前方宣言が要るので、対象にしない
                if (Regex.IsMatch(CppText.Mask(headerText), @"template\s*<[^<>]*(?:<[^<>]*>[^<>]*)*>\s*(?:class|struct)\s+" + Regex.Escape(s.Name) + @"\b")) continue;
                var t = new TypeInfo { Name = s.Name, Kind = s.IsStruct ? "struct" : "class" };
                foreach (var p in chain.Take(chain.Count - 1)) t.Namespaces.Add(p);
                list.Add(t);
            }
            return list;
        }
            /// <summary>
        /// 前方宣言にした型(names)を std::unique_ptr で持つクラスの、コンストラクター・デストラクター・ムーブを、ヘッダーの中では宣言だけにする。
        /// unique_ptr のデストラクターは、中身の型の完全な定義を要るので、ヘッダーに「~Foo() = default;」があると、前方宣言だけではコンパイルできない
        /// (コンストラクターとムーブも、途中で例外が出たときや代入の前に、中身を消す処理を持つので同じ)。
        /// 「= default;」か「{}」のものだけを宣言にする(処理を書いたものは触らない)。デストラクターがなければ「~Foo();」を足す。
        /// moved に、宣言にしたもの(「Foo::~Foo」など)を入れる。直す所がなければ text をそのまま返す。
        /// </summary>
        public static string MoveSpecialsOut(string text, IEnumerable<string> names, string eol, out List<string> moved)
        {
            moved = new List<string>();
            var set = new HashSet<string>(names.Select(n => n.Substring(n.LastIndexOf(':') + 1)), StringComparer.Ordinal);
            if (set.Count == 0) return text;
            string alt = string.Join("|", set.Select(Regex.Escape));
            var uptr = new Regex(@"\b(?:std::)?unique_ptr\s*<\s*(?:const\s+)?(?:[A-Za-z_]\w*::)*(?:" + alt + @")\s*[,>]");
            // 後ろのクラスから直す(前の位置がずれないように)
            foreach (var s in Scopes.Parse(text).Where(x => x.IsClass && !string.IsNullOrEmpty(x.Name)).OrderByDescending(x => x.Open).ToList())
            {
                string m = CppText.Mask(text);
                if (s.Close >= m.Length) continue;
                var info = MemberScan.Of(text, s);
                if (!info.Members.Any(x => uptr.IsMatch(x.Type))) continue;
                string c = Regex.Escape(s.Name);
                var rules = new List<KeyValuePair<Regex, Func<Match, string>>>
                {
                    new KeyValuePair<Regex, Func<Match, string>>(new Regex(@"^([ \t]*)(explicit\s+)?" + c + @"\s*\(\s*\)\s*(noexcept\s*)?(?:=\s*default\s*;|\{\s*\})[ \t]*$"),
                        x => x.Groups[1].Value + x.Groups[2].Value + s.Name + "()" + (x.Groups[3].Success ? " noexcept" : "") + ";"),
                    new KeyValuePair<Regex, Func<Match, string>>(new Regex(@"^([ \t]*)(virtual\s+)?~" + c + @"\s*\(\s*\)\s*(noexcept\s*)?(override\s*)?(?:=\s*default\s*;|\{\s*\})[ \t]*$"),
                        x => x.Groups[1].Value + x.Groups[2].Value + "~" + s.Name + "()" + (x.Groups[4].Success ? " override" : "") + ";"),
                    new KeyValuePair<Regex, Func<Match, string>>(new Regex(@"^([ \t]*)" + c + @"\s*\(\s*" + c + @"\s*&&\s*\w*\s*\)\s*(noexcept\s*)?=\s*default\s*;[ \t]*$"),
                        x => x.Groups[1].Value + s.Name + "(" + s.Name + "&&)" + (x.Groups[2].Success ? " noexcept" : "") + ";"),
                    new KeyValuePair<Regex, Func<Match, string>>(new Regex(@"^([ \t]*)" + c + @"\s*&\s*operator\s*=\s*\(\s*" + c + @"\s*&&\s*\w*\s*\)\s*(noexcept\s*)?=\s*default\s*;[ \t]*$"),
                        x => x.Groups[1].Value + s.Name + "& operator=(" + s.Name + "&&)" + (x.Groups[2].Success ? " noexcept" : "") + ";"),
                };
                string[] label = { s.Name + "::" + s.Name, s.Name + "::~" + s.Name, s.Name + "::" + s.Name + "(&&)", s.Name + "::operator=(&&)" };
                // クラスの本体の直下の行を、1 行ずつ見る
                var edits = new List<Tuple<int, int, string>>();
                bool hasDtor = false;
                int depth = 0;
                for (int i = s.Open; i < s.Close; i++)
                {
                    char ch = m[i];
                    if (ch == '{') depth++;
                    else if (ch == '}') depth--;
                    if (!(ch == '\n' && depth == 1)) continue;
                    int ls = i + 1, le = ls;
                    while (le < s.Close && text[le] != '\n' && text[le] != '\r') le++;
                    string ml = m.Substring(ls, le - ls);
                    if (Regex.IsMatch(ml, @"~" + c + @"\s*\(")) hasDtor = true;
                    for (int r = 0; r < rules.Count; r++)
                    {
                        var hit = rules[r].Key.Match(ml);
                        if (!hit.Success) continue;
                        edits.Add(Tuple.Create(ls, le - ls, rules[r].Value(hit)));
                        moved.Add(label[r]);
                        break;
                    }
                }
                string before = text;
                foreach (var e in edits.OrderByDescending(e => e.Item1)) text = text.Substring(0, e.Item1) + e.Item3 + text.Substring(e.Item1 + e.Item2);
                if (!hasDtor)
                {
                    var sc = Scopes.Parse(text).FirstOrDefault(x => x.IsClass && x.Open == s.Open);
                    var add = sc == null ? null : DefinitionGen.PlanPublicMember(text, sc.Open, sc.IsStruct, "~" + s.Name + "();", eol);
                    if (add != null) { text = text.Substring(0, add.Position) + add.Text + text.Substring(add.Position); moved.Add(label[1]); }
                }
            }
            return text;
        }

        /// <summary>
        /// cpp に、クラス cls のデストラクターかムーブ代入の定義を「= default;」で足す(FunctionScan は ~Foo と operator を数えないので、
        /// DefinitionGen.PlanDefinition では作れない)。置き場所は、Foo:: の最後の定義の後ろ、なければ同じ namespace の枠の中、なければ末尾。
        /// kind は "dtor" か "moveassign"。すでに定義があれば、cpp をそのまま返す。
        /// </summary>
        public static string AddOutOfClassDef(string header, string cpp, string cls, string kind, bool noexcept, string eol, string body = null, bool allman = false)
        {
            string c = Regex.Escape(cls);
            string cm = CppText.Mask(cpp ?? "");
            if (kind == "dtor" && Regex.IsMatch(cm, @"\b" + c + @"\s*::\s*~\s*" + c + @"\s*\(")) return cpp;
            if (kind == "moveassign" && Regex.IsMatch(cm, @"\b" + c + @"\s*::\s*operator\s*=\s*\(\s*(?:[\w:]*::)?" + c + @"\s*&&")) return cpp;
            // クラスを囲む namespace(ヘッダーから)
            var scope = Scopes.Parse(header).Where(s => s.IsClass && s.Name == cls).OrderBy(s => s.Open).FirstOrDefault();
            var ns = scope == null ? new List<string>() : scope.ParentChain();
            // 置き場所
            int pos; string lead, tail; int skip;
            var anchor = FunctionScan.Scan(cpp).Where(s => s.HasBody && !s.InClass && s.Class == cls).OrderByDescending(s => s.End).FirstOrDefault();
            Scopes.Scope box = null;
            if (anchor != null)
            {
                pos = anchor.End + 1; lead = eol + eol; tail = "";
                skip = anchor.Enclosing;
            }
            else
            {
                box = Scopes.Parse(cpp).Where(s => !s.IsClass && s.Name != null && s.Chain().Count > 0 && s.Chain().Count <= ns.Count && s.Chain().SequenceEqual(ns.Take(s.Chain().Count)))
                    .OrderByDescending(s => s.Chain().Count).FirstOrDefault();
                if (box != null)
                {
                    int last = box.Close - 1;
                    while (last > box.Open && char.IsWhiteSpace(cm[last])) last--;
                    if (last == box.Open) { pos = box.Open + 1; lead = eol + eol; tail = eol + eol; }     // 空の枠
                    else { pos = last + 1; lead = eol + eol; tail = ""; }
                    skip = box.Chain().Count;
                }
                else { pos = cpp.Length; lead = cpp.Length == 0 ? "" : (cpp.EndsWith("\n") ? eol : eol + eol); tail = eol; skip = 0; }
            }
            string q = string.Join("", ns.Skip(skip).Select(n => n + "::")) + cls + "::";
            string def = kind == "dtor"
                ? q + "~" + cls + "()" + (noexcept ? " noexcept" : "") + (body == null ? " = default;" : (allman ? eol : " ") + "{" + eol + body + "}")
                : string.Join("", ns.Skip(skip).Select(n => n + "::")) + cls + "& " + q + "operator=(" + cls + "&&)" + (noexcept ? " noexcept" : "") + " = default;";
            // まわりの定義(なければ namespace の中)の字下げに合わせる
            string ind = "";
            if (anchor != null)
            {
                int al = cpp.LastIndexOf('\n', Math.Max(0, anchor.End - 1)) + 1, ae = al;
                while (ae < cpp.Length && (cpp[ae] == ' ' || cpp[ae] == '\t')) ae++;
                ind = cpp.Substring(al, ae - al);
            }
            else if (box != null) ind = NamespaceIndent(cpp);
            if (ind.Length > 0) def = ind + def.Replace(eol, eol + ind);
            if (box != null && tail == eol + eol)
            {
                // 空の枠: 中の空白を置き換えて、前後に空行を 1 行ずつ
                return cpp.Substring(0, box.Open + 1) + eol + eol + def + eol + eol + cpp.Substring(box.Close);
            }
            return cpp.Substring(0, pos) + lead + def + tail + cpp.Substring(pos);
        }

        /// <summary>DefinitionGen.PlanDefinition の「{ }」の本体を、「= default;」にする(コンストラクター・デストラクター・ムーブは、空の本体だと中身を移さないため)。</summary>
        public static string AsDefaulted(string stub, string eol)
        {
            int k = stub.LastIndexOf(eol + "{" + eol + "}", StringComparison.Ordinal);
            if (k < 0) return stub;
            return stub.Substring(0, k) + " = default;" + stub.Substring(k + (eol + "{" + eol + "}").Length);
        }

    }
}
