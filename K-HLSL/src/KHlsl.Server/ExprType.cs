using System;
using System.Collections.Generic;
using System.Linq;
using System.Text.RegularExpressions;

namespace KHlsl.Server
{
    /// <summary>「.」の左にある式の型を求める。かっこ、関数やメソッドの呼び出し、キャスト、四則演算をまたいで辿る。</summary>
    internal sealed partial class Server
    {
        private static readonly Regex RxShape = new Regex(@"^(?<s>bool|int|uint|dword|half|float|double|min\d+(?:float|uint|int)|(?:u?int|float)\d+_t)(?:(?<r>[1-4])(?:x(?<c>[1-4]))?)?$", RegexOptions.Compiled);
        private static readonly HashSet<string> NotCallee = new HashSet<string> { "if", "while", "for", "switch", "return", "else", "do", "case", "in", "out", "inout" };

        /// <summary>メンバーを持つ、組み込みの構造体。</summary>
        private static readonly Dictionary<string, string[]> BuiltinMembers = new Dictionary<string, string[]>
        {
            { "RayDesc", new[] { "float3 Origin", "float TMin", "float3 Direction", "float TMax" } },
            { "BuiltInTriangleIntersectionAttributes", new[] { "float2 barycentrics" } },
            { "InputPatch", new[] { "uint Length" } },
            { "OutputPatch", new[] { "uint Length" } },
        };

        /// <summary>数値の型の形。スカラーは R = C = 0、ベクターは C = 0。</summary>
        private sealed class Shape
        {
            public string S; public int R, C;
            public override string ToString() { return S + (R > 0 ? R.ToString() : "") + (C > 0 ? "x" + C : ""); }
        }

        private static Shape ShapeOf(string type)
        {
            var m = type == null ? null : RxShape.Match(type);
            if (m == null || !m.Success) return null;
            return new Shape { S = m.Groups["s"].Value, R = m.Groups["r"].Success ? m.Groups["r"].Value[0] - '0' : 0, C = m.Groups["c"].Success ? m.Groups["c"].Value[0] - '0' : 0 };
        }

        private static string Make(string s, int r, int c) { return new Shape { S = s, R = r, C = c }.ToString(); }

        /// <summary>別名と、vector&lt;float, 3&gt; のような書き方を、float3 の形にそろえる。</summary>
        private static string Normalize(string type, List<Sym> syms)
        {
            if (type == null) return null;
            type = Regex.Replace(ResolveAlias(Regex.Replace(type, @"\s+", ""), syms) ?? "", @"^(const|static|precise|unsigned|row_major|column_major)\s+", "");
            if (type == "vector") return "float4";
            if (type == "matrix") return "float4x4";
            var v = Regex.Match(type, @"^vector<(\w+),([1-4])>$");
            if (v.Success) return v.Groups[1].Value + v.Groups[2].Value;
            var x = Regex.Match(type, @"^matrix<(\w+),([1-4]),([1-4])>$");
            if (x.Success) return x.Groups[1].Value + x.Groups[2].Value + "x" + x.Groups[3].Value;
            return type;
        }

        private bool IsTypeName(string name, List<Sym> syms)
        {
            return _db.TypeByName.ContainsKey(name) || RxShape.IsMatch(name)
                || syms.Any(s => s.Name == name && (s.Kind == SymKind.Struct || s.Kind == SymKind.TypeAlias || s.Kind == SymKind.Enum));
        }

        /// <summary>m[..dot) の末尾の式の型。分からなければ null。</summary>
        private string ExprType(string m, int dot, int caret, List<Sym> syms)
        {
            int start = ExprStart(m, dot, syms);
            if (start < 0) return null;
            return new ExprParser(this, m.Substring(start, dot - start), caret, syms).Whole();
        }

        private static int BackSpace(string m, int i) { while (i >= 0 && char.IsWhiteSpace(m[i])) i--; return i; }

        /// <summary>m[i] の閉じかっこに対応する、開きかっこの位置。文の区切りに当たったら -1。</summary>
        private static int BackMatch(string m, int i)
        {
            int d = 0;
            for (; i >= 0; i--)
            {
                char c = m[i];
                if (c == ')' || c == ']') d++;
                else if (c == '(' || c == '[') { if (--d == 0) return i; }
                else if (c == ';' || c == '{' || c == '}') return -1;
            }
            return -1;
        }

