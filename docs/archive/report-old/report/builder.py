"""报告文档构建器：路径、样式、标题、正文、图表、表格与分节。"""

from __future__ import annotations

import re
from pathlib import Path

from docx import Document
from docx.enum.section import WD_SECTION
from docx.enum.table import WD_ALIGN_VERTICAL, WD_TABLE_ALIGNMENT
from docx.enum.style import WD_STYLE_TYPE
from docx.enum.text import WD_ALIGN_PARAGRAPH, WD_LINE_SPACING, WD_TAB_ALIGNMENT, WD_TAB_LEADER
from docx.oxml import OxmlElement, parse_xml
from docx.oxml.ns import qn
from docx.shared import Cm, Pt, RGBColor

from .omml import M_NS, W_NS

ROOT = Path(__file__).resolve().parents[2]
DOCS = ROOT / "docs"
ASSETS = DOCS / "assets" / "report"
# 需要由 Word COM 插入的 SVG 图：占位符、路径、目标宽度（cm）。
SVG_FIGURES: list[tuple[str, Path, float]] = []
TEMPLATE = DOCS / "计算机图形学考查报告模板.docx"
OUT_DOCX = DOCS / "计算机图形学考核报告-刘航宇-小型图形绘制程序.docx"
OUT_PDF = OUT_DOCX.with_suffix(".pdf")
# 由 CodeInWord 整理、再粘贴回 Word 的附录代码；构建时按顺序消费。
CODE_INSERT = DOCS / "代码插入部分.docx"

doc = Document(str(TEMPLATE))


# ---------------------------------------------------------------------------
# 基础格式
# ---------------------------------------------------------------------------

_CJK = r"\u4e00-\u9fff"
_SPACE_AFTER_CJK = re.compile(rf"(?<=[{_CJK}])\s+(?=[A-Za-z0-9(\u0370-\u03ff])")
_SPACE_BEFORE_CJK = re.compile(rf"(?<=[A-Za-z0-9)\}}\u0370-\u03ff])\s+(?=[{_CJK}])")
_SPACE_AFTER_SUB = re.compile(r"(?<=\})\s+(?=[A-Za-z0-9])")


def normalize_spacing(text: str) -> str:
    """去掉中文与英文/数字之间为了排版插入的空格；保留英文单词之间的空格。"""
    text = _SPACE_AFTER_CJK.sub("", text)
    text = _SPACE_BEFORE_CJK.sub("", text)
    return _SPACE_AFTER_SUB.sub("", text)


def no_auto_space(paragraph) -> None:
    """关闭 Word 的中文/西文、中文/数字自动间距，避免额外的视觉空隙。"""
    ppr = paragraph._p.get_or_add_pPr()
    for tag in ("w:autoSpaceDE", "w:autoSpaceDN"):
        element = ppr.find(qn(tag))
        if element is None:
            element = OxmlElement(tag)
            ppr.append(element)
        element.set(qn("w:val"), "0")


def set_run_font(
    run,
    east: str = "宋体",
    west: str = "Times New Roman",
    size: float = 12,
    bold: bool | None = None,
    color: tuple[int, int, int] | None = None,
) -> None:
    run.font.name = west
    rpr = run._element.get_or_add_rPr()
    fonts = rpr.get_or_add_rFonts()
    fonts.set(qn("w:ascii"), west)
    fonts.set(qn("w:hAnsi"), west)
    fonts.set(qn("w:eastAsia"), east)
    fonts.set(qn("w:cs"), west)
    run.font.size = Pt(size)
    if bold is not None:
        run.bold = bold
    if color is not None:
        run.font.color.rgb = RGBColor(*color)


def add_text(
    paragraph,
    text: str,
    *,
    east: str = "宋体",
    west: str = "Times New Roman",
    size: float = 12,
    bold: bool | None = None,
    color: tuple[int, int, int] | None = None,
):
    run = paragraph.add_run(text)
    set_run_font(run, east=east, west=west, size=size, bold=bold, color=color)
    return run


def add_rich_text(paragraph, text: str, **kwargs):
    """把 X_{sub} 变成带下标的连续文本，其余部分按普通正文绘制。"""
    for part in re.split(r"(_\{[^}]*\})", text):
        if part.startswith("_{") and part.endswith("}"):
            run = add_text(paragraph, part[2:-1], **kwargs)
            run.font.subscript = True
        elif part:
            add_text(paragraph, part, **kwargs)


