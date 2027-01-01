using System;
using System.Collections.Generic;
using System.Linq;
using System.Text.RegularExpressions;

namespace KCppAssist
{
    /// <summary>
    /// 「job_executors_ = std::make_u」まで打ったら、左辺の型を調べて、std::unique_ptr&lt;T&gt; なら「nique&lt;T&gt;(」まで書く。
    /// T のどのコンストラクターも引数を受け取らないなら、「);」まで書く。VS に依存しない。
    /// make_shared(shared_ptr)、「= new」(生ポインター)、return、push_back / emplace_back、コンストラクターの初期化子にも使える。
    /// </summary>
    internal static class MakeUniqueGen
    {
        public sealed class Plan
        {
            public int Position;        // 足す位置(キャレット)
            public string Text;         // 足す文字。キャレットは、この後ろに置く
            public string Type;         // T
            public bool Closed;         // T の「()」を閉じた
        }

        private const string Fn = @"(?:std\s*::\s*(?<fn>make_u(?:n(?:i(?:q(?:u(?:e)?)?)?)?)?|make_s(?:h(?:a(?:r(?:e(?:d)?)?)?)?)?))";
        private const string Assign = @"(?<![=!<>+\-*/%&|^])=\s*";

        // キャレットの行の、打ちかけの形。上から順に調べる
        private static readonly Regex Typed = new Regex(
            @"^(?<lead>.*?)(?:" + Assign + Fn + "|" + Assign + @"(?<new>new)(?<sp>[ \t]+)?|(?<![\w.])(?<ret>return)\s+" + Fn.Replace("<fn>", "<fn>") +
            @"|(?<push>(?:\.|->)\s*(?:push_back|emplace_back|push_front|emplace_front)\s*\(\s*)" + Fn +
            @"|(?<init>[({]\s*)" + Fn + @")$", RegexOptions.Compiled);
        private static readonly Regex Member = new Regex(
            @"^\s*(?<self>this\s*->\s*)?(?<name>[A-Za-z_]\w*)\s*$", RegexOptions.Compiled);
        private static readonly Regex Declared = new Regex(
            @"^\s*(?<type>(?:[\w:\s]+<.*>|(?:const\s+)?[A-Za-z_][\w:]*)(?:\s*\*)*)[\s&]*(?<=[\s&*>])(?<name>[A-Za-z_]\w*)\s*$", RegexOptions.Compiled);
        private static readonly Regex PtrHead = new Regex(
            @"^(?:(?:const|static|inline|mutable|thread_local)\s+)*(?:::\s*)?(?:std\s*::\s*)?(?<kind>unique_ptr|shared_ptr)\s*<", RegexOptions.Compiled);

        /// <summary>打ちかけかどうかだけを、キャレットの行で調べる(クラスは探さない。打つたびに呼んでよい)。</summary>
        public static bool Candidate(string text, int caret)
        {
            if (caret <= 0 || caret > text.Length) return false;
            int ls = text.LastIndexOf('\n', caret - 1) + 1;
            int le = text.IndexOf('\n', caret);
            if (le < 0) le = text.Length;
            var x = Typed.Match(text.Substring(ls, caret - ls));
            if (!x.Success) return false;
            string after = text.Substring(caret, le - caret).Trim();
            // 括弧の中で打つ形は、エディターが先に閉じた「)」「);」「}」が後ろにあってよい
            return after.Length == 0 || ((x.Groups["push"].Success || x.Groups["init"].Success) && Regex.IsMatch(after, @"^[)}][;,]?\s*\{?\}?$"));
        }

