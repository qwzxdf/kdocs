using System;
using System.Collections.Generic;
using System.Linq;
using System.Text.RegularExpressions;

namespace KCppAssist
{
    /// <summary>
    /// ヘッダーに宣言だけがある関数と、cpp に定義だけがある関数を見つける(左の余白の印に使う)。VS に依存しない。
    /// 引数が違うだけの組(直している途中)は、片方だけとは数えない。それは Alt+S で合わせる。
    /// </summary>
    internal static class Orphans
    {
        /// <summary>
        /// ヘッダーの宣言のうち、定義がどこにもないもの。others は、定義がありそうなファイル(cpp)の文字。
        /// 定義を作れない関数(純粋仮想・= default・constexpr・template など)は含めない。
        /// </summary>
        public static List<FunctionScan.Sig> InHeader(string header, IList<string> others)
        {
            var all = FunctionScan.ScanWithDestructors(header);
            var decls = all.Where(s => !s.HasBody && CanDefine(header, s)).ToList();
            if (decls.Count == 0) return decls;
            var defs = new List<KeyValuePair<string, FunctionScan.Sig>>();
            foreach (var s in all.Where(s => s.HasBody)) defs.Add(new KeyValuePair<string, FunctionScan.Sig>(header, s));
            foreach (string t in others)
                foreach (var s in FunctionScan.ScanWithDestructors(t).Where(s => s.HasBody || IsDefaulted(t, s))) defs.Add(new KeyValuePair<string, FunctionScan.Sig>(t, s));
            // クラスの中に本体を書いた定義は、宣言の相手ではないが、同じ名前をもう 1 つ作らないように数に入れる
            return Unpaired(header, decls, defs, (d, e) => e.Name == d.Name && e.IsConst == d.IsConst && SyncPlan.ChainScore(e.Chain, d.Chain) > 0);
        }

        /// <summary>クラスの外に書いた「Foo::~Foo() = default;」か。本体はないが、定義として数える。</summary>
        private static bool IsDefaulted(string text, FunctionScan.Sig s)
        {
            return !s.HasBody && !s.InClass && s.Class != null
                && Regex.IsMatch(CppText.Mask(text.Substring(s.Close + 1, s.End - s.Close - 1)), @"=\s*default\b");
        }

        /// <summary>cpp に、decl の「= default」の定義があるか(同じ引数のもの)。</summary>
        public static bool HasDefaulted(string header, FunctionScan.Sig decl, string cpp)
        {
            var keys = SignatureSync.KeyVariants(decl.Inner(header));
            return FunctionScan.ScanWithDestructors(cpp).Any(s => s.Name == decl.Name && IsDefaulted(cpp, s)
                && SyncPlan.ChainScore(s.Chain, decl.Chain) > 0 && SyncPlan.SameKeysAny(SignatureSync.KeyVariants(s.Inner(cpp)), keys));
        }

        /// <summary>
        /// cpp の定義のうち、ヘッダーに宣言がないもの。headers は、宣言がありそうなヘッダーの文字。
        /// sameStem は、同じ名前のヘッダー(なければ null)。クラスに属さない関数は、これがあるときだけ対象にする。
        /// </summary>
        public static List<FunctionScan.Sig> InSource(string cpp, IList<string> headers, string sameStem)
        {
            var all = FunctionScan.ScanWithDestructors(cpp);
            var scopes = Scopes.Parse(cpp);
            var classes = new HashSet<string>(headers.SelectMany(h => Scopes.Parse(h).Where(s => s.IsClass).Select(s => s.Name)));
            var defs = new List<FunctionScan.Sig>();
            foreach (var s in all.Where(s => s.HasBody && !s.InClass))
            {
                if (s.Class != null)
                {
                    string why;
                    if (classes.Contains(s.Class) && DefinitionGen.DeclarationFor(cpp, s, out why) != null) defs.Add(s);
                }
                // 同じ cpp の中で使っている自由関数は、その cpp の補助関数とみなす(static を付けていなくても出さない)
                else if (sameStem != null && FreeDeclaration(cpp, scopes, s) != null && !UsedInside(cpp, all, s)) defs.Add(s);
            }
            if (defs.Count == 0) return defs;
            var decls = new List<KeyValuePair<string, FunctionScan.Sig>>();
            foreach (string h in headers)
                foreach (var s in FunctionScan.ScanWithDestructors(h)) decls.Add(new KeyValuePair<string, FunctionScan.Sig>(h, s));
            // cpp の中の前方宣言も、宣言として数える(自分用の関数)
            foreach (var s in all.Where(s => !s.HasBody)) decls.Add(new KeyValuePair<string, FunctionScan.Sig>(cpp, s));
            return Unpaired(cpp, defs, decls, (d, e) => e.Name == d.Name && e.IsConst == d.IsConst && SyncPlan.ChainScore(e.Chain, d.Chain) > 0);
        }

