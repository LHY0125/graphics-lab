"""使用 Word COM 替换 SVG、更新页码并导出 PDF，随后做结构校验。"""

from __future__ import annotations

import re
from pathlib import Path

from docx import Document
from docx.enum.text import WD_ALIGN_PARAGRAPH
from docx.oxml.ns import qn
from docx.opc.constants import RELATIONSHIP_TYPE as RT
from docx.text.run import Run

from .builder import OUT_DOCX, OUT_PDF, ReportBuilder


REQUIRED_HEADINGS = [
    "一、需求分析与总体设计",
    "1.1 任务目标与功能清单",
    "1.2 总体结构与开发环境",
    "二、程序结果展示",
    "三、核心算法与程序实现",
    "四、程序设计所遇问题及解决",
    "五、工作量与开发过程",
    "5.1 时间投入与阶段成果",
    "5.2 代码与功能完成度统计",
    "5.3 开发日志与版本演进",
    "5.4 工作量与质量自评",
    "六、个人独立完成情况",
    "七、AI辅助工具使用与参考资料",
    "7.1 AI辅助工具使用声明",
    "7.2 参考资料与第三方资源",
    "八、课程学习总结",
    "九、诚信声明",
    "附：提交前自查清单",
]

FORBIDDEN_TEXT = [
    "填写与提交说明",
    "固定题目填I—VI类；自选题目填核定档次",
    "插入最终运行截图，图下注明",
    "示例填写维度",
    "请填写具体题目",
    "@@REPORT_SVG_",
]

CAPTION_PATTERN = re.compile(r"^(图|表)([0-9]+|[A-Z])-([0-9]+) (.+)$")
EXPECTED_FIGURES = [("1", 1), ("1", 2)] + [("2", index) for index in range(1, 8)]
EXPECTED_TABLES = [
    ("1", 1),
    ("1", 2),
    ("2", 1),
    ("4", 1),
    ("5", 1),
    ("5", 2),
    ("5", 3),
    ("6", 1),
    ("7", 1),
    ("A", 1),
]
EXPECTED_RESULT_HEADERS = ["对应功能", "运行结果与图名", "结果说明及验证"]
EXPECTED_FORMULAS = [("3", index) for index in range(1, 13)]
EXPECTED_REFERENCES = 23
EXPECTED_LINKS = (
    "https://github.com/LHY0125/graphics-lab",
    "https://github.com/LHY0125/graphics-lab/commits/main/",
)
PUNCTUATION_ENDINGS = "。．.，,；;：:！!？?）)"
CJK_LATIN_SPACE = re.compile(
    r"(?<=[\u3400-\u4dbf\u4e00-\u9fff])[ \t\u3000]+(?=[A-Za-z0-9])"
    r"|(?<=[A-Za-z0-9])[ \t\u3000]+(?=[\u3400-\u4dbf\u4e00-\u9fff])"
)


def _compact(text: str) -> str:
    return re.sub(r"\s+", "", text)


def _assert_font(run, family: str, size_pt: float, context: str) -> None:
    rpr = run._element.rPr
    fonts = rpr.rFonts if rpr is not None else None
    if fonts is None:
        raise RuntimeError(f"{context}缺少字体设置")
    ascii_name = fonts.get(qn("w:ascii"))
    h_ansi = fonts.get(qn("w:hAnsi"))
    east_asia = fonts.get(qn("w:eastAsia"))
    if family == "宋体":
        valid = (
            ascii_name == "宋体"
            and h_ansi == "宋体"
            and east_asia in (None, "宋体")
        )
    else:
        valid = ascii_name == family and h_ansi == family and east_asia == "宋体"
    if not valid:
        raise RuntimeError(
            f"{context}字体为 ascii={ascii_name}, hAnsi={h_ansi}, eastAsia={east_asia}，"
            f"应为{family}"
        )
    if run.font.size is None or abs(run.font.size.pt - size_pt) > 0.01:
        actual = run.font.size.pt if run.font.size is not None else None
        raise RuntimeError(f"{context}字号为{actual}pt，应为{size_pt}pt")


