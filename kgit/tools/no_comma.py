"""画面に出す文字列（C++ の文字列リテラル）に「、」を使わせないための道具。

  python tools/no_comma.py --check   「、」を含む文字列リテラルを一覧にする（1 件でもあれば終了コード 1）
  python tools/no_comma.py --fix     「、」を半角スペースに置き換える

コメントは対象にしない（画面に出ないため）。
"""
import re
import sys
from pathlib import Path

BASE = Path(__file__).resolve().parent.parent
ROOTS = [BASE / "src", BASE / "winui" / "src"]  # 共有の git.cpp と WinUI 版
COMMA = "、"


def scan(text):
    """文字列リテラルの (開始, 終了) の範囲を返す。コメントは飛ばす。"""
    spans = []
    i, n = 0, len(text)
    while i < n:
        c = text[i]
        if text.startswith("//", i):
            j = text.find("\n", i)
            i = n if j < 0 else j
        elif text.startswith("/*", i):
            j = text.find("*/", i + 2)
            i = n if j < 0 else j + 2
        elif c == "R" and text.startswith('R"', i):
            m = re.match(r'R"([^(\s]*)\(', text[i:])
            if m:
                end = text.find(")" + m.group(1) + '"', i + m.end())
                if end < 0:
                    break
                spans.append((i + m.end(), end))
                i = end + len(m.group(1)) + 2
            else:
                i += 1
        elif c == '"':
            j = i + 1
            while j < n and text[j] != '"' and text[j] != "\n":
                j += 2 if text[j] == "\\" else 1
            spans.append((i + 1, j))
            i = j + 1
        elif c == "'":
            j = i + 1
            while j < n and text[j] != "'" and text[j] != "\n":
                j += 2 if text[j] == "\\" else 1
            i = j + 1
        else:
            i += 1
    return spans


def main():
    fix = "--fix" in sys.argv
    found = 0
    paths = sorted(p for r in ROOTS for p in r.rglob("*"))
    for path in paths:
        if path.suffix not in (".cpp", ".h"):
            continue
        raw = path.read_bytes()
        text = raw.decode("utf-8")
        out, last, changed = [], 0, False
        for a, b in scan(text):
            if COMMA not in text[a:b]:
                continue
            found += text[a:b].count(COMMA)
            if fix:
                out.append(text[last:a])
                out.append(text[a:b].replace(COMMA, " "))
                last = b
                changed = True
            else:
                line = text.count("\n", 0, a) + 1
                print(f"{path.relative_to(BASE)}:{line}: {text[a:b][:60]}")
        if fix and changed:
            out.append(text[last:])
            path.write_bytes("".join(out).encode("utf-8"))
    if fix:
        print(f"{found} 件を置き換えました")
        return 0
    if found:
        print(f"画面に出す文字列に「{COMMA}」が {found} 件あります（python tools/no_comma.py --fix で直せます）")
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
