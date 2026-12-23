"""从当前八页 --shot 视口 PPM 生成 golden 基线。

用法：
    python docs/qa/make_golden.py --source target/phase6-shot --out docs/qa/golden --viewport
"""

from __future__ import annotations

import argparse
import hashlib
from pathlib import Path

from PIL import Image

# 旧版 1440×960 全画面中的视口物理矩形（左、上、宽、高）。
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


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--source", type=Path, default=Path("target/phase6-shot"))
    parser.add_argument("--out", type=Path, default=Path("docs/qa/golden"))
    parser.add_argument("--viewport", action="store_true", help="输入已是视口 PPM，不再裁剪")
    args = parser.parse_args()

    args.out.mkdir(parents=True, exist_ok=True)
    hashes: list[str] = []
    for name, (left, top, width, height) in CROPS.items():
        source = args.source / f"graphics-lab-{name}.ppm"
        if not source.exists():
            raise SystemExit(f"缺少基线图: {source}")
        image = Image.open(source).convert("RGB")
        if args.viewport:
            if image.size != (width, height):
                raise SystemExit(f"{source} 尺寸 {image.size} 不是 {width}x{height}")
            cropped = image
        else:
            expected = (left + width, top + height)
            if image.width < expected[0] or image.height < expected[1]:
                raise SystemExit(f"{source} 尺寸 {image.size} 小于裁剪矩形 {expected}")
            cropped = image.crop((left, top, left + width, top + height))
        target = args.out / f"{name}.png"
        cropped.save(target, format="PNG")
        digest = hashlib.sha256(target.read_bytes()).hexdigest()
        hashes.append(f"{digest}  {target.name}")
        print(f"{name}: {cropped.width}x{cropped.height} -> {target}")

    (args.out / "golden.sha256").write_text("\n".join(hashes) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