def _assert_single_spacing(paragraph, context: str) -> None:
    spacing = paragraph.paragraph_format.line_spacing
    if spacing is None or abs(float(spacing) - 1.0) > 0.01:
        raise RuntimeError(f"{context}行距为{spacing}，应为单倍行距")


def _element_text(element) -> str:
    return "".join(node.text or "" for node in element.iter(qn("w:t")))


def _all_document_paragraphs(doc):
    """按文档顺序返回正文与表格单元格内的全部段落。"""
    from docx.text.paragraph import Paragraph

    for child in doc.element.body:
        if child.tag == qn("w:p"):
            yield Paragraph(child, doc)
        elif child.tag == qn("w:tbl"):
            for paragraph_element in child.findall(".//" + qn("w:p")):
                yield Paragraph(paragraph_element, doc)


def _has_drawing(paragraph_element) -> bool:
    return bool(paragraph_element.xpath(".//w:drawing | .//w:pict | .//w:object"))


def _validate_docx_report() -> None:
    doc = Document(str(OUT_DOCX))
    if len(doc.sections) != 1:
        raise RuntimeError(f"报告应为单节纵向页面，实际有{len(doc.sections)}节")
    section = doc.sections[0]
    if section.page_width >= section.page_height:
        raise RuntimeError("报告页面不是纵向")

    # 正文字体、字号、行距与中英文/数字间无空格
    normal = doc.styles["Normal"]
    normal_fonts = normal.element.rPr.rFonts
    if (
        normal_fonts.get(qn("w:ascii")) != "Times New Roman"
        or normal_fonts.get(qn("w:hAnsi")) != "Times New Roman"
        or normal_fonts.get(qn("w:eastAsia")) != "宋体"
    ):
        raise RuntimeError("Normal样式字族不符合中文宋体、英文和数字Times New Roman")
    if normal.font.size is None or abs(normal.font.size.pt - 12.0) > 0.01:
        raise RuntimeError("Normal样式字号不是小四12pt")
    if (
        normal.paragraph_format.line_spacing is None
        or abs(float(normal.paragraph_format.line_spacing) - 1.5) > 0.01
    ):
        raise RuntimeError("正文行距不是1.5倍")

    prose_count = 0
    for paragraph in doc.paragraphs:
        indent = paragraph.paragraph_format.first_line_indent
        if indent is None or abs(indent.cm - 0.85) > 0.05:
            continue
        prose_count += 1
        if CJK_LATIN_SPACE.search(paragraph.text):
            raise RuntimeError(f"正文中英文/数字之间存在空格：{paragraph.text!r}")
    if prose_count < 20:
        raise RuntimeError(f"未识别到足够的正文段落：{prose_count}")

    # 题注：五号宋体、单倍行距、居中，按章连续编号且无末尾标点
    figure_captions = []
    table_captions = []
    for paragraph in _all_document_paragraphs(doc):
        match = CAPTION_PATTERN.match(paragraph.text.strip())
        if not match:
            continue
        kind, chapter, number_text, name = match.groups()
        number = int(number_text)
        if name.rstrip().endswith(tuple(PUNCTUATION_ENDINGS)):
            raise RuntimeError(f"题注名称末尾带有标点：{paragraph.text!r}")
        if paragraph.alignment != WD_ALIGN_PARAGRAPH.CENTER:
            raise RuntimeError(f"题注未居中：{paragraph.text!r}")
        _assert_single_spacing(paragraph, f"题注“{paragraph.text}”")
        if not paragraph.runs:
            raise RuntimeError(f"题注没有文本运行：{paragraph.text!r}")
        for run in paragraph.runs:
            _assert_font(run, "宋体", 10.5, f"题注“{paragraph.text}”")
        target = figure_captions if kind == "图" else table_captions
        target.append((chapter, number))
    if figure_captions != EXPECTED_FIGURES:
        raise RuntimeError(f"图编号顺序异常：{figure_captions}")
    if table_captions != EXPECTED_TABLES:
        raise RuntimeError(f"表编号顺序异常：{table_captions}")

    # 图题位于插图下方，表题位于表格上方；同时覆盖表格单元格内的结果截图
    placed_figures = []
    for element in doc.element.body:
        if element.tag == qn("w:p"):
            if not _has_drawing(element):
                continue
            next_element = element.getnext()
            while next_element is not None and next_element.tag != qn("w:p"):
                next_element = next_element.getnext()
            if next_element is None:
                continue
            match = CAPTION_PATTERN.match(_element_text(next_element).strip())
            if match and match.group(1) == "图":
                placed_figures.append((match.group(2), int(match.group(3))))
        elif element.tag == qn("w:tbl"):
            for row in element.findall(qn("w:tr")):
                for cell in row.findall(qn("w:tc")):
                    paragraphs = cell.findall(qn("w:p"))
                    for index, paragraph_element in enumerate(paragraphs):
                        if not _has_drawing(paragraph_element):
                            continue
                        if index + 1 >= len(paragraphs):
                            continue
                        match = CAPTION_PATTERN.match(
                            _element_text(paragraphs[index + 1]).strip()
                        )
                        if match and match.group(1) == "图":
                            placed_figures.append((match.group(2), int(match.group(3))))
    if placed_figures != EXPECTED_FIGURES:
        raise RuntimeError(f"插图下方图题不全或顺序错误：{placed_figures}")

    body_children = list(doc.element.body)
    tables = [element for element in body_children if element.tag == qn("w:tbl")]
    if len(tables) != len(EXPECTED_TABLES) + 1:
        raise RuntimeError(f"表格数量异常：{len(tables)}（含封面表）")
    placed_tables = []
    seen_cover = False
    for index, element in enumerate(body_children):
        if element.tag != qn("w:tbl"):
            continue
        if not seen_cover:
            seen_cover = True
            continue
        previous = body_children[index - 1] if index > 0 else None
        if previous is None or previous.tag != qn("w:p"):
            raise RuntimeError("表格前缺少表题段落")
        match = CAPTION_PATTERN.match(_element_text(previous).strip())
        if not match or match.group(1) != "表":
            raise RuntimeError("表题不在表格上方或格式错误")
        placed_tables.append((match.group(2), int(match.group(3))))
    if placed_tables != EXPECTED_TABLES:
        raise RuntimeError(f"表格上方表题不全或顺序错误：{placed_tables}")

    # 第二章结果展示必须是与模板一致的三列表格，逐行包含截图、图题和验证说明
    result_tables = []
    for table in doc.tables[1:]:
        if not table.rows:
            continue
        headers = [_compact(cell.text) for cell in table.rows[0].cells]
        if headers == [_compact(header) for header in EXPECTED_RESULT_HEADERS]:
            result_tables.append(table)
    if len(result_tables) != 1:
        raise RuntimeError(f"第二章结果表数量异常：{len(result_tables)}")
    result_table = result_tables[0]
    if len(result_table.columns) != 3:
        raise RuntimeError(f"第二章结果表列数异常：{len(result_table.columns)}")
    if len(result_table.rows) != len(EXPECTED_FIGURES) - 1:
        raise RuntimeError(f"第二章结果表行数异常：{len(result_table.rows)}")
    for row_index, row in enumerate(result_table.rows[1:], start=1):
        cells = row.cells
        if not cells[0].text.strip() or not cells[2].text.strip():
            raise RuntimeError(f"第二章结果表第{row_index}行缺少功能或说明")
        cell_paragraphs = cells[1].paragraphs
        drawing_indexes = [
            index
            for index, paragraph in enumerate(cell_paragraphs)
            if _has_drawing(paragraph._p)
        ]
        if len(drawing_indexes) != 1:
            raise RuntimeError(f"第二章结果表第{row_index}行截图数量异常")
        caption_index = drawing_indexes[0] + 1
        if caption_index >= len(cell_paragraphs):
            raise RuntimeError(f"第二章结果表第{row_index}行缺少图题")
        caption_match = CAPTION_PATTERN.match(cell_paragraphs[caption_index].text.strip())
        if not caption_match or caption_match.group(1) != "图":
            raise RuntimeError(f"第二章结果表第{row_index}行图题不在截图下方")

    # 表格中的文字：五号宋体、单倍行距
    for table_index, table in enumerate(doc.tables[1:], start=1):
        for row in table.rows:
            for cell in row.cells:
                for paragraph in cell.paragraphs:
                    if not paragraph.text.strip():
                        continue
                    _assert_single_spacing(paragraph, f"第{table_index}个正文表单元格")
                    for run in paragraph.runs:
                        _assert_font(run, "宋体", 10.5, f"第{table_index}个正文表单元格")

    # 公式：可编辑 OMML，独立成段，按章连续编号并带居中/右侧制表位
    formula_paragraphs = [
        paragraph
        for paragraph in doc.paragraphs
        if paragraph._p.findall(".//" + qn("m:oMath"))
    ]
    formulas = []
    for paragraph in formula_paragraphs:
        if len(paragraph._p.findall(".//" + qn("m:oMath"))) != 1:
            raise RuntimeError("公式段落必须且只能包含一个OMML公式对象")
        match = re.search(r"\((\d+)-(\d+)\)", paragraph.text)
        if not match:
            raise RuntimeError(f"公式右侧缺少圆括号编号：{paragraph.text!r}")
        formulas.append((match.group(1), int(match.group(2))))
        tabs = (
            paragraph._p.pPr.findall(".//" + qn("w:tab"))
            if paragraph._p.pPr is not None
            else []
        )
        if len(tabs) < 2:
            raise RuntimeError(f"公式缺少居中/右对齐制表位：{paragraph.text!r}")
    if formulas != EXPECTED_FORMULAS:
        raise RuntimeError(f"公式编号顺序异常：{formulas}")

    # 参考文献：五号宋体、单倍行距，编号连续
    references = [
        paragraph
        for paragraph in doc.paragraphs
        if re.match(r"^\[\d+\] ", paragraph.text.strip())
    ]
    if len(references) != EXPECTED_REFERENCES:
        raise RuntimeError(f"参考文献数量异常：{len(references)}")
    for index, paragraph in enumerate(references, start=1):
        prefix = _element_text(paragraph._p).lstrip()
        if not prefix.startswith(f"[{index}] "):
            raise RuntimeError(f"参考文献编号不连续：{prefix[:20]!r}")
        _assert_single_spacing(paragraph, f"参考文献[{index}]")
        for run in paragraph.runs:
            _assert_font(run, "宋体", 10.5, f"参考文献[{index}]")
        for link in paragraph._p.findall(".//" + qn("w:hyperlink")):
            for run_element in link.findall(qn("w:r")):
                run = Run(run_element, paragraph)
                _assert_font(run, "宋体", 10.5, f"参考文献[{index}]链接")

    # 超链接：必须是真正的 Word HYPERLINK 关系，并覆盖仓库和提交记录网址
    external_targets = {
        relation.target_ref
        for relation in doc.part.rels.values()
        if relation.reltype == RT.HYPERLINK and relation.is_external
    }
    for url in EXPECTED_LINKS:
        if url not in external_targets:
            raise RuntimeError(f"DOCX缺少可点击外部超链接：{url}")
    hyperlink_texts = [
        _element_text(link)
        for link in doc.element.body.findall(".//" + qn("w:hyperlink"))
    ]
    if "Commits · LHY0125/graphics-lab" not in hyperlink_texts:
        raise RuntimeError("DOCX缺少5.3提交记录超链接文本")
    if "https://github.com/LHY0125/graphics-lab" not in hyperlink_texts:
        raise RuntimeError("DOCX缺少1.2或7.2仓库超链接文本")