def body(text: str, indent: bool = True):
    paragraph = doc.add_paragraph()
    paragraph.alignment = WD_ALIGN_PARAGRAPH.JUSTIFY
    fmt = paragraph.paragraph_format
    fmt.line_spacing = 1.3
    fmt.space_before = Pt(0)
    fmt.space_after = Pt(0)
    fmt.first_line_indent = Pt(24) if indent else None
    no_auto_space(paragraph)
    add_rich_text(paragraph, normalize_spacing(text))
    return paragraph


def heading(text: str, level: int):
    paragraph = doc.add_paragraph(style=f"Heading {level}")
    paragraph.alignment = WD_ALIGN_PARAGRAPH.LEFT
    no_auto_space(paragraph)
    fmt = paragraph.paragraph_format
    fmt.space_before = Pt(0)
    fmt.space_after = Pt(0)
    fmt.keep_with_next = True
    if level == 1:
        fmt.line_spacing = 2.0
        add_text(paragraph, text, east="黑体", size=15, bold=False, color=(0, 0, 0))
    elif level == 2:
        fmt.line_spacing = 1.5
        fmt.space_before = Pt(6)
        add_text(paragraph, text, east="宋体", size=14, bold=True, color=(0, 0, 0))
    else:
        fmt.line_spacing = 1.3
        fmt.space_before = Pt(6)
        add_text(paragraph, text, east="宋体", size=12, bold=False, color=(0, 0, 0))
    return paragraph


def caption(text: str):
    paragraph = doc.add_paragraph()
    paragraph.alignment = WD_ALIGN_PARAGRAPH.CENTER
    no_auto_space(paragraph)
    fmt = paragraph.paragraph_format
    fmt.line_spacing = 1.0
    fmt.space_before = Pt(0)
    fmt.space_after = Pt(0)
    fmt.first_line_indent = None
    add_text(paragraph, text, size=10.5)
    return paragraph


def figure(filename: str, text: str, width_cm: float = 12.5):
    path = ASSETS / filename
    if not path.exists() and filename.startswith("tauri/"):
        path = DOCS / "assets" / filename
    if not path.exists():
        raise FileNotFoundError(path)
    paragraph = doc.add_paragraph()
    paragraph.alignment = WD_ALIGN_PARAGRAPH.CENTER
    no_auto_space(paragraph)
    fmt = paragraph.paragraph_format
    fmt.line_spacing = 1.0
    fmt.space_before = Pt(6)
    fmt.space_after = Pt(3)
    fmt.first_line_indent = None
    fmt.keep_with_next = True
    if path.suffix.lower() == ".svg":
        # python-docx 1.2 不能直接解析 SVG；先放唯一占位符，
        # 保存后由 Word 的 InlineShapes.AddPicture 替换为真正的矢量图。
        marker = f"@@SVG_FIGURE_{len(SVG_FIGURES)}@@"
        paragraph.add_run(marker)
        SVG_FIGURES.append((marker, path, width_cm))
    else:
        paragraph.add_run().add_picture(str(path), width=Cm(width_cm))
    return caption(text)


def table(
    text: str,
    headers: list[str],
    rows: list[list[str]],
    widths: list[float],
):
    cap = caption(text)
    cap.paragraph_format.keep_with_next = True
    tbl = doc.add_table(rows=1, cols=len(headers))
    set_table_borders(tbl)
    tbl.alignment = WD_TABLE_ALIGNMENT.CENTER
    tbl.autofit = False
    for index, width in enumerate(widths):
        for cell in tbl.columns[index].cells:
            cell.width = Cm(width)
    for index, value in enumerate(headers):
        cell = tbl.rows[0].cells[index]
        cell.width = Cm(widths[index])
        cell.vertical_alignment = WD_ALIGN_VERTICAL.CENTER
        set_header_bottom_border(cell)
        p = cell.paragraphs[0]
        p.alignment = WD_ALIGN_PARAGRAPH.CENTER
        p.paragraph_format.line_spacing = 1.0
        p.paragraph_format.space_before = Pt(0)
        p.paragraph_format.space_after = Pt(0)
        no_auto_space(p)
        add_text(p, normalize_spacing(value), size=10.5, bold=True)
    tr_pr = tbl.rows[0]._tr.get_or_add_trPr()
    tr_pr.append(OxmlElement("w:tblHeader"))
    for row in rows:
        cells = tbl.add_row().cells
        for index, value in enumerate(row):
            cell = cells[index]
            cell.width = Cm(widths[index])
            cell.vertical_alignment = WD_ALIGN_VERTICAL.CENTER
            p = cell.paragraphs[0]
            p.alignment = WD_ALIGN_PARAGRAPH.CENTER if index != 1 else WD_ALIGN_PARAGRAPH.LEFT
            p.paragraph_format.line_spacing = 1.0
            p.paragraph_format.space_before = Pt(0)
            p.paragraph_format.space_after = Pt(0)
            no_auto_space(p)
            add_text(p, normalize_spacing(value), size=10.5)
    set_table_cell_margins(tbl)
    return tbl