        /// <summary>dot の左にある式(a.b[3].F(x) など)の先頭の位置。</summary>
        private int ExprStart(string m, int dot, List<Sym> syms)
        {
            int i = dot - 1;
            while (true)
            {
                i = BackSpace(m, i);
                if (i < 0) return -1;
                if (m[i] == ']') { i = BackMatch(m, i); if (i < 0) return -1; i--; continue; }
                int start = -1;
                if (m[i] == ')')
                {
                    start = BackMatch(m, i);
                    if (start < 0) return -1;
                    i = BackSpace(m, start - 1);
                    if (i >= 0 && m[i] == '>')
                    {
                        // Texture2D<float4>(…) や Load<T>(…)。比較の > とは、< までの中身と、その前の名前で見分ける
                        int d = 0, k = i;
                        for (; k >= 0; k--)
                        {
                            if (m[k] == '>') d++;
                            else if (m[k] == '<') { if (--d == 0) break; }
                            else if (!IsIdent(m[k]) && !char.IsWhiteSpace(m[k]) && m[k] != ',' && m[k] != ':') { k = -1; break; }
                        }
                        int e = k < 0 ? -1 : BackSpace(m, k - 1), b = e;
                        while (b >= 0 && IsIdent(m[b])) b--;
                        if (e < 0 || b == e) return start;
                        int p = BackSpace(m, b);
                        if (!IsTypeName(m.Substring(b + 1, e - b), syms) && !(p >= 0 && m[p] == '.')) return start;
                        i = e;
                    }
                }
                if (i < 0 || !IsIdent(m[i])) return start;
                int end = i;
                while (i >= 0 && (IsIdent(m[i]) || m[i] == ':' && (i > 0 && m[i - 1] == ':' || m[i + 1] == ':'))) i--;
                if (start >= 0 && NotCallee.Contains(m.Substring(i + 1, end - i))) return start;
                start = i + 1;
                int prev = BackSpace(m, i);
                if (prev < 0 || m[prev] != '.') return start;
                i = prev - 1;
            }
        }

        /// <summary>caret から見える変数。ローカルは、caret より前の宣言のうち一番近いものを選ぶ。</summary>
        private static Sym FindVar(string name, int caret, List<Sym> syms)
        {
            Sym local = null, global = null, member = null;
            foreach (var s in syms)
            {
                if (s.Kind != SymKind.Variable || s.Name != name) continue;
                if (s.Local)
                {
                    if (s.ScopeStart <= caret && caret <= s.ScopeEnd && s.Offset < caret && (local == null || s.Offset > local.Offset)) local = s;
                }
                else if (s.Container == null || syms.Any(x => x.Name == s.Container && x.Kind != SymKind.Struct)) global = global ?? s;
                else member = member ?? s;
            }
            return local ?? global ?? member;
        }

        /// <summary>添字の先の型。</summary>
        private static string ElementOf(string type, List<Sym> syms)
        {
            var sh = ShapeOf(type);
            if (sh != null) return sh.C > 0 ? Make(sh.S, sh.C, 0) : sh.S;
            string b = BaseType(type);
            if (b != null && (b.Contains("Buffer") || b.Contains("Texture") || b.EndsWith("Patch", StringComparison.Ordinal)))
                return Normalize(InnerType(type) ?? (b.Contains("Texture") ? "float4" : null), syms);
            return type;
        }

        private static string Unwrap(string type, List<Sym> syms)
        {
            string b = BaseType(type);
            return b == "ConstantBuffer" || b == "TextureBuffer" ? Normalize(InnerType(type), syms) : type;
        }

