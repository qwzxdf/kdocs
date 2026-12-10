"""本文の <img> に loading="lazy" と decoding="async" を付ける。

画面の外にある画像は、スクロールして近づくまで読み込まれなくなる。
"""
import re

IMG = re.compile(r"<img\b(?![^>]*\bloading=)([^>]*)>")


def on_page_content(html, page, config, files):
    return IMG.sub(r'<img loading="lazy" decoding="async"\1>', html)
