#!/usr/bin/env python3
"""生成《计算机图形学》课程考查报告（小型图形绘制程序）。

运行：
    D:/settings/Language/Python/venvs/uv_env/Scripts/python.exe docs/build_report.py

依赖：python-docx、Pillow、PyMuPDF、pywin32（Word COM 用于更新目录与导出 PDF）。
图片由 graphics-lab 的 --shot 输出转换而来；流程图源文件为 docs/assets/report/*.drawio，
构建时使用对应的 *.drawio.svg 并通过 Word 嵌入矢量图。
附录代码按顺序从 docs/代码插入部分.docx 读取，并统一套用 Rust 语法配色；
行数或内容与 content.py 中的 code_block 不一致时直接报错，避免再次手工插入造成代码错位。

实现拆分：
    report/builder.py      文档、样式、标题、图表与分节
    report/code_blocks.py  代码插入文档、Rust 词法配色与校验
    report/omml.py         OMML 公式片段
    report/content.py      正文、参考文献与附录说明
    report/export.py       Word COM、目录检查与 PDF 导出
"""

from report.builder import ReportBuilder
from report.content import build_content
from report.export import export_report


def main() -> None:
    report = ReportBuilder()
    build_content(report)
    export_report(report)


if __name__ == "__main__":
    main()
