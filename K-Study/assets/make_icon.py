"""K-Study のアイコンを作る。`python assets/make_icon.py` で kstudy.ico / kstudy.png / tray32.rgba を出す。"""
from PIL import Image, ImageDraw
import os

S = 1024  # 大きく描いて縮める（縁をなめらかにするため）
here = os.path.dirname(os.path.abspath(__file__))


def art() -> Image.Image:
    # 角丸の四角: 上が少し明るい青のグラデーション（Windows 11 の青に近い、落ち着いた色）
    grad = Image.new("RGBA", (S, S))
    gd = ImageDraw.Draw(grad)
    top, bottom = (46, 144, 226), (12, 92, 176)
    for y in range(S):
        t = y / (S - 1)
        gd.line([(0, y), (S, y)], fill=tuple(round(a + (b - a) * t) for a, b in zip(top, bottom)) + (255,))
    mask = Image.new("L", (S, S), 0)
    ImageDraw.Draw(mask).rounded_rectangle([32, 32, S - 32, S - 32], radius=210, fill=255)
    img = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    img.paste(grad, (0, 0), mask)

    # 白い「K」: 縦の棒と、2 本の斜めの線（端は丸める）
    d = ImageDraw.Draw(img)
    w = 128
    white = (255, 255, 255, 255)

    def stroke(p, q):
        d.line([p, q], fill=white, width=w)
        for c in (p, q):
            d.ellipse([c[0] - w / 2, c[1] - w / 2, c[0] + w / 2, c[1] + w / 2], fill=white)

    stroke((350, 270), (350, 754))       # 縦の棒
    stroke((358, 520), (664, 270))       # 上の腕
    stroke((470, 438), (680, 754))       # 下の足
    return img


big = art()
big.resize((512, 512), Image.LANCZOS).save(os.path.join(here, "kstudy.png"))
sizes = [16, 20, 24, 32, 40, 48, 64, 128, 256]
big.save(os.path.join(here, "kstudy.ico"), format="ICO", sizes=[(s, s) for s in sizes])
# 常駐のアイコンの土台（32×32 の生の RGBA）。状態の色の点は、実行時に右下へ重ねる
big.resize((32, 32), Image.LANCZOS).save(os.path.join(here, "tray32.png"))
open(os.path.join(here, "tray32.rgba"), "wb").write(big.resize((32, 32), Image.LANCZOS).tobytes())
print("ok")
