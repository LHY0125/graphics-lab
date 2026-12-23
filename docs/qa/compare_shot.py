"""逐字节比较当前 --shot 与 golden 视口基线。

Usage:
    python docs/qa/compare_shot.py --current target/phase6-shot
    python docs/qa/compare_shot.py --current target/phase6-shot --viewport
"""

from __future__ import annotations

import argparse
from pathlib import Path

from PIL import Image, ImageChops

CROPS = {
    "primitives": (48, 126, 1005, 726),
    "transforms": (48, 126, 1005, 726),
    "clipping": (48, 126, 1005, 726),
    "model": (48, 120, 1005, 726),
    "lighting": (48, 126, 1005, 726),
    "textures": (48, 126, 1005, 726),
    "raytrace": (48, 126, 1005, 717),
    "overview": (48, 126, 1005, 726),
}


def compare_page(name: str, current: Path, golden: Path, viewport: bool) -> bool:
    crop = CROPS[name]
    current_image = Image.open(current).convert("RGB")
    if viewport:
        actual = current_image
    else:
        left, top, width, height = crop
        actual = current_image.crop((left, top, left + width, top + height))

    expected = Image.open(golden).convert("RGB")
    if actual.size != expected.size:
        print(f"FAIL {name}: 尺寸 {actual.size} != golden {expected.size}")
        return False

    actual_bytes = actual.tobytes()
    expected_bytes = expected.tobytes()
    if actual_bytes == expected_bytes:
        print(f"PASS {name}: {actual.width}x{actual.height}")
        return True

    diff = ImageChops.difference(actual, expected)
    bbox = diff.getbbox()
    different = sum(1 for a, b in zip(actual_bytes, expected_bytes) if a != b)
    first = next(i for i, (a, b) in enumerate(zip(actual_bytes, expected_bytes)) if a != b)
    pixel = first // 3
    x = pixel % actual.width
    y = pixel // actual.width
    print(
        f"FAIL {name}: {actual.width}x{actual.height} 差异 {different} 字节, "
        f"首处 ({x},{y}), bbox={bbox}"
    )
    return False


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--current", type=Path, default=Path("target/phase6-shot"))
    parser.add_argument("--golden", type=Path, default=Path("docs/qa/golden"))
    parser.add_argument(
        "--viewport",
        action="store_true",
        help="当前 PPM 已是视口尺寸，不再裁剪旧全画面",
    )
    args = parser.parse_args()

    ok = True
    for name in CROPS:
        current = args.current / f"graphics-lab-{name}.ppm"
        if not current.exists():
            print(f"FAIL {name}: 缺少 {current}")
            ok = False
            continue
        ok = compare_page(name, current, args.golden / f"{name}.png", args.viewport) and ok
    raise SystemExit(0 if ok else 1)


if __name__ == "__main__":
    main()