        private static string Combine(string a, string b)
        {
            Shape x = ShapeOf(a), y = ShapeOf(b);
            if (x == null || y == null)
            {
                var k = x ?? y;
                return k != null && k.R > 0 ? k.ToString() : null;
            }
            string s = Rank(x.S) >= Rank(y.S) ? x.S : y.S;
            if (x.R == 0) return Make(s, y.R, y.C);
            if (y.R == 0) return Make(s, x.R, x.C);
            if (x.C > 0 || y.C > 0) { var mx = x.C > 0 ? x : y; return Make(s, mx.R, mx.C); }
            return Make(s, Math.Min(x.R, y.R), 0);
        }

        private static int Rank(string s)
        {
            return s == "bool" ? 0 : s == "double" || s == "float64_t" ? 5 : s == "float" || s == "float32_t" ? 4 : s.Contains("float") || s == "half" ? 3 : s.StartsWith("u", StringComparison.Ordinal) || s == "dword" ? 2 : 1;
        }

        private sealed class ExprParser
        {
            private static readonly Regex RxTok = new Regex(@"\G\s*(?<t>(?:\d+\.?\d*|\.\d+)(?:[eE][+-]?\d+)?\w*|[A-Za-z_]\w*(?:::\w+)*|<<|>>|<=|>=|==|!=|&&|\|\||[^\s])", RegexOptions.Compiled);
            private readonly Server _s;
            private readonly List<Sym> _syms;
            private readonly int _caret;
            private readonly List<string> _t = new List<string>();
            private int _i;

            public ExprParser(Server s, string text, int caret, List<Sym> syms)
            {
                _s = s; _caret = caret; _syms = syms;
                for (var m = RxTok.Match(text); m.Success; m = m.NextMatch()) _t.Add(m.Groups["t"].Value);
            }

            private string Cur { get { return _i < _t.Count ? _t[_i] : ""; } }
            private string At(int k) { return k < _t.Count ? _t[k] : ""; }
            private bool Eat(string x) { if (Cur != x) return false; _i++; return true; }

            public string Whole()
            {
                string t = Unary();
                return _i >= _t.Count ? t : null;
            }

            private string Ternary()
            {
                string a = Binary(0);
                if (!Eat("?")) return a;
                string b = Ternary();
                if (!Eat(":")) return b;
                string c = Ternary();
                return Combine(b, c) ?? b ?? c;
            }

            private static int Prec(string op)
            {
                switch (op)
                {
                    case "||": return 1; case "&&": return 2;
                    case "|": return 3; case "^": return 4; case "&": return 5;
                    case "==": case "!=": return 6;
                    case "<": case ">": case "<=": case ">=": return 7;
                    case "<<": case ">>": return 8;
                    case "+": case "-": return 9;
                    case "*": case "/": case "%": return 10;
                    default: return -1;
                }
            }

            private string Binary(int min)
            {
                string a = Unary();
                while (true)
                {
                    string op = Cur;
                    int p = Prec(op);
                    if (p < 0 || p < min) return a;
                    _i++;
                    string b = Binary(p + 1);
                    string r = Combine(a, b);
                    if (p <= 2 || p == 6 || p == 7) { var sh = ShapeOf(r); r = sh == null ? "bool" : Make("bool", sh.R, sh.C); }
                    a = r;
                }
            }

            private string Unary()
            {
                string t = Cur;
                if (t == "-" || t == "+" || t == "~") { _i++; return Unary(); }
                if (t == "!") { _i++; var sh = ShapeOf(Unary()); return sh == null ? "bool" : Make("bool", sh.R, sh.C); }
                // (float3)x のようなキャスト
                if (t == "(")
                {
                    int save = _i;
                    _i++;
                    string cast = TypeName();
                    if (cast != null && Eat(")") && _i < _t.Count && (Cur == "(" || Cur == "-" || char.IsLetterOrDigit(Cur[0]) || Cur[0] == '_'))
                    {
                        Unary();
                        return cast;
                    }
                    _i = save;
                }
                return Postfix();
            }

            /// <summary>現在位置に型名があれば読む。なければ、位置を戻して null。</summary>
            private string TypeName()
            {
                int save = _i;
                while (Cur == "const" || Cur == "unsigned") _i++;
                string n = Cur;
                if (n.Length == 0 || !_s.IsTypeName(n, _syms)) { _i = save; return null; }
                _i++;
                return Normalize(n + TemplateArgs(), _syms);
            }