def set_table_borders(tbl) -> None:
    """三线表：仅保留顶线、底线，表头下线在表头单元格上单独添加。"""
    tbl_pr = tbl._tbl.tblPr
    borders = OxmlElement("w:tblBorders")
    for side in ("top", "bottom"):
        element = OxmlElement(f"w:{side}")
        element.set(qn("w:val"), "single")
        element.set(qn("w:sz"), "12")
        element.set(qn("w:space"), "0")
        element.set(qn("w:color"), "000000")
        borders.append(element)
    for side in ("left", "right", "insideH", "insideV"):
        element = OxmlElement(f"w:{side}")
        element.set(qn("w:val"), "nil")
        borders.append(element)
    tbl_pr.append(borders)


def set_header_bottom_border(cell) -> None:
    tc_pr = cell._tc.get_or_add_tcPr()
    borders = OxmlElement("w:tcBorders")
    bottom = OxmlElement("w:bottom")
    bottom.set(qn("w:val"), "single")
    bottom.set(qn("w:sz"), "8")
    bottom.set(qn("w:space"), "0")
    bottom.set(qn("w:color"), "000000")
    borders.append(bottom)
    tc_pr.append(borders)


def set_table_cell_margins(tbl) -> None:
    tbl_pr = tbl._tbl.tblPr
    mar = OxmlElement("w:tblCellMar")
    for side in ("top", "left", "bottom", "right"):
        element = OxmlElement(f"w:{side}")
        element.set(qn("w:w"), "40" if side in ("left", "right") else "20")
        element.set(qn("w:type"), "dxa")
        mar.append(element)
    tbl_pr.append(mar)

def formula(inner: str, number: str):
    p = doc.add_paragraph()
    fmt = p.paragraph_format
    fmt.line_spacing = 1.3
    fmt.space_before = Pt(6)
    fmt.space_after = Pt(6)
    fmt.first_line_indent = None
    fmt.tab_stops.add_tab_stop(Cm(7.3), WD_TAB_ALIGNMENT.CENTER)
    fmt.tab_stops.add_tab_stop(Cm(14.6), WD_TAB_ALIGNMENT.RIGHT)
    p.add_run().add_tab()
    p._p.append(parse_xml(f'<m:oMath xmlns:m="{M_NS}" xmlns:w="{W_NS}">{inner}</m:oMath>'))
    run = p.add_run()
    run.add_tab()
    add_text(p, f"({number})", size=12)
    return p


def field(paragraph, instruction: str, placeholder: str, size: float = 9) -> None:
    paragraph.alignment = WD_ALIGN_PARAGRAPH.CENTER
    run = paragraph.add_run()
    set_run_font(run, size=size)
    begin = OxmlElement("w:fldChar")
    begin.set(qn("w:fldCharType"), "begin")
    instr = OxmlElement("w:instrText")
    instr.set(qn("xml:space"), "preserve")
    instr.text = instruction
    separate = OxmlElement("w:fldChar")
    separate.set(qn("w:fldCharType"), "separate")
    text = OxmlElement("w:t")
    text.text = placeholder
    end = OxmlElement("w:fldChar")
    end.set(qn("w:fldCharType"), "end")
    run._r.append(begin)
    run._r.append(instr)
    run._r.append(separate)
    run._r.append(text)
    run._r.append(end)