        /// <summary>中に定義のない関数がある class / struct。</summary>
        public sealed class ClassGap
        {
            public int Keyword;                     // 「class」「struct」の位置(印を出す行)
            public int Open;                        // 本体の「{」の位置
            public string Name;                     // cpp の名前にするクラス(入れ子なら、いちばん外側)
            public string Namespace;                // 外側の namespace(「a::b」。なければ空)
            public List<FunctionScan.Sig> Missing;  // InHeader の結果のうち、このクラス(入れ子を含む)の中のもの
        }

        /// <summary>InHeader の結果を、class / struct ごとにまとめる。定義のない関数がないクラスは含めない。</summary>
        public static List<ClassGap> ByClass(string header, IList<FunctionScan.Sig> missing)
        {
            var result = new List<ClassGap>();
            if (missing.Count == 0) return result;
            string mask = CppText.Mask(header);
            foreach (var cls in Scopes.Parse(header).Where(s => s.IsClass && s.Name != null).OrderBy(s => s.Open))
            {
                var inside = missing.Where(s => s.Class != null && s.Open > cls.Open && s.Open < cls.Close).ToList();
                if (inside.Count == 0) continue;
                // 「template <class T> class Foo」の前の class を拾わないように、右から探す
                var key = new Regex(@"\b(?:class|struct)\b(?=[^;{}()]*?\b" + Regex.Escape(cls.Name) + @"\b)", RegexOptions.RightToLeft).Match(mask, cls.Open);
                if (!key.Success) continue;
                string name = cls.Name;
                var spaces = new List<string>();
                for (var p = cls.Parent; p != null; p = p.Parent)
                {
                    if (p.IsClass) name = p.Name;
                    else if (p.Name != null) spaces.Insert(0, p.Name);
                }
                result.Add(new ClassGap { Keyword = key.Index, Open = cls.Open, Name = name, Namespace = string.Join("::", spaces), Missing = inside });
            }
            return result;
        }

        /// <summary>
        /// decls(ヘッダーの宣言)の定義を、ヘッダーの順に cpp へ足した文字を返す。作った数を made に、作れなかった名前を failed に入れる。
        /// </summary>
        public static string AddDefinitions(string header, IList<FunctionScan.Sig> decls, string cpp, string eol, out int made, IList<string> failed)
        {
            made = 0;
            foreach (var decl in decls.OrderBy(d => d.Open))
            {
                string why;
                var edit = DefinitionGen.PlanDefinition(header, decl, cpp, eol, out why, true);
                if (edit == null) { failed.Add(decl.Name); continue; }
                cpp = cpp.Insert(edit.Position, edit.Text);
                made++;
            }
            return cpp;
        }

        /// <summary>wanted のうち、相手がいないもの。まず引数の型まで同じ相手を 1 対 1 で割り当て、次に残りを名前だけで割り当てる。</summary>
        private static List<FunctionScan.Sig> Unpaired(string text, List<FunctionScan.Sig> wanted, List<KeyValuePair<string, FunctionScan.Sig>> pool,
            Func<FunctionScan.Sig, FunctionScan.Sig, bool> sameName)
        {
            var used = new bool[pool.Count];
            var left = new List<FunctionScan.Sig>();
            foreach (var w in wanted)
            {
                var keys = SignatureSync.KeyVariants(w.Inner(text));
                int hit = -1;
                for (int i = 0; i < pool.Count && hit < 0; i++)
                    if (!used[i] && sameName(w, pool[i].Value) && SyncPlan.SameKeysAny(SignatureSync.KeyVariants(pool[i].Value.Inner(pool[i].Key)), keys)) hit = i;
                if (hit >= 0) used[hit] = true; else left.Add(w);
            }
            var result = new List<FunctionScan.Sig>();
            foreach (var w in left)
            {
                int hit = -1;
                for (int i = 0; i < pool.Count && hit < 0; i++)
                    if (!used[i] && sameName(w, pool[i].Value)) hit = i;
                if (hit >= 0) used[hit] = true; else result.Add(w);
            }
            return result;
        }

        /// <summary>def の名前が、同じ名前の定義と宣言の外で使われているか(呼び出し・関数ポインター)。</summary>
        private static bool UsedInside(string cpp, List<FunctionScan.Sig> all, FunctionScan.Sig def)
        {
            var same = all.Where(s => s.Name == def.Name).ToList();
            foreach (Match x in Regex.Matches(CppText.Mask(cpp), @"(?<![\w.>:])" + def.Name + @"(?!\w)"))
                if (!same.Any(s => x.Index >= s.PrefixStart && x.Index <= s.End)) return true;
            return false;
        }