            /// <summary>&lt;…&gt; を読んで返す。型の引数の形でなければ、読まずに空文字を返す。</summary>
            private string TemplateArgs()
            {
                if (Cur != "<") return "";
                int d = 0, k = _i;
                string r = "";
                for (; k < _t.Count; k++)
                {
                    string x = _t[k];
                    if (x == "<") d++;
                    else if (x == ">") d--;
                    else if (x == ">>") d -= 2;
                    else if (x != "," && !char.IsLetterOrDigit(x[0]) && x[0] != '_') return "";
                    r += x;
                    if (d <= 0) { _i = k + 1; return r; }
                }
                return "";
            }

            /// <summary>( から ) までを読んで、引数の型を返す。</summary>
            private List<string> Args(string close)
            {
                var res = new List<string>();
                _i++;
                while (_i < _t.Count && Cur != close)
                {
                    int before = _i;
                    res.Add(Unwrap(Ternary(), _syms));
                    // 読めない書き方は、次の区切りまで飛ばす
                    int d = 0;
                    while (_i < _t.Count && !(d == 0 && (Cur == "," || Cur == close)))
                    {
                        if (Cur == "(" || Cur == "[" || Cur == "{") d++;
                        else if (Cur == ")" || Cur == "]" || Cur == "}") { if (d == 0) return res; d--; }
                        res[res.Count - 1] = null;
                        _i++;
                    }
                    Eat(",");
                    if (_i == before) break;
                }
                Eat(close);
                return res;
            }

            private string Postfix()
            {
                string type; int dims = 0;
                string t = Cur;
                if (t.Length == 0) return null;
                if (t == "(")
                {
                    var a = Args(")");
                    type = a.Count > 0 ? a[a.Count - 1] : null;
                }
                else if (char.IsDigit(t[0]) || t[0] == '.' && t.Length > 1)
                {
                    _i++;
                    bool hex = t.StartsWith("0x", StringComparison.OrdinalIgnoreCase);
                    type = !hex && (t.IndexOfAny(new[] { '.', 'f', 'F', 'h', 'H', 'e', 'E' }) >= 0) ? "float" : t.EndsWith("u", StringComparison.OrdinalIgnoreCase) ? "uint" : "int";
                }
                else if (char.IsLetter(t[0]) || t[0] == '_')
                {
                    // 型と同じ名前の変数(Texture2D<float4> Texture; など)は、変数として読む
                    type = At(_i + 1) != "(" && At(_i + 1) != "<" && FindVar(t, _caret, _syms) != null ? null : TypeName();
                    if (type != null)
                    {
                        if (Cur == "(") Args(")");
                    }
                    else
                    {
                        _i++;
                        if (Cur == "(") type = CallType(t, Args(")"));
                        else if (t == "true" || t == "false") type = "bool";
                        else
                        {
                            var v = FindVar(t, _caret, _syms);
                            type = v == null ? null : Normalize(v.Type, _syms);
                            dims = v == null ? 0 : v.Dims;
                        }
                    }
                }
                else return null;

                while (true)
                {
                    if (Cur == "[")
                    {
                        Args("]");
                        if (dims > 0) dims--; else type = ElementOf(type, _syms);
                    }
                    else if (Cur == "." && _i + 1 < _t.Count)
                    {
                        type = Unwrap(type, _syms);
                        string name = At(_i + 1);
                        _i += 2;
                        string targ = TemplateArgs();
                        if (Cur == "(") { Args(")"); type = MethodType(type, name, targ); dims = 0; }
                        else type = MemberType(type, name, out dims);
                    }
                    else break;
                }
                return Unwrap(type, _syms);
            }

            private string MemberType(string type, string name, out int dims)
            {
                dims = 0;
                if (type == null) return null;
                var sh = ShapeOf(type);
                if (sh != null)
                {
                    int n = sh.C > 0 ? name.Count(c => c == '_') : name.Length;
                    return n < 1 || n > 4 ? null : Make(sh.S, n == 1 ? 0 : n, 0);
                }
                string b = BaseType(type);
                var mem = _syms.FirstOrDefault(s => s.Kind == SymKind.Variable && !s.Local && s.Container == b && s.Name == name);
                if (mem == null)
                {
                    string[] builtin;
                    string hit = BuiltinMembers.TryGetValue(b, out builtin) ? builtin.FirstOrDefault(x => x.EndsWith(" " + name, StringComparison.Ordinal)) : null;
                    return hit == null ? null : hit.Split(' ')[0];
                }
                dims = mem.Dims;
                return Normalize(mem.Type, _syms);
            }

