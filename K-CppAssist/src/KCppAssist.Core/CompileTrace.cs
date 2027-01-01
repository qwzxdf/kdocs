using System;
using System.Collections.Generic;
using System.IO;
using System.Text;
using System.Text.RegularExpressions;

namespace KCppAssist
{
    /// <summary>
    /// ビルドの出力(cl / MSBuild)から、エラーごとの「コンパイル中の呼び出し履歴」を組み立てる。
    /// cl は、どのテンプレート・constexpr 関数を通ってそこへ来たかを、エラーの下の字下げした行に、古い順で書く。
    /// それを、デバッガーの呼び出し履歴と同じ向き(いちばん上がエラーの場所、下が自分の呼び出し)に並べ直す。
    /// </summary>
    internal static class CompileTrace
    {
        public enum FrameKind { Function, Type, Reason, Code }

        public sealed class Frame
        {
            public FrameKind Kind;
            public string Name = "";        // 短くした名前。Code(自分のコードの、どの関数の中か)は、まだ分からないので空
            public string Full = "";        // cl が書いたとおりの名前(with [ … ] は置き換え済み)
            public string File = "";
            public int Line, Column;
            public bool External;           // 標準ライブラリ・Windows SDK・vcpkg のファイル
        }

        public sealed class Error
        {
            public string Code = "", Message = "", File = "", Project = "", Detail = "";
            public string Source = "";      // コンパイルしていた cpp の名前(ヘッダーの中のエラーのとき)
            public int Line, Column;
            public bool Warning;
            public List<Frame> Frames = new List<Frame>();      // 上がエラーの場所
        }

        private sealed class Node
        {
            public int Indent, Line, Column;
            public bool Flat;               // 「パス(行,列): note: 文」の形(字下げがない)
            public string File, Text = "";
            public List<Dictionary<string, string>> With = new List<Dictionary<string, string>>();     // with [ … ] and [ … ] の 1 組ずつ
        }

        private sealed class State
        {
            public Error Error;
            public List<Node> Nodes = new List<Node>();
            public List<Dictionary<string, string>> With = new List<Dictionary<string, string>>();     // エラーの文そのものに付く with
            public bool InWith;
        }

        private static readonly Regex Prefix = new Regex(@"^(\d+)>", RegexOptions.Compiled);
        private static readonly Regex Head = new Regex(@"^\s*(?<f>[^\s(].*?)\((?<l>\d+)(?:,(?<c>\d+))?(?:,\d+(?:,\d+)?)?\)\s*:\s*(?:fatal\s+)?(?<k>error|warning)\s+(?<n>[A-Z]+\d+)\s*:(?<gap>\s*)(?<m>.*)$", RegexOptions.Compiled);
        private static readonly Regex Place = new Regex(@"^(?<i>\s*)(?<f>[^\s(].*?)\((?<l>\d+)(?:,(?<c>\d+))?\)\s*:\s*(?:(?<note>note)\s*:)?\s*(?<m>.*)$", RegexOptions.Compiled);
        private static readonly Regex Proj = new Regex(@"\s*\[(?<p>[^\[\]]*\.(?:vcxproj|csproj|proj|metaproj)(?:::[^\]]*)?)\]\s*$", RegexOptions.Compiled | RegexOptions.IgnoreCase);
        private static readonly Regex TemplateHeader = new Regex(@"インスタンス化\s*コンテキスト|template instantiation context", RegexOptions.Compiled | RegexOptions.IgnoreCase);
        private static readonly Regex EvalHeader = new Regex(@"評価の\s*呼び出し履歴|call stack of the evaluation|evaluation call stack", RegexOptions.Compiled | RegexOptions.IgnoreCase);
        private static readonly Regex TemplateFrame = new Regex(@"インスタンス化.*(?:参照|リファレンス)|see reference to .*instantiation|while compiling", RegexOptions.Compiled | RegexOptions.IgnoreCase | RegexOptions.Singleline);
        private static readonly Regex EvalFrame = new Regex(@"の評価中|while evaluating", RegexOptions.Compiled | RegexOptions.IgnoreCase);
        // 「… の可能性があります」は、候補の関数の案内。原因ではないので、エラーの説明には使わない
        private static readonly Regex Candidate = new Regex(@"の可能性があります|^\s*または\s|\bcould be\b|^\s*or\s", RegexOptions.Compiled | RegexOptions.IgnoreCase);
        private static readonly Regex SeeAlso = new Regex(@"(?:宣言|定義)を(?:確認|参照)してください|see (?:declaration|definition) of", RegexOptions.Compiled | RegexOptions.IgnoreCase);
        private static readonly Regex Concept = new Regex(@"^\s*(?:概念|the concept|concept)\b?.*'", RegexOptions.Compiled | RegexOptions.IgnoreCase);

