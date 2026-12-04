"""KGit のアイコン（src/kgit.ico）を作る。K の形のブランチ（縦の線と 右上・右下に分かれる枝と 4 つの丸）を 青から紫の面に描く。

使い方: python -I tools/make_icon.py
"""
import os
from PIL import Image, ImageChops, ImageDraw, ImageFilter

SIZES = [16, 24, 32, 48, 64, 128, 256]
C0 = (0x2D, 0x7B, 0xFF)  # 左上の青
C1 = (0x8A, 0x4B, 0xFF)  # 右下の紫


def gradient(n: int) -> Image.Image:
    """左上から右下へ 青 → 紫"""
    g = Image.new("RGB", (n, n))
    px = g.load()
    for y in range(n):
        for x in range(n):
            t = (x + y) / (2 * (n - 1))
            px[x, y] = tuple(int(C0[i] + (C1[i] - C0[i]) * t) for i in range(3))
    return g


def bezier(p0, p1, p2, p3, steps=40):
    out = []
    for i in range(steps + 1):
        t = i / steps
        u = 1 - t
        out.append((u**3 * p0[0] + 3 * u * u * t * p1[0] + 3 * u * t * t * p2[0] + t**3 * p3[0],
                    u**3 * p0[1] + 3 * u * u * t * p1[1] + 3 * u * t * t * p2[1] + t**3 * p3[1]))
    return out


def draw(s: int) -> Image.Image:
    k = 4  # 4 倍で描いて縮める（縁をなめらかにする）
    n = s * k
    # 背景：角丸の正方形に グラデーション
    mask = Image.new("L", (n, n), 0)
    ImageDraw.Draw(mask).rounded_rectangle((0, 0, n - 1, n - 1), radius=int(n * 0.23), fill=255)
    bg = gradient(n).convert("RGBA")
    # 上から 白をうっすら重ねて 光沢を出す
    gloss = Image.new("RGBA", (n, n), (255, 255, 255, 0))
    gd = ImageDraw.Draw(gloss)
    for y in range(int(n * 0.55)):
        a = int(46 * (1 - y / (n * 0.55)))
        gd.line([(0, y), (n, y)], fill=(255, 255, 255, a))
    bg = Image.alpha_composite(bg, gloss)

    # 図形（ブランチ）：白い線と 輪の形の丸
    w = int(n * 0.085)
    P = lambda x, y: (x * n, y * n)
    glyph = Image.new("RGBA", (n, n), (0, 0, 0, 0))
    d = ImageDraw.Draw(glyph)
    white = (255, 255, 255, 255)

    def stroke(points):
        # 線に沿って 小さな丸を 並べて引く（折れ線の継ぎ目が出ない）
        pts = [P(*p) for p in points]
        for (x0, y0), (x1, y1) in zip(pts, pts[1:]):
            m = max(2, int(max(abs(x1 - x0), abs(y1 - y0)) / (w / 16)))
            for i in range(m + 1):
                x, y = x0 + (x1 - x0) * i / m, y0 + (y1 - y0) * i / m
                d.ellipse((x - w / 2, y - w / 2, x + w / 2, y + w / 2), fill=white)

    a, b = (0.33, 0.22), (0.33, 0.78)
    c, c2 = (0.69, 0.27), (0.69, 0.73)  # 右上と 右下の枝の先（K の腕）
    stroke([a, b])                                                          # 本流（縦の線）
    stroke(bezier((0.33, 0.53), (0.37, 0.42), (0.55, 0.36), c, steps=60))   # 右上へ 分かれる枝
    stroke(bezier((0.33, 0.47), (0.37, 0.58), (0.55, 0.64), c2, steps=60))  # 右下へ 分かれる枝
    R, r = n * 0.108, n * 0.052
    holes = Image.new("L", (n, n), 0)
    hd = ImageDraw.Draw(holes)
    for q in (a, b, c, c2):
        x, y = P(*q)
        d.ellipse((x - R, y - R, x + R, y + R), fill=white)
        hd.ellipse((x - r, y - r, x + r, y + r), fill=255)
    # 丸の中を くり抜いて 背景の色を見せる（輪にする）
    alpha = ImageChops.subtract(glyph.split()[3], holes)
    glyph.putalpha(alpha)

    # 影：図形を 少し下にずらして ぼかす
    sh = Image.new("RGBA", (n, n), (0, 0, 0, 0))
    sh.putalpha(glyph.split()[3].point(lambda v: int(v * 0.35)))
    sh = ImageChops.offset(sh, 0, int(n * 0.02)).filter(ImageFilter.GaussianBlur(n * 0.015))
    out = Image.alpha_composite(bg, sh)
    out = Image.alpha_composite(out, glyph)
    final = Image.new("RGBA", (n, n), (0, 0, 0, 0))
    final.paste(out, (0, 0), mask)
    return final.resize((s, s), Image.LANCZOS)


here = os.path.dirname(os.path.abspath(__file__))
out = os.path.join(here, "..", "src", "kgit.ico")
big = draw(256)
big.save(out, format="ICO", sizes=[(s, s) for s in SIZES], append_images=[draw(s) for s in SIZES if s != 256])
big.save(os.path.join(here, "icon_preview.png"))
print("wrote", os.path.normpath(out))