            private string MethodType(string type, string name, string targ)
            {
                if (type == null) return null;
                string b = BaseType(type);
                var f = _syms.FirstOrDefault(s => s.Kind == SymKind.Function && s.Container == b && s.Name == name);
                if (f != null) return Normalize(f.Type, _syms);
                var d = _s._db.MethodsOf(b).FirstOrDefault(x => x.n == name);
                if (d == null) return null;
                if (targ.Length > 2) return Normalize(targ.Substring(1, targ.Length - 2), _syms);
                string inner = Normalize(InnerType(type) ?? (b.Contains("Texture") ? "float4" : null), _syms);
                string r = ReturnOf(d.s[0], name);
                if (r == null) return null;
                if (r == "T")
                {
                    // Gather は、1 成分を 4 テクセルぶん返す
                    var sh = ShapeOf(inner);
                    return name.StartsWith("Gather", StringComparison.Ordinal) && sh != null ? Make(sh.S, 4, 0) : inner;
                }
                return Normalize(r.Replace("<T>", "<" + inner + ">"), _syms);
            }

            private static string ReturnOf(string sig, string name)
            {
                int p = sig.IndexOf(name + "(", StringComparison.Ordinal);
                return p <= 0 ? null : sig.Substring(0, p).Replace("static ", "").Trim();
            }

            private string CallType(string name, List<string> args)
            {
                var user = _syms.Where(s => s.Kind == SymKind.Function && s.Name == name && (s.Container == null || name.Contains("::"))).ToList();
                if (user.Count > 0)
                    return Normalize((user.FirstOrDefault(s => (string.IsNullOrEmpty(s.Params) ? 0 : s.Params.Split(',').Length) == args.Count) ?? user[0]).Type, _syms);
                Shape a = args.Count > 0 ? ShapeOf(args[0]) : null, b = args.Count > 1 ? ShapeOf(args[1]) : null;
                if (name == "mul")
                {
                    if (a == null || b == null) return null;
                    string s = Rank(a.S) >= Rank(b.S) ? a.S : b.S;
                    if (a.R == 0 || b.R == 0) return Combine(args[0], args[1]);
                    if (a.C == 0 && b.C == 0) return s;             // ベクター同士は内積
                    if (a.C == 0) return Make(s, b.C, 0);           // 行ベクトル × 行列
                    if (b.C == 0) return Make(s, a.R, 0);           // 行列 × 列ベクトル
                    return Make(s, a.R, b.C);
                }
                if (name == "transpose") return a == null || a.C == 0 ? args.FirstOrDefault() : Make(a.S, a.C, a.R);
                Db.Func f;
                if (!_s._db.IntrinsicByName.TryGetValue(name, out f)) return null;
                // lerp(float3, float3, 0.5) のように混ざるときは、全部の引数から次元を決める
                string wide = args.Count > 0 ? args.Aggregate((x, y) => Combine(x, y) ?? x ?? y) : null;
                foreach (bool strict in new[] { true, false })
                    foreach (var sig in f.s)
                    {
                        string r = ReturnOf(sig, name);
                        if (r == null) continue;
                        if (r.Length > 1) { if (!Regex.IsMatch(sig, @"\b[TFIU]\b") || f.s.Count == 1) return Normalize(r, _syms); }
                        var types = args.Select(x => x == null || ShapeOf(x) == null ? null : name.StartsWith("Interlocked", StringComparison.Ordinal) ? x : wide).ToList();
                        string sub = Substitute(sig, types, strict);
                        r = sub == null ? null : ReturnOf(sub, name);
                        if (r != null && r.Length > 1) return Normalize(r, _syms);
                    }
                return null;
            }
        }
    }
}