        /// <summary>ビルドの出力の全文を読む。同じエラーが複数の cpp から出たときは、最初の 1 つだけ残す。</summary>
        public static List<Error> Parse(string output)
        {
            var result = new List<Error>();
            if (string.IsNullOrEmpty(output)) return result;
            var seen = new HashSet<string>(StringComparer.OrdinalIgnoreCase);
            var states = new Dictionary<string, State>(StringComparer.Ordinal);     // 並列ビルドは「1>」「2>」の行が混ざるので、番号ごとに読む
            foreach (string raw in output.Split('\n'))
            {
                string line = raw.TrimEnd('\r');
                string id = "";
                Match p = Prefix.Match(line);
                if (p.Success) { id = p.Groups[1].Value; line = line.Substring(p.Length); }
                State s;
                if (!states.TryGetValue(id, out s)) states[id] = s = new State();
                if (line.Trim().Length == 0) continue;

                Match h = Head.Match(line);
                if (h.Success)
                {
                    if (ContinuesMessage(s, h)) continue;
                    Finish(s, result, seen);
                    s.Error = StartError(h);
                    continue;
                }
                if (s.Error == null) continue;
                if (!AddLine(s, line)) Finish(s, result, seen);
            }
            foreach (State s in states.Values) Finish(s, result, seen);
            return result;
        }

        /// <summary>
        /// エラーの文が複数行のとき、MSBuild は 2 行目からにも「パス(行,列): error C2440:」を付ける。その行なら、前のエラーに足して true。
        /// 「with」「[」「_Ty=Foo」「]」が 1 行ずつ来る形と、改行の入った static_assert の文がある。
        /// </summary>
        private static bool ContinuesMessage(State s, Match h)
        {
            Error e = s.Error;
            if (e == null || s.Nodes.Count > 0 || h.Groups["n"].Value != e.Code || Int(h.Groups["l"]) != e.Line || Int(h.Groups["c"]) != e.Column) return false;
            string project, t = Message(h, out project);
            if (!string.Equals(Absolute(h.Groups["f"].Value.Trim(), project), e.File, StringComparison.OrdinalIgnoreCase)) return false;
            if (WithLine(s, s.With, t)) return true;
            bool open = e.Message.Split('\'').Length % 2 == 0;       // '…' が閉じていない
            if (!open && h.Groups["gap"].Length < 2) return false;
            e.Message += " " + t;
            return true;
        }

        /// <summary>with [ _Ty=Foo ] and [ _Ty=Bar ] を 1 行ずつ読む。その一部でなければ false。</summary>
        private static bool WithLine(State s, List<Dictionary<string, string>> with, string t)
        {
            if (t == "with" || (t == "and" && with.Count > 0)) { with.Add(new Dictionary<string, string>(StringComparer.Ordinal)); s.InWith = true; return true; }
            if (!s.InWith) return false;
            if (t == "[") return true;
            if (t == "]" || t == "],") { s.InWith = false; return true; }
            int eq = t.IndexOf('=');
            if (eq > 0) with[with.Count - 1][t.Substring(0, eq).Trim()] = t.Substring(eq + 1).Trim().TrimEnd(',');
            return true;
        }

        private static string Message(Match h, out string project)
        {
            string message = h.Groups["m"].Value.Trim();
            project = "";
            Match pj = Proj.Match(message);
            if (pj.Success) { project = pj.Groups["p"].Value; message = message.Substring(0, pj.Index); }
            return message;
        }

        private static Error StartError(Match h)
        {
            string project, message = Message(h, out project);
            var e = new Error
            {
                Code = h.Groups["n"].Value,
                Warning = h.Groups["k"].Value == "warning",
                Message = message,
                Project = project,
                Line = Int(h.Groups["l"]),
                Column = Int(h.Groups["c"]),
            };
            e.File = Absolute(h.Groups["f"].Value.Trim(), project);
            return e;
        }