def _replace_svg_markers(report: ReportBuilder, document) -> None:
    for marker, path, width_cm in report.svg_figures:
        if not path.exists():
            raise FileNotFoundError(path)
        search = document.Content
        find = search.Find
        find.ClearFormatting()
        find.Text = marker
        find.Forward = True
        find.Wrap = 0
        find.MatchCase = True
        find.Format = False
        if not find.Execute():
            raise RuntimeError(f"找不到SVG占位符：{marker}")
        search.Text = ""
        shape = search.InlineShapes.AddPicture(str(path), False, True)
        shape.LockAspectRatio = True
        shape.Width = width_cm * 28.3464567  # cm → pt
        shape.Range.ParagraphFormat.Alignment = 1  # 居中


def _validate_pdf(report: ReportBuilder) -> int:
    import pymupdf

    with pymupdf.open(str(OUT_PDF)) as pdf:
        pages = len(pdf)
        page_texts = [page.get_text() for page in pdf]
        link_uris = {
            link.get("uri")
            for page in pdf
            for link in page.get_links()
            if link.get("uri")
        }
        for index, page in enumerate(pdf):
            if page.rect.width > page.rect.height:
                raise RuntimeError(f"PDF第{index + 1}页不是纵向页面")
    for url in EXPECTED_LINKS:
        if url not in link_uris:
            raise RuntimeError(f"PDF缺少可点击超链接：{url}")

    full = _compact("\n".join(page_texts))
    missing = [heading for heading in REQUIRED_HEADINGS if _compact(heading) not in full]
    if missing:
        raise RuntimeError(f"PDF缺少章节标题：{missing}")
    for header in EXPECTED_RESULT_HEADERS:
        if _compact(header) not in full:
            raise RuntimeError(f"PDF缺少第二章结果表表头：{header}")
    for text in FORBIDDEN_TEXT:
        if _compact(text) in full:
            raise RuntimeError(f"PDF仍包含模板提示或占位符：{text}")

    cover = _compact(page_texts[0]) if page_texts else ""
    facts = report.facts
    first_date_text = facts["first_date"].strftime("%Y年%m月%d日")
    end_date_text = facts["end_date"].strftime("%Y年%m月%d日")
    for expected in (
        "《计算机图形学》",
        "课程考查报告",
        "刘航宇",
        "VI类",
        str(facts["code_stats"]["groups"]["total"]["effective_lines"]),
        f"约{facts['total_hours_text']}小时",
        first_date_text,
        end_date_text,
    ):
        if _compact(expected) not in cover:
            raise RuntimeError(f"封面缺少或格式异常：{expected}")

    first_chapter_page = None
    for index, text in enumerate(page_texts):
        if _compact("一、需求分析与总体设计") in _compact(text):
            first_chapter_page = index + 1
            break
    if first_chapter_page != 2:
        raise RuntimeError(
            f"封面应为第1页、正文第一章应从第2页开始，实际第一章在第{first_chapter_page}页"
        )

    stats = report.facts["code_stats"]["groups"]
    total = stats["total"]
    rust = stats["rust"]
    frontend = stats["frontend"]
    for value in (
        str(total["files"]),
        str(total["effective_lines"]),
        str(rust["effective_lines"]),
        str(frontend["effective_lines"]),
    ):
        if value not in full:
            raise RuntimeError(f"代码统计数值未出现在报告中：{value}")
    return pages


def export_report(report: ReportBuilder) -> None:
    report.save_docx()

    import win32com.client

    word = win32com.client.DispatchEx("Word.Application")
    word.Visible = False
    word.DisplayAlerts = 0
    try:
        document = word.Documents.Open(str(OUT_DOCX))
        _replace_svg_markers(report, document)
        document.Fields.Update()
        document.Repaginate()
        document.Save()
        pages = document.ComputeStatistics(2)  # wdStatisticPages
        document.ExportAsFixedFormat(str(OUT_PDF), 17)  # wdExportFormatPDF
        document.Close(False)
    finally:
        word.Quit()

    _validate_docx_report()
    pdf_pages = _validate_pdf(report)
    print("PDF :", OUT_PDF)
    print("PAGES:", pages, "PDF_PAGES:", pdf_pages)