        /// <summary>
        /// classText(名前) は、そのクラス(struct)を定義している文字(このファイルか、ヘッダー)。分からなければ null。
        /// 足す物がないときは null。
        /// </summary>
        public static Plan Make(string text, int caret, Func<string, string> classText)
        {
            if (!Candidate(text, caret)) return null;
            string m = CppText.Mask(text);
            int ls = text.LastIndexOf('\n', caret - 1) + 1;
            var hit = Typed.Match(m.Substring(ls, caret - ls));      // コメントや文字列の中では、当たらない
            if (!hit.Success) return null;
            string lead = hit.Groups["lead"].Value;
            string after = text.Substring(caret).Split('\n')[0].Trim();
            bool isNew = hit.Groups["new"].Success;

            string type;
            string tail;       // T の「()」を閉じたあとに足す文字
            if (hit.Groups["ret"].Success)
            {
                type = ReturnType(text, m, ls);
                tail = ";";
            }
            else if (hit.Groups["push"].Success)
            {
                var owner = Regex.Match(lead, @"(?<self>this\s*->\s*)?(?<![\w.>])(?<name>[A-Za-z_]\w*)\s*$");
                if (!owner.Success) return null;
                type = ElementOf(TypeOf(text, m, ls, owner.Groups["name"].Value, owner.Groups["self"].Success, classText));
                tail = after.Length == 0 ? ");" : "";
            }
            else if (hit.Groups["init"].Success)
            {
                // 「Foo::Foo() : a_(1), b_(」の形
                var init = Regex.Match(m.Substring(0, ls + hit.Groups["init"].Index),
                    @"\)\s*(?:noexcept\s*)?:(?!:)(?:\s*[\w:]+\s*(?:\([^;{}]*?\)|\{[^;{}]*?\})\s*,)*\s*(?<name>[A-Za-z_]\w*)\s*$");
                if (!init.Success) return null;
                type = TypeOf(text, m, init.Index, init.Groups["name"].Value, true, classText);
                tail = after.Length == 0 ? (hit.Groups["init"].Value.TrimStart()[0] == '(' ? ")" : "}") : "";
            }
            else
            {
                lead = lead.Substring(lead.LastIndexOfAny(new[] { ';', '{', '}' }) + 1);
                var member = Member.Match(lead);
                if (member.Success)
                    type = TypeOf(text, m, ls, member.Groups["name"].Value, member.Groups["self"].Success, classText);
                else
                {
                    var decl = Declared.Match(lead);
                    if (!decl.Success) return null;
                    type = Unalias(decl.Groups["type"].Value, m);
                }
                tail = ";";
            }

            if (isNew)
            {
                // 「T*」で、T の定義が分かるときだけ(int* や char* には書かない)
                var raw = type == null ? null : Regex.Match(type.Trim(), @"^(?:(?:const|static|inline|mutable)\s+)*([\w:]+(?:\s*<.*>)?)\s*\*(?:\s*const)?$");
                if (raw == null || !raw.Success) return null;
                string nt = raw.Groups[1].Value.Trim();
                var info = ReadShape(nt, m, text, classText);
                if (info == null || info.Abstract) return null;
                string body = (hit.Groups["sp"].Success ? "" : " ") + nt + "(" + (info.NoArgs ? ")" + tail : "");
                return new Plan { Position = caret, Text = body, Type = nt, Closed = info.NoArgs };
            }

            string fn = hit.Groups["fn"].Value;
            string full = fn.StartsWith("make_u", StringComparison.Ordinal) ? "make_unique" : "make_shared";
            string t = Pointee(type, full == "make_unique" ? "unique_ptr" : "shared_ptr");
            if (t == null) return null;

            var shape = ReadShape(t, m, text, classText);
            string rest = full.Substring(fn.Length);
            // 抽象クラスは作れないので、「<」で止めて派生クラスを打てるようにする
            if (shape != null && shape.Abstract) return new Plan { Position = caret, Text = rest + "<", Type = t };
            bool closed = shape != null && shape.NoArgs;
            return new Plan { Position = caret, Text = rest + "<" + t + ">(" + (closed ? ")" + tail : ""), Type = t, Closed = closed };
        }

        /// <summary>kind(unique_ptr か shared_ptr)の T。違う型、削除子がある(make_unique で作れない)ときは null。</summary>
        internal static string Pointee(string type, string kind)
        {
            if (type == null) return null;
            type = type.Trim();
            var head = PtrHead.Match(type);
            if (!head.Success || head.Groups["kind"].Value != kind) return null;
            int end;
            string t = FirstArg(type, head.Length, out end);
            // ポインターの「std::unique_ptr<T>*」は、make_unique の値を入れられない
            if (t == null || type[end] != '>' || !Regex.IsMatch(type.Substring(end + 1), @"^[\s&]*(?:const[\s&]*)?$")) return null;
            return t;
        }

        /// <summary>from(「&lt;」の次)から、最初のテンプレート引数。end は、その後ろの「,」か「&gt;」の位置。</summary>
        private static string FirstArg(string type, int from, out int end)
        {
            int depth = 1, paren = 0;
            for (end = from; end < type.Length; end++)
            {
                char c = type[end];
                if (c == '(') paren++;
                else if (c == ')') paren--;
                else if (paren > 0) continue;
                else if (c == '<') depth++;
                else if ((c == ',' && depth == 1) || (c == '>' && --depth == 0))
                {
                    string t = type.Substring(from, end - from).Trim();
                    return t.Length == 0 ? null : t;
                }
            }
            return null;
        }