        /// <summary>エラーの続きの行を足す。続きでなければ false。</summary>
        private static bool AddLine(State s, string line)
        {
            Match m = Place.Match(line);
            bool indented = line[0] == ' ' || line[0] == '\t';
            if (m.Success && (indented || m.Groups["note"].Success))
            {
                s.InWith = false;
                s.Nodes.Add(new Node
                {
                    Indent = m.Groups["i"].Length,
                    Flat = m.Groups["note"].Success,
                    File = Absolute(m.Groups["f"].Value.Trim(), s.Error.Project),
                    Line = Int(m.Groups["l"]),
                    Column = Int(m.Groups["c"]),
                    Text = m.Groups["m"].Value.Trim(),
                });
                return true;
            }
            if (!indented) return false;
            string t = line.Trim();
            if (s.Nodes.Count == 0)
            {
                if (WithLine(s, s.With, t)) return true;
                if (t[0] == '(' && Quoted(t).Length > 0) s.Error.Source = Quoted(t);       // 「(ソース ファイル 'a.cpp' をコンパイルしています)」
                return true;
            }
            Node last = s.Nodes[s.Nodes.Count - 1];
            if (WithLine(s, last.With, t)) return true;
            last.Text = last.Text.Length == 0 ? t : last.Text + " " + t;
            return true;
        }

        private static void Finish(State s, List<Error> result, HashSet<string> seen)
        {
            Error e = s.Error;
            var nodes = s.Nodes;
            var with = s.With;
            s.Error = null; s.Nodes = new List<Node>(); s.With = new List<Dictionary<string, string>>(); s.InWith = false;
            if (e == null) return;
            e.Message = Expand(e.Message, with);
            BuildFrames(e, nodes);
            if (e.Warning && e.Frames.Count < 2) return;        // 警告は、履歴があるものだけ
            if (seen.Add(e.Code + "|" + e.File + "|" + e.Line + "|" + e.Column + "|" + e.Message + "|" + Signature(e))) result.Add(e);
        }

        private static string Signature(Error e)
        {
            var sb = new StringBuilder();
            foreach (Frame f in e.Frames) sb.Append(f.File).Append(':').Append(f.Line).Append(f.Full).Append(';');
            return sb.ToString();
        }

        private static void BuildFrames(Error e, List<Node> nodes)
        {
            string topFile = e.File; int topLine = e.Line, topColumn = e.Column;
            int header = nodes.FindIndex(n => EvalHeader.IsMatch(n.Text));
            bool eval = header >= 0;
            if (!eval) header = nodes.FindIndex(n => TemplateHeader.IsMatch(n.Text));
            var chain = header >= 0 ? Chain(nodes, header, eval ? EvalFrame : TemplateFrame) : new List<Node>();

            if (eval && chain.Count > 0 && header > 0)
            {
                // 評価が止まった本当の場所は、エラーの行(外側の式)ではなく、見出しの直前の行に書かれる
                Node at = nodes[header - 1];
                topFile = at.File; topLine = at.Line; topColumn = at.Column;
                e.Detail = at.Text;
            }
            else e.Detail = Cause(nodes, header < 0 ? nodes.Count : header);

            if (chain.Count == 0) AddConceptPath(e, nodes, ref topFile, ref topLine, ref topColumn);

            // cl の 1 行は「場所 = 呼び出した側、名前 = 呼び出された側」。呼び出し履歴の 1 行は「その関数の中の、今いる場所」なので、1 つずらす
            for (int i = chain.Count - 1; i >= 0; i--)
            {
                Node n = chain[i];
                string full = Quoted(Expand(n.Text, n.With));
                e.Frames.Add(Make(full.EndsWith(")", StringComparison.Ordinal) || full.IndexOf('(') >= 0 ? FrameKind.Function : FrameKind.Type, ShortName(full), full, topFile, topLine, topColumn));
                topFile = n.File; topLine = n.Line; topColumn = n.Column;
            }
            e.Frames.Add(Make(FrameKind.Code, "", "", topFile, topLine, topColumn));
        }

