"""生成 Windows 程序图标：深色背景上的线框立方体与橙色光球。"""

from pathlib import Path
from PIL import Image, ImageDraw, ImageFilter

ROOT = Path(__file__).resolve().parent.parent
ICON_PATH = ROOT / "assets" / "graphics_lab.ico"
SIZE = 1024


def vertical_gradient(top, bottom):
    image = Image.new("RGB", (1, SIZE))
    draw = ImageDraw.Draw(image)
    for y in range(SIZE):
        t = y / (SIZE - 1)
        color = tuple(round(a + (b - a) * t) for a, b in zip(top, bottom))
        draw.point((0, y), fill=color)
    return image.resize((SIZE, SIZE))


def radial_orb(center, radius):
    orb = Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0))
    draw = ImageDraw.Draw(orb)
    steps = 96
    for index in range(steps, 0, -1):
        t = index / steps
        r = round(radius * t)
        # 外层暗橙、内层亮黄，最后加一个偏左上的高光。
        color = (
            round(255 - 12 * t),
            round(112 + 105 * (1 - t)),
            round(35 + 65 * (1 - t)),
            round(255 * min(1.0, 1.5 * (1 - t) + 0.18)),
        )
        draw.ellipse((center[0] - r, center[1] - r, center[0] + r, center[1] + r), fill=color)
    glow = orb.filter(ImageFilter.GaussianBlur(radius // 5))
    return Image.alpha_composite(glow, orb)


def main():
    image = Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0))
    mask = Image.new("L", (SIZE, SIZE), 0)
    ImageDraw.Draw(mask).rounded_rectangle((18, 18, SIZE - 18, SIZE - 18), radius=210, fill=255)
    background = vertical_gradient((14, 22, 38), (28, 47, 74)).convert("RGBA")
    image.paste(background, (0, 0), mask)

    grid = Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0))
    grid_draw = ImageDraw.Draw(grid)
    for offset in range(0, SIZE, 128):
        grid_draw.line((offset, 0, offset, SIZE), fill=(90, 190, 255, 20), width=3)
        grid_draw.line((0, offset, SIZE, offset), fill=(90, 190, 255, 20), width=3)
    image.alpha_composite(Image.composite(grid, Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0)), mask))

    center = (512, 530)
    top = (512, 250)
    upper_left = (236, 390)
    upper_right = (788, 390)
    lower_left = (236, 650)
    lower_right = (788, 650)
    bottom = (512, 790)
    middle = (512, 530)

    faces = [
        ([top, upper_left, middle, upper_right], (62, 210, 255, 36)),
        ([upper_left, lower_left, bottom, middle], (38, 147, 255, 58)),
        ([upper_right, middle, bottom, lower_right], (20, 92, 190, 78)),
    ]
    for points, color in faces:
        ImageDraw.Draw(image).polygon(points, fill=color)

    image.alpha_composite(radial_orb((492, 500), 148))

    edges = [
        (top, upper_left), (top, upper_right),
        (upper_left, middle), (upper_right, middle),
        (upper_left, lower_left), (upper_right, lower_right),
        (lower_left, bottom), (lower_right, bottom),
        (middle, bottom),
    ]
    edge_layer = Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0))
    edge_draw = ImageDraw.Draw(edge_layer)
    for start, end in edges:
        edge_draw.line((start, end), fill=(215, 246, 255, 245), width=24)
    shadow = edge_layer.filter(ImageFilter.GaussianBlur(18))
    image.alpha_composite(shadow)
    image.alpha_composite(edge_layer)

    # 顶点小圆点强调“自编几何”，同时让 16px 下仍能看到三个方向。
    dots = Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0))
    dot_draw = ImageDraw.Draw(dots)
    for point in (top, upper_left, upper_right, lower_left, lower_right, bottom):
        dot_draw.ellipse((point[0] - 21, point[1] - 21, point[0] + 21, point[1] + 21), fill=(238, 252, 255, 255))
    image.alpha_composite(dots)

    preview = image.resize((256, 256), Image.Resampling.LANCZOS)
    preview.save(ROOT / "target" / "icon_preview.png")
    preview.save(ICON_PATH, sizes=[(256, 256), (128, 128), (64, 64), (48, 48), (32, 32), (24, 24), (16, 16)])
    print(f"ICON={ICON_PATH} bytes={ICON_PATH.stat().st_size}")


if __name__ == "__main__":
    main()
