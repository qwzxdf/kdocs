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

    d = ImageDraw.Draw(img)
    white = (255, 255, 255, 255)
    # 上半分: 白い「K」（縦の棒と、2 本の斜めの線。端は丸める）
    w = 96

    def stroke(p, q):
        d.line([p, q], fill=white, width=w)
        for c in (p, q):
            d.ellipse([c[0] - w / 2, c[1] - w / 2, c[0] + w / 2, c[1] + w / 2], fill=white)

    stroke((372, 190), (372, 520))
    stroke((378, 372), (610, 190))
    stroke((470, 322), (640, 520))

    # 下半分: 開いた本。左右のページは、外側が上がった形。真ん中（背）に細い溝を残す
    cy = 640
    left = [(512, cy + 30), (512, cy + 270), (190, cy + 215), (190, cy - 15), (330, cy - 20), (512, cy + 30)]
    right = [(512, cy + 30), (512, cy + 270), (834, cy + 215), (834, cy - 15), (694, cy - 20), (512, cy + 30)]
    d.polygon([(x - 14, y) for x, y in left], fill=white)
    d.polygon([(x + 14, y) for x, y in right], fill=white)
    # ページの罫線（青）: 左右に 2 本ずつ
    ink = (18, 98, 186, 255)
    for k, dy in enumerate((70, 125)):
        d.line([(250, cy + dy), (470, cy + dy + 22)], fill=ink, width=14)
        d.line([(774, cy + dy), (554, cy + dy + 22)], fill=ink, width=14)
    return img


big = art()
big.resize((512, 512), Image.LANCZOS).save(os.path.join(here, "kstudy.png"))
sizes = [16, 20, 24, 32, 40, 48, 64, 128, 256]
big.save(os.path.join(here, "kstudy.ico"), format="ICO", sizes=[(s, s) for s in sizes])
# 常駐のアイコンの土台（32×32 の生の RGBA）。状態の色の点は、実行時に右下へ重ねる
big.resize((32, 32), Image.LANCZOS).save(os.path.join(here, "tray32.png"))
open(os.path.join(here, "tray32.rgba"), "wb").write(big.resize((32, 32), Image.LANCZOS).tobytes())
print("ok")