        /// <summary>エラーの下の行から、原因を書いた文を選ぶ。「… の宣言を確認してください」は案内なので飛ばす。</summary>
        private static string Cause(List<Node> nodes, int end)
        {
            for (int i = 0; i < end; i++)
            {
                Node n = nodes[i];
                if (Candidate.IsMatch(n.Text)) break;       // 候補の関数の案内。その下の行は、候補 1 つずつの話
                if (SeeAlso.IsMatch(n.Text)) continue;
                string t = Expand(n.Text, n.With);
                // 「次のメンバーが原因です:」は、次の行と合わせて 1 つの文
                return t.EndsWith(":", StringComparison.Ordinal) && i + 1 < end ? t + " " + Expand(nodes[i + 1].Text, nodes[i + 1].With) : t;
            }
            return "";
        }

        /// <summary>見出しの下に並ぶ行。字下げの形では 1 段深い行、note の形では続いている間の行。</summary>
        private static List<Node> Chain(List<Node> nodes, int header, Regex frame)
        {
            var r = new List<Node>();
            int depth = -1;
            for (int i = header + 1; i < nodes.Count; i++)
            {
                Node n = nodes[i];
                if (!nodes[header].Flat)
                {
                    if (n.Indent <= nodes[header].Indent) break;
                    if (depth < 0) depth = n.Indent;
                    if (n.Indent != depth) continue;
                }
                if (!frame.IsMatch(n.Text) || Quoted(n.Text).Length == 0) { if (nodes[header].Flat) break; continue; }
                r.Add(n);
            }
            return r;
        }

        /// <summary>制約(concept)が満たされない失敗を、「何が足りないか → どの concept → どの関数」の順に積む。</summary>
        private static void AddConceptPath(Error e, List<Node> nodes, ref string file, ref int line, ref int column)
        {
            int first = nodes.FindIndex(n => !n.Flat && Concept.IsMatch(n.Text));
            if (first < 0) return;
            var path = new List<Node>();
            int indent = nodes[first].Indent;
            for (int i = first - 1; i >= 0 && indent > 0; i--)      // 親(字下げの浅い行)をたどる
                if (nodes[i].Indent < indent) { path.Insert(0, nodes[i]); indent = nodes[i].Indent; }
            path.Add(nodes[first]);
            for (int i = first + 1; i < nodes.Count && nodes[i].Indent > path[path.Count - 1].Indent; i++) path.Add(nodes[i]);     // 同じ深さの 2 つ目からは「宣言を確認してください」などの案内

            Node leaf = path[path.Count - 1];
            if (leaf != nodes[first]) e.Detail = Expand(leaf.Text, leaf.With);
            for (int i = path.Count - 1; i >= 0; i--)
            {
                Node n = path[i];
                string q = Quoted(Expand(n.Text, n.With));
                if (n == leaf || Concept.IsMatch(n.Text)) e.Frames.Add(Make(FrameKind.Reason, ShortType(Expand(n.Text, n.With)), Expand(n.Text, n.With), n.File, n.Line, n.Column));
                else if (i == 0 && q.EndsWith(")", StringComparison.Ordinal)) e.Frames.Add(Make(FrameKind.Function, ShortName(q), q, n.File, n.Line, n.Column));
            }
        }

        private static Frame Make(FrameKind kind, string name, string full, string file, int line, int column)
        {
            return new Frame { Kind = kind, Name = name, Full = full, File = file, Line = line, Column = column, External = IsExternal(file) };
        }

