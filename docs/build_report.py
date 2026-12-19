#!/usr/bin/env python3
"""生成新版《计算机图形学》课程考查报告并导出 PDF。

入口位于 docs/build_report.py，实际实现位于 docs/scripts/report/。
要求本机安装 Word 以更新页码、嵌入 SVG 流程图并导出 PDF。
"""

from __future__ import annotations

import sys
from pathlib import Path

DOCS_DIR = Path(__file__).resolve().parent
if str(DOCS_DIR) not in sys.path:
    sys.path.insert(0, str(DOCS_DIR))

from scripts.report.builder import ReportBuilder  # noqa: E402
from scripts.report.content import build_content  # noqa: E402
from scripts.report.export import export_report  # noqa: E402
from scripts.report.facts import build_facts  # noqa: E402


def main() -> None:
    facts = build_facts()
    report = ReportBuilder(facts)
    build_content(report)
    export_report(report)


if __name__ == "__main__":
    main()
