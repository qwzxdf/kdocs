"""KGit のアイコン（src/kgit.ico）を作る。K の文字を、コミットグラフ（線と丸）で描く。

使い方: python -I tools/make_icon.py
"""
import os
from PIL import Image, ImageDraw

SIZES = [16, 24, 32, 48, 64, 128, 256]


def draw(s: int) -> Image.Image:
    k = 4  # 4 倍で描いて縮める（縁をなめらかにする）
    n = s * k
    img = Image.new("RGBA", (n, n), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    # 背景：Fluent の青の角丸の正方形
    d.rounded_rectangle((0, 0, n - 1, n - 1), radius=int(n * 0.22), fill=(0x0F, 0x6C, 0xBD, 255))
    w = int(n * 0.115)       # 線の太さ
    r = int(n * 0.088)       # 丸（コミット）の半径
    white = (255, 255, 255, 255)

    def P(x, y):
        return (int(n * x), int(n * y))

    def line(a, b):
        d.line([P(*a), P(*b)], fill=white, width=w)
        for q in (a, b):  # 端を丸める
            x, y = P(*q)
            d.ellipse((x - w // 2, y - w // 2, x + w // 2, y + w // 2), fill=white)

    top, bot, mid = (0.35, 0.20), (0.35, 0.80), (0.36, 0.52)
    ur, lr = (0.70, 0.21), (0.70, 0.79)
    line(top, bot)   # K の縦棒
    line(mid, ur)    # 上へ伸びる枝
    line(mid, lr)    # 下へ伸びる枝
    # 3 つの先と、棒の両端にコミットの丸
    for q in (top, bot, ur, lr):
        x, y = P(*q)
        d.ellipse((x - r, y - r, x + r, y + r), fill=white)
    return img.resize((s, s), Image.LANCZOS)


here = os.path.dirname(os.path.abspath(__file__))
out = os.path.join(here, "..", "src", "kgit.ico")
big = draw(256)
big.save(out, format="ICO", sizes=[(s, s) for s in SIZES], append_images=[draw(s) for s in SIZES if s != 256])
print("wrote", os.path.normpath(out))