        public static bool IsExternal(string path)
        {
            string p = (path ?? "").Replace('/', '\\');
            foreach (string s in new[] { @"\VC\Tools\MSVC\", @"\Windows Kits\", @"\vcpkg_installed\", @"\vcpkg\installed\", @"\Program Files" })
                if (p.IndexOf(s, StringComparison.OrdinalIgnoreCase) >= 0) return true;
            return false;
        }

        private static string Absolute(string file, string project)
        {
            try
            {
                if (project.Length == 0 || Path.IsPathRooted(file)) return file;
                int cut = project.IndexOf("::", StringComparison.Ordinal);
                string dir = Path.GetDirectoryName(cut > 0 ? project.Substring(0, cut) : project);
                return string.IsNullOrEmpty(dir) ? file : Path.GetFullPath(Path.Combine(dir, file));
            }
            catch (ArgumentException) { return file; }
            catch (NotSupportedException) { return file; }
        }

        private static int Int(Group g) { int v; return g.Success && int.TryParse(g.Value, out v) ? v : 0; }

        /// <summary>'…' の中身。名前の中に ' が入ることがあるので、最初の ' から最後の ' まで。</summary>
        private static string Quoted(string t)
        {
            int a = t.IndexOf('\''), b = t.LastIndexOf('\'');
            return b > a + 1 ? t.Substring(a + 1, b - a - 1) : "";
        }

        /// <summary>with が 2 組以上なら、'…' の 1 つ目に 1 組目、2 つ目に 2 組目を当てる(「'vector&lt;_Ty&gt;' から 'vector&lt;_Ty&gt;' に」は、左右で _Ty が違う)。</summary>
        private static string Expand(string t, List<Dictionary<string, string>> with)
        {
            if (with.Count == 0) return t;
            if (with.Count == 1) return Expand(t, with[0]);
            int next = 0;
            return Regex.Replace(t, "'[^']*'", m =>
            {
                bool uses = false;
                foreach (var w in with) uses |= Expand(m.Value, w) != m.Value;
                return uses ? Expand(m.Value, with[Math.Min(next++, with.Count - 1)]) : m.Value;
            });
        }

        /// <summary>with [ _Ty=Foo ] の対応で、_Ty を Foo に置き換える。</summary>
        private static string Expand(string t, Dictionary<string, string> with)
        {
            for (int k = 0; k < 4 && with.Count > 0; k++)
            {
                string r = Regex.Replace(t, @"[A-Za-z_]\w*", m => { string v; return with.TryGetValue(m.Value, out v) ? v : m.Value; });
                if (r == t || r.Length > 4000) break;
                t = r;
            }
            return t;
        }

        // ------------------------------------------------------------ 名前を短くする

        /// <summary>「void std::sort&lt;…&gt;(const _RanIt,const _RanIt)」から、戻り値と引数を除いて「sort&lt;…&gt;」にする。</summary>
        public static string ShortName(string full)
        {
            string t = Regex.Replace(full.Trim(), @"^(?:class|struct|union|enum)\s+", "");
            string body = t;
            for (;;)
            {
                string cut = Regex.Replace(body, @"\s*(?:const|volatile|&&?|noexcept)$", "");
                if (cut.EndsWith(")", StringComparison.Ordinal))
                {
                    int o = OpenOf(cut, cut.Length - 1);
                    if (o > 0 && Regex.IsMatch(cut.Substring(0, o), @"\bnoexcept\s*$")) { body = Regex.Replace(cut.Substring(0, o), @"\s*\bnoexcept\s*$", ""); continue; }
                }
                if (cut == body) break;
                body = cut;
            }
            bool function = body.EndsWith(")", StringComparison.Ordinal);
            if (!function) return ShortType(t);
            int open = OpenOf(body, body.Length - 1);
            if (open <= 0) return ShortType(t);
            string name = body.Substring(0, open).TrimEnd();
            int limit = OperatorAt(name);
            int cutAt = -1, depth = 0;
            for (int i = 0; i < (limit < 0 ? name.Length : limit); i++)
            {
                char c = name[i];
                if (c == '<' || c == '(' || c == '[') depth++;
                else if ((c == '>' && !(i > 0 && name[i - 1] == '-')) || c == ')' || c == ']') depth--;
                else if (c == ' ' && depth == 0) cutAt = i;
            }
            if (cutAt >= 0) name = name.Substring(cutAt + 1);
            return ShortType(name.TrimStart('*', '&'));
        }

        private static int OperatorAt(string s)
        {
            int depth = 0;
            for (int i = 0; i < s.Length; i++)
            {
                if (depth == 0 && string.CompareOrdinal(s, i, "operator", 0, 8) == 0 && (i == 0 || !(char.IsLetterOrDigit(s[i - 1]) || s[i - 1] == '_'))) return i;
                if (s[i] == '<') depth++;
                else if (s[i] == '>') depth--;
            }
            return -1;
        }

        private static int OpenOf(string s, int close)
        {
            int d = 0;
            for (int i = close; i >= 0; i--)
            {
                if (s[i] == ')') d++;
                else if (s[i] == '(' && --d == 0) return i;
            }
            return -1;
        }

        private static readonly Regex Std = new Regex(@"(?<![\w:])(?:::)?std::(?:(?:chrono|ranges|filesystem|pmr|views|execution|literals)::)*", RegexOptions.Compiled);
        private static readonly string[] Defaults = { "allocator", "char_traits", "default_delete", "less", "equal_to", "hash" };

        /// <summary>型の名前から std:: と、書かなくてよい既定の引数を除く。std 以外の namespace は、クラスと見分けられないので残す。</summary>
        public static string ShortType(string t)
        {
            t = Std.Replace(t, "");
            t = Regex.Replace(t, @"\b(?:class|struct|enum) (?=[\w:]+)", "");
            foreach (string d in Defaults)
                for (int from = 0; ;)
                {
                    int i = t.IndexOf("," + d + "<", from, StringComparison.Ordinal);
                    if (i < 0) break;
                    int close = CloseOf(t, i + 1 + d.Length);
                    // 後ろに別の引数が続くときは、既定の引数だけを消すと意味が変わるので残す(string の char_traits は、後で消える)
                    int after = close + 1;
                    while (after > 0 && after < t.Length && t[after] == ' ') after++;
                    bool lastArg = close > 0 && after < t.Length && (t[after] == '>' || t[after] == ',');
                    if (!lastArg || (t[after] == ',' && !AllDefaults(t, after))) { from = i + 1; continue; }
                    t = t.Remove(i, after - i);
                }
            t = Regex.Replace(t, @"\bbasic_(\w+)<(char|wchar_t|char8_t|char16_t|char32_t)>", m => StringPrefix(m.Groups[2].Value) + m.Groups[1].Value);
            t = Regex.Replace(t, @"\b_Vector_(const_)?iterator<_Vector_val<_Simple_types<", "\u0001$1");
            for (int i; (i = t.IndexOf('\u0001')) >= 0;)
            {
                bool c = string.CompareOrdinal(t, i + 1, "const_", 0, 6) == 0;
                int start = i + 1 + (c ? 6 : 0), depth = 1, k = start;
                for (; k < t.Length && depth > 0; k++) { if (t[k] == '<') depth++; else if (t[k] == '>') depth--; }
                string inner = t.Substring(start, Math.Max(0, k - 1 - start)).Trim();
                int end = k;
                for (int n = 0; n < 2; n++) { while (end < t.Length && t[end] == ' ') end++; if (end < t.Length && t[end] == '>') end++; }
                t = t.Substring(0, i) + "vector<" + inner + ">::" + (c ? "const_iterator" : "iterator") + t.Substring(Math.Min(end, t.Length));
            }
            t = Regex.Replace(t, @",(?=\S)", ", ");
            return Regex.Replace(t, @" +(?=[>*&])", "").Trim();
        }

        private static bool AllDefaults(string t, int comma)
        {
            string rest = t.Substring(comma + 1).TrimStart();
            foreach (string d in Defaults) if (rest.StartsWith(d + "<", StringComparison.Ordinal)) return true;
            return false;
        }

        private static string StringPrefix(string c)
        {
            switch (c) { case "wchar_t": return "w"; case "char8_t": return "u8"; case "char16_t": return "u16"; case "char32_t": return "u32"; default: return ""; }
        }

        private static int CloseOf(string s, int open)
        {
            int d = 0;
            for (int i = open; i < s.Length; i++)
            {
                if (s[i] == '<') d++;
                else if (s[i] == '>' && --d == 0) return i;
            }
            return -1;
        }

        // ------------------------------------------------------------ ソースから足す

        /// <summary>ソースを読んで、cl が書かなかった所(自分のどの関数の中か、前のエラーと同じ履歴)を足す。read は、パス → 中身(読めなければ null)。</summary>
        public static void Resolve(List<Error> errors, Func<string, string> read)
        {
            var files = new Dictionary<string, Source>(StringComparer.OrdinalIgnoreCase);
            for (int k = 0; k < errors.Count; k++)
            {
                Error e = errors[k];
                Frame last = e.Frames[e.Frames.Count - 1];
                Source src;
                if (!files.TryGetValue(last.File, out src)) files[last.File] = src = new Source(read(last.File));
                last.Name = src.Enclosing(last.Line);
                if (last.Name.Length == 0)
                {
                    // 関数の名前を読み取れない標準ライブラリの行でも、直前のエラーが同じ行なら、同じ関数の中
                    List<Frame> same = k > 0 && last.External && e.Frames.Count == 1 && SameSource(errors[k - 1], e) ? errors[k - 1].Frames : null;
                    if (same != null && same.Count > 1 && same[0].Line == last.Line && string.Equals(same[0].File, last.File, StringComparison.OrdinalIgnoreCase))
                    {
                        last.Kind = same[0].Kind; last.Name = same[0].Name; last.Full = same[0].Full;
                        e.Frames.AddRange(same.GetRange(1, same.Count - 1));
                    }
                    continue;
                }
                // cl は、直前のエラーと同じ履歴を 2 度書かない。途中で切れているので、同じ関数を通った前のエラーから続きをもらう
                string plain = Plain(last.Name);
                for (int q = k - 1; q >= 0 && q >= k - 60; q--)
                {
                    List<Frame> prev = errors[q].Frames;
                    // 自分のコードの関数は、テンプレートとして通った直前のエラーだけを見る(離れたエラーは、別の呼び出しから来ていることがある)
                    bool mine = !last.External;
                    if (mine && !SameSource(errors[q], e)) continue;
                    int at = prev.FindIndex(f => f.Kind == FrameKind.Function && (!mine || f.Name.IndexOf('<') >= 0) && Plain(f.Name) == plain && string.Equals(f.File, last.File, StringComparison.OrdinalIgnoreCase));
                    if (at < 0) { if (mine) break; continue; }
                    last.Kind = FrameKind.Function; last.Name = prev[at].Name; last.Full = prev[at].Full;
                    e.Frames.AddRange(prev.GetRange(at + 1, prev.Count - at - 1));
                    break;
                }
            }
        }

        private static bool SameSource(Error a, Error b)
        {
            return string.Equals(SourceOf(a), SourceOf(b), StringComparison.OrdinalIgnoreCase);
        }

        private static string SourceOf(Error e)
        {
            string s = e.Source.Length > 0 ? e.Source : e.File;
            return s.Substring(s.LastIndexOfAny(new[] { '\\', '/' }) + 1);
        }

        /// <summary>テンプレートの引数とクラスを除いた、関数の名前。</summary>
        private static string Plain(string name)
        {
            int depth = 0, start = 0, end = name.Length;
            int limit = OperatorAt(name);
            if (limit >= 0) return name.Substring(limit).Replace(" ", "");
            for (int i = 0; i < name.Length; i++)
            {
                char c = name[i];
                if (c == '<') { if (depth++ == 0) end = i; }
                else if (c == '>') depth--;
                else if (depth == 0 && c == ':') { start = i + 1; end = name.Length; }
            }
            return end > start ? name.Substring(start, end - start) : name;
        }

        /// <summary>1 つのファイルの中身と、その中の関数。</summary>
        private sealed class Source
        {
            private readonly string text;
            private List<FunctionScan.Sig> sigs;

            public Source(string text) { this.text = text; }

            /// <summary>line 行目を囲んでいる関数の名前(Class::Func)。関数の外や、読めないファイルなら ""。</summary>
            public string Enclosing(int line)
            {
                if (text == null) return "";
                int pos = 0;
                for (int n = 1; n < line; n++) { pos = text.IndexOf('\n', pos) + 1; if (pos == 0) return ""; }
                while (pos < text.Length && (text[pos] == ' ' || text[pos] == '\t')) pos++;
                if (sigs == null) sigs = FunctionScan.ScanWithDestructors(text);
                string found = "";
                int best = -1, tail = pos + LineLength(text, pos);
                foreach (FunctionScan.Sig g in sigs)
                    if (g.HasBody && g.NameStart <= tail && pos <= g.End && g.NameStart > best)
                    {
                        best = g.NameStart;
                        found = (g.Class == null ? "" : g.Class + "::") + g.Name;
                    }
                return found;
            }
        }

        public static string Enclosing(string text, int line) { return new Source(text).Enclosing(line); }

        private static int LineLength(string text, int pos)
        {
            int e = text.IndexOf('\n', pos);
            return (e < 0 ? text.Length : e) - pos;
        }
    }
}
