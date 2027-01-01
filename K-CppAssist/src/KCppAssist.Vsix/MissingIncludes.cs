using System;
using System.Collections.Concurrent;
using System.Collections.Generic;
using System.IO;
using System.Linq;

namespace KCppAssist
{
    /// <summary>ファイルで使っていて、まだ #include していない型を、ヘッダーと組にして集める。裏のスレッドから呼べる。</summary>
    internal static class MissingIncludes
    {
        public sealed class Item
        {
            public string Name;
            public string Token;                        // このファイルに足すときの書き方
            public string File;                         // プロジェクトのヘッダー。標準ライブラリなどは null
            public bool Cycle;                          // ここで #include すると循環する(前方宣言ならよい)
            public ForwardDecl.TypeInfo Forward;        // 前方宣言で足りるとき、その型。足りないときは null
        }

        /// <summary>前方宣言で済ませるか。同じヘッダーに、#include が要る型がほかにあれば、その #include で足りる。</summary>
        public static bool ByForward(Item item, List<Item> all)
        {
            return item.Forward != null && !all.Any(o => o.Forward == null && !o.Cycle && o.File == item.File);
        }

        private sealed class Cached { public long Ticks; public List<IncludeTidy.Item> Includes; }
        private static readonly ConcurrentDictionary<string, Cached> cache = new ConcurrentDictionary<string, Cached>(StringComparer.OrdinalIgnoreCase);

        private static IEnumerable<IncludeTidy.Item> IncludesOf(string file)
        {
            try
            {
                string open = CallCheckHub.OpenText(file);      // 開いているファイルは、保存前の文字
                if (open != null) return MissingTypes.IncludesIn(open);
                long ticks = File.GetLastWriteTimeUtc(file).Ticks;
                Cached c;
                if (cache.TryGetValue(file, out c) && c.Ticks == ticks) return c.Includes;
                c = new Cached { Ticks = ticks, Includes = MissingTypes.IncludesIn(File.ReadAllText(file)) };
                cache[file] = c;
                return c.Includes;
            }
            catch (Exception ex) { Safe.Ignore(ex); return new IncludeTidy.Item[0]; }
        }

        /// <summary>path から見て、いちばん近い .vcxproj の文字。なければ null。</summary>
        private static string ProjectXml(string path)
        {
            try
            {
                string dir = Path.GetDirectoryName(path);
                for (int i = 0; i < 8 && !string.IsNullOrEmpty(dir); i++, dir = Path.GetDirectoryName(dir))
                {
                    string proj = Directory.Exists(dir) ? Directory.GetFiles(dir, "*.vcxproj").FirstOrDefault() : null;
                    if (proj != null) return File.ReadAllText(proj);
                }
            }
            catch (Exception ex) { Safe.Ignore(ex); }
            return null;
        }