def page_numbering(section, fmt: str, start: int) -> None:
    sect_pr = section._sectPr
    pg = sect_pr.find(qn("w:pgNumType"))
    if pg is None:
        pg = OxmlElement("w:pgNumType")
        cols = sect_pr.find(qn("w:cols"))
        if cols is not None:
            cols.addprevious(pg)
        else:
            sect_pr.append(pg)
    pg.set(qn("w:fmt"), fmt)
    pg.set(qn("w:start"), str(start))


def header(section, text: str) -> None:
    section.header.is_linked_to_previous = False
    p = section.header.paragraphs[0]
    p.text = ""
    p.alignment = WD_ALIGN_PARAGRAPH.CENTER
    p.paragraph_format.space_after = Pt(0)
    add_text(p, text, size=9)
    ppr = p._p.get_or_add_pPr()
    borders = OxmlElement("w:pBdr")
    bottom = OxmlElement("w:bottom")
    bottom.set(qn("w:val"), "single")
    bottom.set(qn("w:sz"), "6")
    bottom.set(qn("w:space"), "1")
    bottom.set(qn("w:color"), "000000")
    borders.append(bottom)
    ppr.append(borders)


def footer(section, placeholder: str) -> None:
    section.footer.is_linked_to_previous = False
    p = section.footer.paragraphs[0]
    p.text = ""
    field(p, " PAGE ", placeholder, size=9)


# ---------------------------------------------------------------------------
# 样式
# ---------------------------------------------------------------------------

normal = doc.styles["Normal"]
normal.font.name = "Times New Roman"
normal.font.size = Pt(12)
normal.element.rPr.rFonts.set(qn("w:eastAsia"), "宋体")
normal.paragraph_format.line_spacing = 1.3
normal.paragraph_format.space_before = Pt(0)
normal.paragraph_format.space_after = Pt(0)
for _tag in ("w:autoSpaceDE", "w:autoSpaceDN"):
    _element = OxmlElement(_tag)
    _element.set(qn("w:val"), "0")
    normal.element.get_or_add_pPr().append(_element)

for level, (name, east, size, bold, spacing) in enumerate([
    ("Heading 1", "黑体", 15, False, 2.0),
    ("Heading 2", "宋体", 14, True, 1.5),
    ("Heading 3", "宋体", 12, False, 1.3),
], start=1):
    try:
        style = doc.styles[name]
    except KeyError:
        style = doc.styles.add_style(name, WD_STYLE_TYPE.PARAGRAPH)
        style.base_style = doc.styles["Normal"]
    style.font.name = "Times New Roman"
    style.font.size = Pt(size)
    style.font.bold = bold
    style.font.color.rgb = RGBColor(0, 0, 0)
    style.element.get_or_add_rPr().get_or_add_rFonts().set(qn("w:eastAsia"), east)
    style.paragraph_format.line_spacing = spacing
    style.paragraph_format.space_before = Pt(0)
    style.paragraph_format.space_after = Pt(0)
    ppr = style.element.get_or_add_pPr()
    outline = ppr.find(qn("w:outlineLvl"))
    if outline is None:
        outline = OxmlElement("w:outlineLvl")
        ppr.append(outline)
    outline.set(qn("w:val"), str(level - 1))
    for _tag in ("w:autoSpaceDE", "w:autoSpaceDN"):
        _element = OxmlElement(_tag)
        _element.set(qn("w:val"), "0")
        style.element.get_or_add_pPr().append(_element)

# 目录样式（Word 更新域后会套用 TOC 1..3）
for level in (1, 2, 3):
    style_name = f"TOC {level}"
    try:
        style = doc.styles[style_name]
    except KeyError:
        style = doc.styles.add_style(style_name, WD_STYLE_TYPE.PARAGRAPH)
    style.font.name = "Times New Roman"
    style.font.size = Pt(12)
    style.font.bold = False
    style.element.rPr.rFonts.set(qn("w:eastAsia"), "宋体")
    style.paragraph_format.line_spacing = 1.3
    style.paragraph_format.space_before = Pt(0)
    style.paragraph_format.space_after = Pt(0)
    style.paragraph_format.left_indent = Cm(0.0 if level == 1 else 0.74 * (level - 1))
    style.paragraph_format.tab_stops.add_tab_stop(
        Cm(14.6), WD_TAB_ALIGNMENT.RIGHT, WD_TAB_LEADER.DOTS
    )
    for _tag in ("w:autoSpaceDE", "w:autoSpaceDN"):
        _element = OxmlElement(_tag)
        _element.set(qn("w:val"), "0")
        style.element.get_or_add_pPr().append(_element)

