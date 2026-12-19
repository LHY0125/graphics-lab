#!/usr/bin/env python3
"""统计报告使用的有效代码行数。

统计范围（与报告口径一致）：
- Rust 端：src/src-core/src/**/*.rs、src/src-tauri/src/**/*.rs、
  src/src-core/build.rs、src/src-tauri/build.rs；
- 前端 GUI 端：src/ui/src 下的 .ts/.vue/.css 以及 src/ui/index.html。

有效代码行指去掉空行和纯注释行后的行数；行尾注释不改变该行计入代码行。
Rust 文件中的内联测试与前端 scene.test.ts 位于源码目录内，随所在文件一并统计。
不统计 node_modules、target、dist、gen、配置锁定文件与文档/资产脚本。
"""

from __future__ import annotations

import argparse
import json
from dataclasses import asdict, dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]

SCOPE_NOTE = (
    "统计范围：Rust 端为 src/src-core/src/**/*.rs、src/src-tauri/src/**/*.rs "
    "及两个 build.rs；前端 GUI 端为 src/ui/src 下的 .ts/.vue/.css 与 "
    "src/ui/index.html。不含依赖库、生成缓存、构建配置与文档/资产脚本。"
)
METRIC_NOTE = (
    "有效代码行：去除空行和纯注释行后的行数；带行尾注释的代码行计入代码行。"
    "Rust 内联测试与 scene.test.ts 随所在源码目录一并统计。"
)


@dataclass
class CategoryStats:
    key: str
    name: str
    files: int
    total_lines: int
    blank_lines: int
    comment_lines: int
    effective_lines: int


def _specs() -> list[tuple[str, str, list[str]]]:
    return [
        (
            "rust_core",
            "Rust 核心库（src/src-core/src）",
            ["src/src-core/src/**/*.rs"],
        ),
        (
            "rust_tauri",
            "Tauri 后端（src/src-tauri/src）",
            ["src/src-tauri/src/**/*.rs"],
        ),
        (
            "rust_build",
            "Rust 构建脚本（build.rs）",
            ["src/src-core/build.rs", "src/src-tauri/build.rs"],
        ),
        (
            "frontend_gui",
            "前端 GUI（src/ui/src + index.html）",
            [
                "src/ui/src/**/*.ts",
                "src/ui/src/**/*.vue",
                "src/ui/src/**/*.css",
                "src/ui/index.html",
            ],
        ),
    ]


def _expand(root: Path, patterns: list[str]) -> list[Path]:
    files: set[Path] = set()
    for pattern in patterns:
        for path in root.glob(pattern):
            if path.is_file():
                files.add(path)
    return sorted(files, key=lambda item: str(item).lower())


def _comment_syntax(suffix: str) -> tuple[bool, bool, bool]:
    """返回 (支持 //，支持 /* */，支持 <!-- -->)。"""
    suffix = suffix.lower()
    slash = suffix in {".rs", ".ts", ".vue"}
    block = suffix in {".rs", ".ts", ".css", ".vue"}
    html = suffix in {".html", ".vue"}
    return slash, block, html


def _classify_lines(source: str, suffix: str) -> tuple[int, int, int]:
    """返回 (空行, 纯注释行, 有效代码行)。"""
    slash, block, html = _comment_syntax(suffix)
    block_kind: str | None = None
    blank = comment = code = 0

    for line in source.splitlines():
        has_code = False
        i = 0
        length = len(line)
        while i < length:
            if block_kind is not None:
                if block_kind == "html":
                    end = line.find("-->", i)
                    if end < 0:
                        i = length
                        break
                    block_kind = None
                    i = end + 3
                    continue
                end = line.find("*/", i)
                if end < 0:
                    i = length
                    break
                block_kind = None
                i = end + 2
                continue

            ch = line[i]
            if ch.isspace():
                i += 1
                continue
            if html and line.startswith("<!--", i):
                end = line.find("-->", i + 4)
                if end < 0:
                    block_kind = "html"
                    break
                i = end + 3
                continue
            if block and line.startswith("/*", i):
                end = line.find("*/", i + 2)
                if end < 0:
                    block_kind = "block"
                    break
                i = end + 2
                continue
            if slash and line.startswith("//", i):
                break
            if ch in ('"', "'", "`"):
                has_code = True
                quote = ch
                i += 1
                while i < length:
                    if line[i] == "\\":
                        i += 2
                        continue
                    if line[i] == quote:
                        i += 1
                        break
                    i += 1
                continue
            has_code = True
            i += 1

        stripped = line.strip()
        if not stripped:
            blank += 1
        elif has_code:
            code += 1
        else:
            comment += 1

    return blank, comment, code