        /// <summary>
        /// 足りない型の一覧。ほかのヘッダーやプリコンパイル済みヘッダーを通して見えている型、前方宣言してある型は入れない。
        /// 同じ名前の型が複数のヘッダーにあって、namespace でも決まらないものは、unsure に名前を入れる。
        /// </summary>
        public static List<Item> Find(string text, string path, string root, OptionsPage opt, List<string> unsure = null)
        {
            var result = new List<Item>();
            var uses = MissingTypes.Uses(text);
            if (uses.Count == 0) return result;

            var roots = IncludeService.SpellingRoots(path);
            if (!string.IsNullOrEmpty(root)) roots.Add(root);
            var known = new Dictionary<string, string>(StringComparer.OrdinalIgnoreCase);        // <...> は、どこに書いても同じファイル
            Func<IncludeTidy.Item, string, string> search = (it, from) =>
            {
                string rel = it.Path.Replace('/', Path.DirectorySeparatorChar);
                foreach (string d in it.Angle ? roots : new[] { Path.GetDirectoryName(from) }.Concat(roots))
                    try { string full = Path.GetFullPath(Path.Combine(d, rel)); if (File.Exists(full)) return full; } catch (Exception ex) { Safe.Ignore(ex); }
                return null;
            };
            Func<IncludeTidy.Item, string, string> resolve = (it, from) =>
            {
                string hit;
                if (!it.Angle) return search(it, from);
                if (!known.TryGetValue(it.Path, out hit)) known[it.Path] = hit = search(it, from);
                return hit;
            };
            // 先に、名前から候補のヘッダーを決める(候補がなければ、#include をたどらない)
            var wanted = new List<Tuple<MissingTypes.Use, IncludeService.Resolution, List<KeyValuePair<string, string>>>>();
            var texts = new Dictionary<string, string>(StringComparer.OrdinalIgnoreCase);
            foreach (var u in uses)
            {
                var res = IncludeService.Resolve(u.Written, path, root, opt, true);
                if (res == null) continue;
                List<KeyValuePair<string, string>> fit = null;
                if (res.Source == IncludeService.IndexSource)
                {
                    if (!char.IsUpper(u.Name[0])) continue;
                    var found = res.Token != null ? new Dictionary<string, string> { { res.Token, res.File } } : res.Choices;
                    foreach (string f in found.Values) if (!texts.ContainsKey(f)) texts[f] = CallCheckHub.OpenText(f) ?? SymbolService.ReadText(f) ?? "";
                    fit = found.Where(f => MissingTypes.Visible(text, u, MissingTypes.NamespaceOf(texts[f.Value], u.Name))).ToList();
                    if (fit.Count == 0) continue;
                }
                wanted.Add(Tuple.Create(u, res, fit));
            }
            if (wanted.Count == 0) return result;

            var direct = IncludeTidy.Parse(text);
            var forced = MissingTypes.ForcedHeaders(ProjectXml(path)).Select(f => new IncludeTidy.Item { Path = f.Replace('\\', '/') }).ToList();
            bool pch = forced.Count > 0 || direct.Any(i => IncludeTidy.IsPch(i.Path));
            // 候補と同じ基準のフォルダーの中だけをたどる。外部ライブラリは、このプロジェクトのヘッダーを #include しないので、中まで読まない
            Func<string, string> baseOf = f => roots.Where(d => f.StartsWith(d.TrimEnd('\\') + "\\", StringComparison.OrdinalIgnoreCase)).OrderByDescending(d => d.Length).FirstOrDefault() ?? "";
            var follow = new HashSet<string>(wanted.Where(w => w.Item3 != null).SelectMany(w => w.Item3).Select(f => baseOf(f.Value)), StringComparer.OrdinalIgnoreCase) { baseOf(path) };
            Func<string, IEnumerable<IncludeTidy.Item>> includes = f => follow.Contains(baseOf(f)) ? IncludesOf(f) : new IncludeTidy.Item[0];
            var first = direct.Concat(forced).Select(i => resolve(i, path)).Where(f => f != null).ToList();
            var reach = MissingTypes.Reach(first, includes, resolve);
            // 標準ライブラリは、届くヘッダーのどれかが直接 #include していれば足りている
            var angle = new HashSet<string>(direct.Concat(reach.SelectMany(includes)).Where(i => i.Angle).Select(i => "<" + i.Path + ">"), StringComparer.OrdinalIgnoreCase);

            bool header = IncludeService.IsHeader(path);
            string eol = CppText.Eol(text);
            foreach (var w in wanted)
            {
                var u = w.Item1;
                var res = w.Item2;
                var fit = w.Item3;
                if (result.Any(r => r.Name == u.Name)) continue;
                if (fit == null)
                {
                    // プリコンパイル済みヘッダーのあるプロジェクトでは、標準のヘッダーはそこで読むもの
                    if (pch || angle.Contains(res.Token) || direct.Any(i => i.Token == res.Token)) continue;
                    if ((u.Name == "size_t" || u.Name == "ptrdiff_t") && angle.Count > 0) continue;      // 標準ヘッダーのどれかで見える
                    if (!result.Any(r => r.Token == res.Token)) result.Add(new Item { Name = u.Name, Token = res.Token });
                    continue;
                }
                if (fit.Any(f => reach.Contains(f.Value) || IncludeEditor.Has(text, f.Key.Trim('<', '>', '"')))) continue;
                if (fit.Count > 1) { if (unsure != null && !unsure.Contains(u.Name)) unsure.Add(u.Name); continue; }

                var item = new Item { Name = u.Name, Token = fit[0].Key, File = fit[0].Value, Cycle = IncludeService.WouldCycle(fit[0].Value, path) };
                if (header)
                {
                    var type = ForwardDecl.Types(texts[item.File]).FirstOrDefault(t => t.Name == u.Name);
                    string why;
                    if (type != null && ForwardDecl.Add(text, type, eol, false, out why) != null) item.Forward = type;
                }
                result.Add(item);
            }
            return result;
        }
    }
}