# ---------------------------------------------------------------------------
# 封面
# ---------------------------------------------------------------------------

cover = doc.sections[0]
cover.header.is_linked_to_previous = False
cover.footer.is_linked_to_previous = False

# 封面保持模板原样，由用户自行填写；正文样式改为 1.3 倍行距后，
# 需把封面段落恢复为单倍行距，避免模板封面被挤到第二页。
for paragraph in doc.paragraphs[:20]:
    paragraph.paragraph_format.line_spacing = 1.0
# 删除模板封面后的示例目录/正文，只保留封面。
for paragraph in list(doc.paragraphs[20:]):
    paragraph._element.getparent().remove(paragraph._element)

# ---------------------------------------------------------------------------
# 目录 section
# ---------------------------------------------------------------------------

toc_section = doc.add_section(WD_SECTION.NEW_PAGE)
header(toc_section, "目录")
footer(toc_section, "I")
page_numbering(toc_section, "upperRoman", 1)

toc_title = doc.add_paragraph()
toc_title.alignment = WD_ALIGN_PARAGRAPH.CENTER
toc_title.paragraph_format.line_spacing = 2.0
toc_title.paragraph_format.space_after = Pt(12)
add_text(toc_title, "目录", east="黑体", size=15)

toc_paragraph = doc.add_paragraph()
toc_paragraph.paragraph_format.line_spacing = 1.3
field(toc_paragraph, ' TOC \\o "1-3" \\h \\z \\u ', "右键更新目录", size=12)

# ---------------------------------------------------------------------------
# 正文 section
# ---------------------------------------------------------------------------

body_section = doc.add_section(WD_SECTION.NEW_PAGE)
header(body_section, "《计算机图形学》课程考查报告")
footer(body_section, "1")
page_numbering(body_section, "decimal", 1)

class ReportBuilder:
    """报告文档门面：排版工具仍复用本模块函数，内容层只接触实例。"""

    def __init__(self):
        self.doc = doc
        self.svg_figures = SVG_FIGURES
        # 延迟导入，避免 code_blocks -> builder 的循环导入。
        from .code_blocks import CodeBlocks
        self.code_blocks = CodeBlocks(CODE_INSERT)

    def body(self, text: str, indent: bool = True):
        return body(text, indent)

    def heading(self, text: str, level: int):
        return heading(text, level)

    def caption(self, text: str):
        return caption(text)

    def figure(self, filename: str, text: str, width_cm: float = 12.5):
        return figure(filename, text, width_cm)

    def table(self, text: str, headers: list[str], rows: list[list[str]], widths: list[float]):
        return table(text, headers, rows, widths)

    def formula(self, inner: str, number: str):
        return formula(inner, number)

    def code_block(self, lines: list[str]) -> None:
        self.code_blocks.add(self.doc, lines)

    def add_reference(self, index: int, ref: str) -> None:
        p = self.doc.add_paragraph()
        no_auto_space(p)
        fmt = p.paragraph_format
        fmt.line_spacing = 1.0
        fmt.space_before = Pt(0)
        fmt.space_after = Pt(0)
        fmt.left_indent = Cm(0.74)
        fmt.first_line_indent = Cm(-0.74)
        add_text(p, f"[{index}] {ref}", size=10.5)

    def align_left_cells(self, table) -> None:
        for row in table.rows[1:]:
            for cell in row.cells[1:]:
                for paragraph in cell.paragraphs:
                    paragraph.alignment = WD_ALIGN_PARAGRAPH.LEFT

    def save_docx(self) -> Path:
        self.doc.core_properties.title = "小型图形绘制程序——自编 CPU 光栅化与光线跟踪"
        self.doc.core_properties.author = "刘航宇"
        self.doc.core_properties.subject = "《计算机图形学》课程考查报告"
        self.doc.save(str(OUT_DOCX))
        print("DOCX:", OUT_DOCX)
        return OUT_DOCX
