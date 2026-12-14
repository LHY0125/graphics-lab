"""从 Noto Sans SC 生成界面用的中文位图字体。

用法（uv 环境，需 Pillow）：
    D:/settings/Language/Python/venvs/uv_env/Scripts/python.exe assets/make_font.py

脚本扫描 src/src-core/src/ui/pages.rs 与两个 bin 的字符串字面量，连同全部可打印 ASCII，
生成正文 16px、标题 24px 两套 alpha 字形，写入 assets/*.bin 与
src/src-core/src/ui/font_data.rs。
字形来自 Noto Sans SC（SIL Open Font License 1.1）。
"""

from __future__ import annotations

import re
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parent.parent
FONT_PATH = Path("C:/Windows/Fonts/NotoSansSC-VF.ttf")
SOURCES = [
    ROOT / "src/src-core/src/ui/pages.rs",
    ROOT / "src/src-core/src/bin/shot.rs",
    ROOT / "src/src-core/src/bin/legacy.rs",
]


def rust_string(value: str) -> str:
    return '"' + value.replace("\\", "\\\\").replace('"', '\\"') + '"'


def collect_chars() -> list[str]:
    chars = {chr(code) for code in range(32, 127)}
    pattern = re.compile(r'"((?:[^"\\]|\\.)*)"')
    for path in SOURCES:
        source = path.read_text(encoding="utf-8")
        for match in pattern.finditer(source):
            for character in match.group(1):
                if ord(character) >= 32:
                    chars.add(character)
    return sorted((c for c in chars if c.isprintable()), key=lambda c: (ord(c) > 127, ord(c)))


def make_atlas(prefix: str, size: int, chars: list[str]) -> list[str]:
    font = ImageFont.truetype(str(FONT_PATH), size)
    ascent, descent = font.getmetrics()
    cell_w = size + 2
    cell_h = ascent + descent
    advances: list[int] = []
    glyphs = bytearray()
    for character in chars:
        advance = max(1, round(font.getlength(character)))
        if character == " ":
            advance = max(4, advance)
        image = Image.new("L", (cell_w, cell_h), 0)
        draw = ImageDraw.Draw(image)
        draw.text((1, ascent), character, font=font, fill=255, anchor="ls")
        glyphs.extend(image.tobytes())
        advances.append(min(advance, 255))

    (ROOT / f"assets/ui_font_{prefix.lower()}.bin").write_bytes(glyphs)
    print(f"{prefix}: {len(chars)} glyphs, cell {cell_w}x{cell_h}, {len(glyphs)} bytes")

    lines = [
        f"pub(crate) const {prefix}_CHARS: &str = {rust_string(''.join(chars))};",
        f"pub(crate) const {prefix}_ADVANCES: &[u8] = &[",
    ]
    for i in range(0, len(advances), 32):
        lines.append("    " + ", ".join(str(v) for v in advances[i : i + 32]) + ",")
    lines += [
        "];",
        f"pub(crate) const {prefix}_CELL_W: usize = {cell_w};",
        f"pub(crate) const {prefix}_CELL_H: usize = {cell_h};",
        f"pub(crate) const {prefix}_GLYPHS: &[u8] = include_bytes!(concat!(env!(\"CARGO_MANIFEST_DIR\"), \"/../../assets/ui_font_{prefix.lower()}.bin\"));",
        "",
    ]
    return lines


def main() -> None:
    chars = collect_chars()
    lines = [
        "//! 由 assets/make_font.py 生成，勿手工编辑。",
        "//! 字形来源：Noto Sans SC（SIL Open Font License 1.1）。",
        "",
    ]
    lines += make_atlas("BODY", 16, chars)
    lines += make_atlas("TITLE", 24, chars)
    (ROOT / "src/src-core/src/ui/font_data.rs").write_text(
        "\n".join(lines), encoding="utf-8", newline="\n"
    )


if __name__ == "__main__":
    main()