        /// <summary>vector などの要素の型。</summary>
        private static string ElementOf(string type)
        {
            if (type == null) return null;
            var head = Regex.Match(type, @"^\s*(?:(?:const|static|inline|mutable)\s+)*(?:std\s*::\s*)?(?:vector|deque|list)\s*<");
            int end;
            return head.Success ? FirstArg(type, head.Length, out end) : null;
        }

        /// <summary>lineStart を囲んでいる関数の戻り値の型(unique_ptr / shared_ptr のとき)。ラムダの中は null。</summary>
        private static string ReturnType(string text, string m, int lineStart)
        {
            var sig = Enclosing(text, lineStart);
            if (sig == null) return null;
            foreach (Match x in Regex.Matches(m.Substring(sig.BodyOpen, lineStart - sig.BodyOpen), @"\]\s*(?:\([^()]*\))?[^;{}()\[\]=]*\{"))
                if (Scopes.MatchBrace(m, sig.BodyOpen + x.Index + x.Length - 1) >= lineStart) return null;
            string head = m.Substring(sig.PrefixStart, sig.NameStart - sig.PrefixStart);
            var trailing = Regex.Match(m.Substring(sig.Close + 1, sig.BodyOpen - sig.Close - 1), @"->\s*(.+?)\s*$", RegexOptions.Singleline);
            if (trailing.Success) head = trailing.Groups[1].Value;
            var ptr = Regex.Match(head, @"(?<![\w:<,]\s*)(?:std\s*::\s*)?(?:unique_ptr|shared_ptr)\s*<.*>", RegexOptions.Singleline);
            return ptr.Success ? ptr.Value : null;
        }

        internal static FunctionScan.Sig Enclosing(string text, int pos)
        {
            return FunctionScan.Scan(text).Where(s => s.HasBody && s.BodyOpen >= 0 && s.BodyOpen < pos && pos <= s.End)
                .OrderByDescending(s => s.BodyOpen).FirstOrDefault();
        }

        // ---- 左辺の型 ----

        internal static string TypeOf(string text, string m, int lineStart, string name, bool self, Func<string, string> classText)
        {
            var sig = Enclosing(text, lineStart);
            if (!self)
            {
                // 同じ関数の中の変数か引数。あれば、メンバーより先
                int from = sig == null ? 0 : sig.PrefixStart;
                string local = LocalType(m.Substring(from, lineStart - from), name, sig == null);
                if (local != null) return Unalias(local, m);
            }
            string cls = sig != null ? sig.Class : null;
            if (cls == null)
            {
                // 打っている途中のコンストラクターの初期化子(本体がまだない)
                var def = Regex.Matches(m.Substring(0, lineStart), @"\b([A-Za-z_]\w*)\s*::\s*\1\s*\(").Cast<Match>().LastOrDefault();
                if (def != null && m.IndexOf('}', def.Index, Math.Max(0, lineStart - def.Index)) < 0) cls = def.Groups[1].Value;
            }
            if (cls == null)
            {
                var sc = Scopes.Parse(text).Where(s => s.IsClass && s.Open < lineStart && lineStart <= s.Close).OrderByDescending(s => s.Open).FirstOrDefault();
                if (sc != null) cls = sc.Name;
            }
            var todo = new Queue<string>();
            var seen = new HashSet<string>();
            if (cls != null) todo.Enqueue(cls);
            // 自分のクラスと、基底クラス(たどる数は 8 まで)
            while (todo.Count > 0 && seen.Count < 8)
            {
                string c = todo.Dequeue();
                if (!seen.Add(c)) continue;
                string src = SymbolScan.FieldType(text, c, name) != null || CallCheck.DefinesClass(text, c) ? text : classText(c);
                if (src == null) continue;
                string field = SymbolScan.FieldType(src, c, name);
                if (field != null) return Unalias(field, CppText.Mask(src) + "\n" + m);
                var bases = new Dictionary<string, HashSet<string>>();
                SymbolScan.CollectClasses(CppText.Mask(src), bases);
                HashSet<string> bs;
                if (bases.TryGetValue(c, out bs))
                    foreach (string b in bs) todo.Enqueue(b);
            }
            return null;
        }