def _count_category(root: Path, key: str, name: str, patterns: list[str]) -> CategoryStats:
    files = _expand(root, patterns)
    total = blank = comment = effective = 0
    for path in files:
        source = path.read_text(encoding="utf-8", errors="ignore")
        file_total = len(source.splitlines())
        file_blank, file_comment, file_effective = _classify_lines(source, path.suffix)
        total += file_total
        blank += file_blank
        comment += file_comment
        effective += file_effective
    return CategoryStats(
        key=key,
        name=name,
        files=len(files),
        total_lines=total,
        blank_lines=blank,
        comment_lines=comment,
        effective_lines=effective,
    )


def collect_stats(root: Path | None = None) -> dict:
    """收集统计结果；报告生成器直接复用该函数。"""
    base = (root or ROOT).resolve()
    categories = [
        _count_category(base, key, name, patterns)
        for key, name, patterns in _specs()
    ]
    rust = [item for item in categories if item.key.startswith("rust_")]
    frontend = [item for item in categories if item.key == "frontend_gui"]

    def merge(items: list[CategoryStats], key: str, name: str) -> CategoryStats:
        return CategoryStats(
            key=key,
            name=name,
            files=sum(item.files for item in items),
            total_lines=sum(item.total_lines for item in items),
            blank_lines=sum(item.blank_lines for item in items),
            comment_lines=sum(item.comment_lines for item in items),
            effective_lines=sum(item.effective_lines for item in items),
        )

    rust_total = merge(rust, "rust_total", "Rust 端合计")
    frontend_total = merge(frontend, "frontend_total", "前端 GUI 端合计")
    grand_total = merge([rust_total, frontend_total], "total", "合计")
    return {
        "root": str(base),
        "scope_note": SCOPE_NOTE,
        "metric_note": METRIC_NOTE,
        "categories": [asdict(item) for item in categories],
        "groups": {
            "rust": asdict(rust_total),
            "frontend": asdict(frontend_total),
            "total": asdict(grand_total),
        },
    }


def _markdown(stats: dict) -> str:
    lines = [
        "| 统计项 | 源文件数 | 物理行数 | 空行 | 纯注释行 | 有效代码行 |",
        "|---|---:|---:|---:|---:|---:|",
    ]
    for item in stats["categories"]:
        lines.append(
            f"| {item['name']} | {item['files']} | {item['total_lines']} | "
            f"{item['blank_lines']} | {item['comment_lines']} | {item['effective_lines']} |"
        )
    groups = stats["groups"]
    for label, key in (("Rust 端合计", "rust"), ("前端 GUI 端合计", "frontend"), ("项目合计", "total")):
        item = groups[key]
        lines.append(
            f"| **{label}** | **{item['files']}** | **{item['total_lines']}** | "
            f"**{item['blank_lines']}** | **{item['comment_lines']}** | **{item['effective_lines']}** |"
        )
    lines.extend(["", f"口径：{stats['scope_note']}{stats['metric_note']}"])
    return "\n".join(lines)


def main() -> None:
    parser = argparse.ArgumentParser(description="统计课程报告用有效代码行数")
    parser.add_argument("--json", action="store_true", help="输出 JSON")
    args = parser.parse_args()
    stats = collect_stats()
    if args.json:
        print(json.dumps(stats, ensure_ascii=False, indent=2))
    else:
        print(_markdown(stats))


if __name__ == "__main__":
    main()
