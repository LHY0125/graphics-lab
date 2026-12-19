"""Word COM 更新目录、替换 SVG 占位符并导出 PDF。"""

from __future__ import annotations

from pathlib import Path

from .builder import OUT_DOCX, OUT_PDF, ReportBuilder


def toc_page_count(path: Path) -> int:
    """统计 PDF 中以“目录”为页眉的页面数，用于检查目录是否只有一页。"""
    import pymupdf

    with pymupdf.open(str(path)) as pdf:
        count = 0
        for page in pdf:
            lines = [line.strip() for line in page.get_text().splitlines() if line.strip()]
            if any(line == "目录" for line in lines[:3]):
                count += 1
        return count


def export_report(report: ReportBuilder) -> None:
    report.save_docx()

    import win32com.client

    word = win32com.client.DispatchEx("Word.Application")
    word.Visible = False
    word.DisplayAlerts = 0
    try:
        document = word.Documents.Open(str(OUT_DOCX))
        # SVG 占位符 → Word 原生矢量图；Word 同时保存 PNG 回退副本。
        for marker, path, width_cm in report.svg_figures:
            search = document.Content
            find = search.Find
            find.ClearFormatting()
            find.Text = marker
            find.Forward = True
            find.Wrap = 0  # wdFindStop
            find.MatchCase = True
            find.Format = False
            if not find.Execute():
                raise RuntimeError(f"找不到 SVG 占位符：{marker}")
            search.Text = ""
            shape = search.InlineShapes.AddPicture(str(path), False, True)
            shape.LockAspectRatio = True
            shape.Width = width_cm * 28.3464567  # cm → pt
            shape.Range.ParagraphFormat.Alignment = 1  # wdAlignParagraphCenter
        document.Fields.Update()
        for toc in document.TablesOfContents:
            toc.Update()
            toc.Range.Font.NameFarEast = "宋体"
            toc.Range.Font.NameAscii = "Times New Roman"
            toc.Range.Font.NameOther = "Times New Roman"
            toc.Range.Font.Size = 12
            toc.Range.Font.Bold = False
        document.Repaginate()
        document.Save()
        pages = document.ComputeStatistics(2)  # wdStatisticPages
        document.ExportAsFixedFormat(str(OUT_PDF), 17)  # wdExportFormatPDF
        document.Close(False)
    finally:
        word.Quit()

    toc_pages = toc_page_count(OUT_PDF)
    if toc_pages != 1:
        raise RuntimeError(
            f"目录应为 1 页，实际为 {toc_pages} 页；请减少 Heading 1/2 条目或调整分节。"
        )

    print("PDF :", OUT_PDF)
    print("PAGES:", pages)
    print("TOC PAGES:", toc_pages)
