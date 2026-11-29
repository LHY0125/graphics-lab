"""给多分图插图打上 (a)(b)(c) 标序，供报告图注引用。

    python docs/label_figures.py

图1-1（2×2 分镜）、图1-4（云模型对比）、图1-5（CPU/GPU 对照）由若干分图组成，
按课程要求用（a）(b)… 标序，分图说明放在图题下方的图注里。
"""

import os

from PIL import Image, ImageDraw, ImageFont

ASSETS = "docs/assets/report"
FONT = "C:/Windows/Fonts/arialbd.ttf"


def label(path, spots, size=34):
    im = Image.open(path).convert("RGB")
    draw = ImageDraw.Draw(im, "RGBA")
    font = ImageFont.truetype(FONT, size)
    for text, (x, y) in spots:
        box = draw.textbbox((x, y), text, font=font)
        pad = 5
        draw.rectangle(
            [box[0] - pad, box[1] - pad, box[2] + pad, box[3] + pad],
            fill=(0, 0, 0, 130),
        )
        draw.text((x, y), text, font=font, fill=(255, 255, 255, 235))
    im.save(path)
    print("标注", path, im.size)


def main():
    label(
        os.path.join(ASSETS, "fig1_storyboard.png"),
        [("(a)", (18, 16)), ("(b)", (830, 16)), ("(c)", (18, 478)), ("(d)", (830, 478))],
    )
    label(
        os.path.join(ASSETS, "fig4_cloud.png"),
        [("(a)", (18, 14)), ("(b)", (830, 14))],
        size=30,
    )
    label(
        os.path.join(ASSETS, "fig5_parity.png"),
        [("(a)", (14, 12)), ("(b)", (670, 12))],
        size=30,
    )


if __name__ == "__main__":
    main()