        /// <summary>region の中の、name の宣言の型(いちばん後ろのもの)。なければ null。classLevel は、関数の外(クラスの本体は FieldType に任せる)。</summary>
        private static string LocalType(string region, string name, bool classLevel)
        {
            if (classLevel) return null;
            var re = new Regex(
                @"(?<![\w.>:])(?<type>(?:(?:const|static)\s+)*(?:::)?(?:[A-Za-z_]\w*\s*::\s*)*[A-Za-z_]\w*(?:\s*<(?>[^<>;{}]|<(?<d>)|>(?<-d>))*(?(d)(?!))>)?)" +
                @"(?<ptr>(?:\s*[&*])+\s*|\s+)" + Regex.Escape(name) + @"\b\s*(?=[;={,)\[])");
            string found = null;
            foreach (Match x in re.Matches(region))
            {
                string t = x.Groups["type"].Value.Trim();
                if (t == "return" || t == "delete" || t == "else" || t == "co_return" || t == "throw") continue;
                found = t + x.Groups["ptr"].Value.Trim().TrimEnd('&');
            }
            return found;
        }

        /// <summary>型が別名(using X = std::unique_ptr&lt;T&gt;;)なら、元の型にする。</summary>
        private static string Unalias(string type, string m)
        {
            type = type.Trim();
            if (type.IndexOf('<') >= 0 || type.EndsWith("*", StringComparison.Ordinal)) return type;
            var word = Regex.Match(type, @"(?:^|::|\s)([A-Za-z_]\w*)\s*&?$");
            if (!word.Success) return type;
            var alias = Regex.Match(m, @"\busing\s+" + word.Groups[1].Value + @"\s*=\s*([^;{}]+);");
            return alias.Success ? alias.Groups[1].Value.Trim() : type;
        }

        // ---- コンストラクター ----

        private sealed class Shape
        {
            public bool NoArgs;      // 引数を受け取るコンストラクターがない
            public bool Abstract;    // 純粋仮想関数がある
        }

        /// <summary>
        /// t のクラスの形。定義が見つからないときは null。
        /// NoArgs は、引数を受け取るコンストラクターがないと分かるときだけ true(= delete と、コピー・ムーブは数えない。
        /// 継承したコンストラクター、マクロがあるときは false)。
        /// </summary>
        private static Shape ReadShape(string t, string m, string text, Func<string, string> classText)
        {
            var parts = Regex.Match(t, @"^(?:::)?(?:[A-Za-z_]\w*\s*::\s*)*([A-Za-z_]\w*)\s*(?:<.*>)?$");
            if (!parts.Success || Regex.IsMatch(t, @"^(?:::)?std\s*::")) return null;
            string name = parts.Groups[1].Value;
            string src = CallCheck.DefinesClass(text, name) ? text : classText(name);
            if (src == null) return null;
            string sm = ReferenceEquals(src, text) ? m : CppText.Mask(src);
            var heads = Regex.Matches(sm,
                @"(?<![\w])(?<!\benum\s+)(?:class|struct)\s+(?:(?:alignas\s*\([^)]*\)|__declspec\s*\([^)]*\)|\[\[[^\]]*\]\]|[A-Z][A-Z0-9_]*_API)\s+)*" +
                name + @"\s*(?:final\s*)?(?::[^;{}]*)?\{");
            if (heads.Count != 1) return null;
            int open = heads[0].Index + heads[0].Length - 1;
            int close = FunctionScan.MatchClose(sm, open, '{', '}');
            if (close < 0) return null;
            string body = ClassPlace.Depth0(sm, open, close);
            var shape = new Shape { Abstract = Regex.IsMatch(body, @"\)\s*(?:(?:const|noexcept|override)\s*)*=\s*0\s*;") };
            if (Regex.IsMatch(body, @"\busing\s+(?:\w+\s*::\s*)*(\w+)\s*::\s*\1\s*;")) return shape;     // using Base::Base
            if (Regex.IsMatch(body, @"\b[A-Z][A-Z0-9_]{2,}\s*\(")) return shape;                           // マクロ

            foreach (Match x in Regex.Matches(body, @"(?<![\w~.:])" + name + @"\s*\("))
            {
                int p = open + x.Index + x.Length;          // body は「{」の次から始まる
                int q = FunctionScan.MatchClose(sm, p, '(', ')');
                if (q < 0) return shape;
                string ps = sm.Substring(p + 1, q - p - 1).Trim();
                if (ps.Length == 0 || ps == "void") continue;
                if (Regex.IsMatch(sm.Substring(q + 1, Math.Min(120, close - q - 1)), @"^\s*(?:noexcept\s*)?=\s*delete\b")) continue;
                // コピー・ムーブ
                if (Regex.IsMatch(ps, @"^(?:const\s+)?" + name + @"\s*(?:<[^,]*>)?\s*(?:const\s*)?&{1,2}\s*\w*$")) continue;
                return shape;
            }
            shape.NoArgs = true;
            return shape;
        }
    }
}
