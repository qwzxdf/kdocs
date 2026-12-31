using System;
using System.Collections.Generic;
using System.IO;

namespace KCppAssist
{
    /// <summary>プロジェクトのヘッダーを #include する書き方。</summary>
    public enum IncludeStyle { QuoteRelative, QuoteFromRoot, AngleFromRoot }

    /// <summary>プロジェクトのヘッダーの #include の文字を決める。VS に依存しない。</summary>
    internal static class IncludeSpelling
    {
        /// <summary>
        /// header を includerDir のファイルから #include する文字(「"../a/x.h"」「&lt;a/x.h&gt;」)。
        /// roots は #include の基準のフォルダー(優先する順)。基準からの書き方で、header を含む基準がないときは、
        /// どちらの書き方でも必ず開ける "" の相対にする(&lt;&gt; は、そのファイルのフォルダーを探さないため)。
        /// </summary>
        public static string Spell(string header, string includerDir, IList<string> roots, IncludeStyle style)
        {
            if (style != IncludeStyle.QuoteRelative)
            {
                string fromRoot = FromRoot(header, roots);
                if (fromRoot != null) return style == IncludeStyle.AngleFromRoot ? "<" + fromRoot + ">" : "\"" + fromRoot + "\"";
            }
            return "\"" + Relative(includerDir, header) + "\"";
        }

        /// <summary>header を含む最初の基準からのパス(/ 区切り)。どの基準にもなければ null。</summary>
        public static string FromRoot(string header, IList<string> roots)
        {
            if (roots == null) return null;
            string full = header.Replace('\\', '/');
            foreach (string r in roots)
            {
                if (string.IsNullOrEmpty(r)) continue;
                string root = r.Replace('\\', '/').TrimEnd('/') + "/";
                if (full.StartsWith(root, StringComparison.OrdinalIgnoreCase)) return full.Substring(root.Length);
            }
            return null;
        }

        private static string Relative(string dir, string header)
        {
            if (string.IsNullOrEmpty(dir)) return Path.GetFileName(header);
            // ドライブが違うと、相対パスは作れない
            if (!string.Equals(Path.GetPathRoot(dir), Path.GetPathRoot(header), StringComparison.OrdinalIgnoreCase)) return header.Replace('\\', '/');
            return RenameSync.Rel(dir, header) ?? Path.GetFileName(header);
        }
    }
}