        private static bool CanDefine(string header, FunctionScan.Sig s)
        {
            // 「std::string name(\"x\");」のような、かっこで初期化する変数は関数ではない
            string inner = s.Inner(header).TrimStart();
            if (inner.Length > 0 && (char.IsDigit(inner[0]) || inner[0] == '"' || inner[0] == '\'' || inner[0] == '-')) return false;
            string before = header.Substring(s.PrefixStart, Math.Max(0, s.NameStart - s.PrefixStart));
            if (before.Contains("dllimport") || Regex.IsMatch(before, "extern\\s+\"C\"")) return false;
            string why;
            return DefinitionGen.PlanDefinition(header, s, "", "\n", out why) != null;
        }

        private static readonly Regex EntryPoint = new Regex(@"^(?:main|wmain|_tmain|WinMain|wWinMain|_tWinMain|DllMain)$", RegexOptions.Compiled);

        /// <summary>クラスに属さない関数の定義から、ヘッダーに書く宣言を作る。そのファイルの中だけの関数(static・無名 namespace)や main などは null。</summary>
        public static string FreeDeclaration(string cpp, FunctionScan.Sig def)
        {
            return FreeDeclaration(cpp, Scopes.Parse(cpp), def);
        }

        private static string FreeDeclaration(string cpp, List<Scopes.Scope> scopes, FunctionScan.Sig def)
        {
            if (!def.HasBody || def.InClass || def.Class != null || EntryPoint.IsMatch(def.Name)) return null;
            if (scopes.Any(s => !s.IsClass && s.Name == null && s.Open < def.Open && def.Open < s.Close)) return null;   // 無名 namespace
            string before = CppText.Mask(cpp).Substring(def.PrefixStart, Math.Max(0, def.NameStart - def.PrefixStart));
            if (Regex.IsMatch(before, @"\b(?:static|inline|constexpr|consteval|template|typedef|using|friend)\b|[<]\s*$|::\s*$")) return null;
            // 「#include <x>」の行などを、戻り値の型に混ぜない
            int from = def.PrefixStart;
            var directive = Regex.Matches(before, @"(?m)^[ \t]*#[^\r\n]*\r?\n?").Cast<Match>().LastOrDefault();
            if (directive != null) from += directive.Index + directive.Length;
            string head = cpp.Substring(from, def.BodyOpen - from);
            head = Regex.Replace(head, @"/\*.*?\*/|//[^\r\n]*", " ", RegexOptions.Singleline);
            head = Regex.Replace(head, @"\s+", " ").Trim();
            return head.Length == 0 ? null : head + ";";
        }

        /// <summary>自由関数の宣言を、ヘッダーの同じ namespace の末尾に足す編集。namespace がなければ、ファイルの末尾(インクルード ガードの #endif より前)に作る。</summary>
        public static DefinitionGen.Edit PlanFreeDeclaration(string header, FunctionScan.Sig def, string declaration, string eol)
        {
            var box = Scopes.Parse(header).Where(s => !s.IsClass && s.Name != null && s.Chain().SequenceEqual(def.Chain))
                .OrderByDescending(s => s.Open).FirstOrDefault();
            if (def.Chain.Count > 0 && box != null)
            {
                int last = box.Close - 1;
                while (last > box.Open && char.IsWhiteSpace(header[last])) last--;
                int lineStart = header.LastIndexOf('\n', last) + 1;
                int n = lineStart;
                while (n < header.Length && (header[n] == ' ' || header[n] == '\t')) n++;
                string indent = last == box.Open ? "" : header.Substring(lineStart, n - lineStart);
                return new DefinitionGen.Edit { Position = last + 1, Text = eol + eol + indent + declaration };
            }
            var guard = Regex.Match(header, @"(?m)^[ \t]*#[ \t]*endif[^\r\n]*\s*\z");
            bool isGuard = guard.Success && Regex.IsMatch(header, @"(?m)^[ \t]*#[ \t]*ifndef\b");
            string body = def.Chain.Count == 0 ? declaration
                : "namespace " + string.Join("::", def.Chain) + " {" + eol + eol + declaration + eol + eol + "}";
            if (isGuard) return new DefinitionGen.Edit { Position = guard.Index, Text = body + eol + eol };
            string sep = header.Length == 0 ? "" : header.EndsWith("\n") ? eol : eol + eol;
            return new DefinitionGen.Edit { Position = header.Length, Text = sep + body + eol };
        }
    }
}
