#!/usr/bin/env python3
"""生成《计算机图形学》课程考查报告（小型图形绘制程序）。

运行：
    D:/settings/Language/Python/venvs/uv_env/Scripts/python.exe docs/build_report.py

依赖：python-docx、Pillow、pywin32（Word COM 用于更新目录与导出 PDF）。
图片由 graphics-lab 的 --shot 输出转换而来；流程图源文件为 docs/assets/report/*.drawio。
"""

from __future__ import annotations

import re
from pathlib import Path
from xml.sax.saxutils import escape

from docx import Document
from docx.enum.section import WD_SECTION
from docx.enum.table import WD_ALIGN_VERTICAL, WD_TABLE_ALIGNMENT
from docx.enum.style import WD_STYLE_TYPE
from docx.enum.text import WD_ALIGN_PARAGRAPH, WD_LINE_SPACING, WD_TAB_ALIGNMENT, WD_TAB_LEADER
from docx.oxml import OxmlElement, parse_xml
from docx.oxml.ns import qn
from docx.shared import Cm, Pt, RGBColor

ROOT = Path(__file__).resolve().parent.parent
DOCS = ROOT / "docs"
ASSETS = DOCS / "assets" / "report"
TEMPLATE = DOCS / "计算机图形学考查报告模板.docx"
OUT_DOCX = DOCS / "计算机图形学考核报告-刘航宇-小型图形绘制程序.docx"
OUT_PDF = OUT_DOCX.with_suffix(".pdf")

M_NS = "http://schemas.openxmlformats.org/officeDocument/2006/math"
W_NS = "http://schemas.openxmlformats.org/wordprocessingml/2006/main"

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


CODE_KEYWORDS = {
    "as", "const", "else", "false", "fn", "for", "if", "impl", "in",
    "let", "loop", "match", "move", "mut", "pub", "ref", "return",
    "self", "Self", "static", "struct", "true", "use", "while",
}
_CODE_TOKEN = re.compile(
    r"\b(" + "|".join(sorted(CODE_KEYWORDS, key=len, reverse=True)) + r")\b"
)


def add_code_runs(paragraph, line: str) -> None:
    """按模板的代码配色：关键字蓝色加粗，普通代码黑色，空白深灰。"""
    for part in _CODE_TOKEN.split(line):
        if not part:
            continue
        keyword = part in CODE_KEYWORDS
        run = paragraph.add_run(part)
        set_run_font(
            run,
            east="宋体",
            west="Consolas",
            size=10.5,
            bold=True if keyword else None,
            color=(0x00, 0x66, 0x99) if keyword else (
                (0x33, 0x33, 0x33) if not part.strip() else (0x00, 0x00, 0x00)
            ),
        )
        for t in run._element.findall(qn("w:t")):
            t.set(qn("xml:space"), "preserve")


def code_block(lines: list[str]) -> None:
    for line in lines:
        p = doc.add_paragraph()
        no_auto_space(p)
        fmt = p.paragraph_format
        fmt.line_spacing = Pt(15)
        fmt.line_spacing_rule = WD_LINE_SPACING.AT_LEAST
        fmt.space_before = Pt(0)
        fmt.space_after = Pt(0)
        fmt.first_line_indent = None
        ppr = p._p.get_or_add_pPr()
        shd = OxmlElement("w:shd")
        shd.set(qn("w:val"), "clear")
        shd.set(qn("w:color"), "auto")
        shd.set(qn("w:fill"), "FFFFFF")
        ppr.append(shd)
        # 与模板一致：段落级字体声明保留中文宋体回退，避免 Word 精简属性。
        rpr = ppr.find(qn("w:rPr"))
        if rpr is None:
            rpr = OxmlElement("w:rPr")
            ppr.append(rpr)
        fonts = rpr.find(qn("w:rFonts"))
        if fonts is None:
            fonts = OxmlElement("w:rFonts")
            rpr.append(fonts)
        fonts.set(qn("w:ascii"), "Consolas")
        fonts.set(qn("w:eastAsia"), "宋体")
        fonts.set(qn("w:hAnsi"), "Consolas")
        fonts.set(qn("w:cs"), "宋体")
        # 段落标记/空白也使用代码字号与颜色，避免 Word 把空格回退为正文 12pt。
        for tag, value in (
            ("w:color", None),
            ("w:sz", "21"),
            ("w:szCs", "21"),
        ):
            element = rpr.find(qn(tag))
            if element is None:
                element = OxmlElement(tag)
                rpr.append(element)
            if tag == "w:color":
                element.set(qn("w:val"), "333333")
            else:
                element.set(qn("w:val"), value)
        add_code_runs(p, line if line else " ")


# ---------------------------------------------------------------------------
# OMML 公式
# ---------------------------------------------------------------------------

def mr(text: str) -> str:
    return f'<m:r><m:t xml:space="preserve">{escape(text)}</m:t></m:r>'


def msub(base: str, sub: str) -> str:
    return f"<m:sSub><m:e>{base}</m:e><m:sub>{sub}</m:sub></m:sSub>"


def msup(base: str, sup: str) -> str:
    return f"<m:sSup><m:e>{base}</m:e><m:sup>{sup}</m:sup></m:sSup>"


def mfrac(num: str, den: str) -> str:
    return f"<m:f><m:num>{num}</m:num><m:den>{den}</m:den></m:f>"


def msqrt(expr: str) -> str:
    return (
        "<m:rad><m:radPr><m:degHide m:val=\"1\"/></m:radPr><m:deg/>"
        f"<m:e>{expr}</m:e></m:rad>"
    )


def msum(expr: str, subscript: str) -> str:
    return (
        '<m:nary><m:naryPr><m:chr m:val="∑"/><m:limLoc m:val="undOvr"/></m:naryPr>'
        f"<m:sub>{subscript}</m:sub><m:sup/><m:e>{expr}</m:e></m:nary>"
    )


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

# =========================== 1 程序结果展示 ===============================

heading("1 程序结果展示", 1)
body(
    "本作品是一个用 Rust 2021 从零实现的 CPU 图形绘制与光线跟踪程序，窗口尺寸为 "
    "1440×960 物理像素，界面使用中文。程序不调用 OpenGL、DirectX 等图形 API，"
    "也不使用游戏引擎；除窗口库 minifb 外没有第三方 crate，直线、圆、三角形填充、"
    "矩阵变换、裁剪、投影、消隐、光照、纹理采样和光线求交全部由本项目的代码计算[1]。"
)
body(
    "程序共七个页面，用 F1–F7 切换：图元光栅化、二维变换、直线裁剪、三维模型、"
    "光照、纹理和光线跟踪。S 键保存当前页 PPM，Esc 退出；无窗口模式执行 "
    "cargo run --release -- --shot 可一次输出七页图片，便于报告插图。"
)

heading("1.1 运行环境与页面总览", 2)
body(
    "开发与测试环境为 Windows 10/11、Rust stable（x86_64-pc-windows-gnu）和 "
    "minifb 0.29[9]。逻辑布局固定为 960×640，画布按 1.5 倍换算到 1440×960 物理像素；"
    "启动时声明 DPI 感知，避免 Windows 再次放大导致文字发虚。程序以单个二进制运行，"
    "不需要网络、图片或模型文件，OBJ 立方体与中文字形都编译进可执行文件。"
)
body(
    "七个页面分别覆盖任务书的 14 项要求：F1 覆盖基本图元，F2 覆盖二维基本与复合变换，"
    "F3 覆盖两种直线裁剪，F4 覆盖三维变换、模型读取、观察、投影与消隐，F5 覆盖三种光照，"
    "F6 覆盖三种纹理，F7 覆盖光线跟踪与阴影。所有页面都可以现场切换开关或改变参数，"
    "不是预先渲染的图片。"
)

heading("1.2 图元与二维变换", 2)
body(
    "图 1-1 是图元页。两条斜线使用 Bresenham 整数算法，覆盖全部八个卦限；圆使用中点圆"
    "算法，只计算一个八分圆后对称写出其余部分；三角形使用边函数逐像素判断内外，"
    "并同时接受顺时针与逆时针两种顶点顺序。页面右上角的面板标出了当前使用的算法。"
)
figure("fig1_1_primitives.png", "图1-1 图元光栅化页")
body(
    "图 1-2 是二维变换页。灰色轮廓是变换前的四边形，青色轮廓是变换后的结果，"
    "两个金色十字分别是原始中心与可移动的变换中心。程序按“缩放 → 镜像 → 错切 → 旋转 → "
    "绕任意中心 → 平移”的顺序复合 3×3 齐次矩阵；用 A/D 键移动中心，方向键旋转，"
    "Q/E 与 U/O 分别缩放两个轴，PageUp/PageDown 控制错切，M 键切换镜像。"
)
figure("fig1_2_transforms.png", "图1-2 二维变换页")

heading("1.3 直线裁剪与三维模型", 2)
body(
    "图 1-3 是直线裁剪页。白色矩形是裁剪窗口，灰色线段是裁剪前的原始线段，彩色线段是"
    "裁剪结果。程序同时实现了 Cohen–Sutherland 编码裁剪与 Liang–Barsky 参数裁剪，"
    "按 T 键切换；两种算法共享同一组测试用例，并对反向矩形与边界重合等退化情况保持一致。"
)
figure("fig1_3_clipping.png", "图1-3 直线裁剪页")
body(
    "图 1-4 是三维模型页。程序读取内嵌的 OBJ 立方体，经过模型变换、LookAt 观察变换和"
    "投影进入裁剪空间；1/2/3/4 键切换一点、两点、三点透视与正交投影。C 键开关背面剔除，"
    "Z 键开关 Z 缓冲，R 键颠倒三角形绘制顺序，用于观察消隐与画家算法覆盖的差异。"
    "Q/E、U/O、[/] 分别缩放 X/Y/Z 三个轴，5/6/7 独立切换三轴镜像，PageUp/PageDown 错切；"
    "面板实时显示三角形数与剔除数。"
)
figure("fig1_4_model.png", "图1-4 三维模型页")

heading("1.4 光照与纹理", 2)
body(
    "图 1-5 用同一个球体并排展示均匀着色、平滑着色与 Phong 着色。均匀着色对每个三角形"
    "只计算一次面法线，球面能看到明显的多边形棱面；平滑着色在三个顶点分别计算颜色后插值，"
    "高光被拉成较大的块；Phong 着色逐像素插值并归一化法线，高光最集中、明暗过渡最平滑。"
    "三种模式使用同一方向光、同一材质参数，差异完全来自着色频率与法线处理。"
)
figure("fig1_5_lighting.png", "图1-5 光照页")
body(
    "图 1-6 用三个球体展示颜色纹理、几何纹理与环境纹理。颜色纹理按球面 UV 采样 8×8 红白"
    "棋盘；几何纹理用正弦高度场求切线空间梯度，扰动法线后再做 Phong 着色，球面出现凹凸"
    "高光；环境纹理把视线按法线反射后采样程序化天空、地平线与太阳亮斑，形成镜面金属感。"
)
figure("fig1_6_textures.png", "图1-6 纹理页")

heading("1.5 光线跟踪与阴影", 2)
body(
    "图 1-7 是 CPU 光线跟踪页。场景包含三个球体与棋盘地面，主光线按 2×2 超采样发射；"
    "每个交点向点光源发射阴影射线，被球体遮挡的位置只保留环境光，因此地面能看到清晰的"
    "硬阴影。中间球体反射率 0.9，递归追踪三次，能反射出两侧球体、地面与天空；左右球体"
    "保留少量反射，表面能看到棋盘的暗纹。"
)
figure("fig1_7_raytrace.png", "图1-7 光线跟踪页")
body(
    "本机实测该页在 1005×717 分辨率、2×2 超采样、阴影与三次反射全部开启时约发射 "
    "937 万条光线，耗时约 397 ms。渲染结果按帧缓存，只有首次进入页面或按 R 重渲染时才"
    "重新计算，因此窗口交互仍然流畅。"
)

# =========================== 2 程序设计介绍 ===============================

heading("2 程序设计介绍", 1)
heading("2.1 总体架构", 2)
body(
    "程序按“状态—页面—绘制能力”分层。main 负责窗口事件循环与 --shot 批量出图；"
    "app 保存七个页面的状态、键位映射、二维矩阵组合和光线跟踪缓存；pages 只负责把每一页"
    "画到画布上；canvas 提供逻辑坐标缩放、帧缓冲、直线、圆、三角形、矩形、alpha 混合与 "
    "PPM 输出。三维页面再经过 pipeline 与 shade，光线跟踪页经过 raytrace。总体数据流"
    "如图 2-1 所示。"
)
figure("fig2_1_architecture.png", "图2-1 程序总体流程图", 14.5)
body(
    "三维光栅化管线如图 2-2 所示。顶点属性随齐次裁剪插值，透视除法后进入屏幕空间，"
    "再依次做背面剔除、重心坐标与 Z 缓冲测试、光照/纹理求值并写入帧缓冲。"
)
figure("fig2_2_pipeline.png", "图2-2 三维光栅化管线流程图", 14.0)
table_intro = body(
    "页面与任务书要求的对应关系见表 2-1。表中的“对应项”按任务书自编代码一列编号，"
    "1–6 为基本图元与二维/三维变换，7–10 为模型、观察、投影与消隐，11–12 为光照与纹理，"
    "13–14 为选做的光线跟踪与阴影。"
)
table_intro.paragraph_format.page_break_before = True
table(
    "表2-1 页面与课程要求对应",
    ["页面", "主要演示内容", "对应项"],
    [
        ["F1", "Bresenham 直线、中点圆、边函数三角形", "1"],
        ["F2", "二维基本变换与绕任意中心的复合变换", "2、3"],
        ["F3", "Cohen–Sutherland 与 Liang–Barsky 裁剪", "6"],
        ["F4", "OBJ 模型、观察、四种投影、背面剔除与 Z 缓冲", "4、5、7、8、9、10"],
        ["F5", "均匀、平滑与 Phong 三种着色", "11"],
        ["F6", "颜色、几何与环境三种纹理", "12"],
        ["F7", "光线跟踪、硬阴影与递归反射", "13、14"],
    ],
    [1.8, 9.2, 3.6],
)
body(
    "源码按职责分为 ui、render、geometry、model 四组；main.rs 只做入口，font_data 由脚本生成。"
    "各核心模块的职责见表 2-2。模块之间只通过明确的数据结构连接：canvas 不知道三维管线，"
    "pipeline 不知道具体页面，raytrace 只返回像素数组，便于分别测试。"
)
module_table = table(
    "表2-2 模块划分",
    ["模块", "职责", "关键内容"],
    [
        ["ui::app", "应用状态与交互", "七页分派、键位映射、二维矩阵组合、光追缓存"],
        ["ui::pages", "七个页面", "布局、面板、图例与交互提示"],
        ["ui::font", "中文文字", "16/24px 字形图集、alpha 混合"],
        ["render::canvas", "画布与基本图元", "逻辑坐标缩放、Bresenham、中点圆、边函数、PPM"],
        ["render::pipeline", "光栅化", "六平面裁剪、透视校正、背面剔除、Z 缓冲"],
        ["render::shade", "光照与纹理", "Blinn–Phong、三种着色、三种纹理"],
        ["render::raytrace", "光线跟踪", "球/平面求交、阴影射线、递归反射、超采样"],
        ["geometry::geom2d", "二维数学", "矩形、两种裁剪、3×3 仿射矩阵"],
        ["geometry::geom3d", "三维数学", "4×4 矩阵、法线逆转置、LookAt、投影"],
        ["model::mesh", "模型与属性", "OBJ v/vt/vn、负索引、法线/UV 补全、球体"],
    ],
    [3.2, 3.4, 8.0],
)
for row in module_table.rows[1:]:
    for cell in row.cells[1:]:
        for paragraph in cell.paragraphs:
            paragraph.alignment = WD_ALIGN_PARAGRAPH.LEFT

heading("2.2 基本图元与二维变换", 2)
body(
    "直线采用整数 Bresenham 算法：每步只在主轴前进一格，误差项决定副轴是否前进，"
    "因此不需要浮点除法，也不会出现断点。中点圆利用八向对称，只枚举 45° 圆弧，"
    "再镜像到八个卦限；半径过大时改用逐像素距离判定，避免中点循环空转[2]。"
)
body(
    "三角形填充使用边函数[8]。对屏幕点 P，三个有符号面积同时非负（或同时非正）时点在三角形内；"
    "有符号面积同时给出重心坐标，用于插值深度与属性。边界像素按 top-left 规则归属，"
    "相邻三角形共享边时不会重复写像素，也不会留缝。"
)
body(
    "二维变换统一为 3×3 齐次矩阵，按列向量约定从右向左复合。绕任意点 p 的旋转/缩放通过"
    "共轭变换实现，如式(2-1)所示，其中 T 为平移、R 为旋转、S 为缩放。程序先对图形应用"
    "缩放、镜像、错切与旋转，再绕中心共轭，最后叠加平移；页面上的金色十字用于验证中心"
    "在变换前后保持不动。"
)
formula(
    mr("M = T(") + mr("p") + mr(")·R(") + mr("θ") + mr(")·S(")
    + msub(mr("s"), mr("x")) + mr(", ") + msub(mr("s"), mr("y"))
    + mr(")·T(−") + mr("p") + mr(")"),
    "2-1",
)
body(
    "二维页面还提供镜像与错切。镜像使用 reflect_x 矩阵，错切使用上三角非对角项；"
    "两者与旋转、缩放共用同一套组合顺序，因此任意中心、任意组合下的结果都可以由"
    "矩阵乘法解释。"
)

heading("2.3 直线裁剪", 2)
body(
    "Cohen–Sutherland 为窗口的四条边各分配一位区域码，线段两端码按位与为非零时直接拒绝，"
    "按位或为零时直接接受；否则从窗口外的一端求出与一条边的交点，用交点替换该端点后"
    "重复判断。实现顺序固定为左、右、下、上，避免浮点误差导致循环不收敛[3]。"
)
body(
    "Liang–Barsky 把线段写成参数形式 P(t)=P_{0}+t(P_{1}−P_{0})，把四个不等式整理为 p_{k} t ≤ q_{k}，"
    "用分母的符号更新参数区间 [t_{0},t_{1}]；当 p_{k}=0 且 q_{k}<0 时整段在窗口外。两种算法都"
    "处理退化线段、反向矩形、边界重合与非有限输入，并在测试中对同一组线段比较结果[4]。"
)

heading("2.4 三维观察、投影与消隐", 2)
body(
    "观察变换由 look_at 构造：用 eye−target 得到相机后方轴，用世界 up 与后方轴叉乘得到"
    "右轴，再叉乘得到相机上轴，最后把相机位置平移到原点。透视投影把视锥映射到齐次裁剪"
    "空间，正交投影把轴对齐盒映射到同一空间；两者共用后续的裁剪与光栅化代码。"
)
body(
    "三角形在除以 w 之前，用 x±w、y±w、z±w 六个平面做 Sutherland–Hodgman 裁剪。"
    "裁剪不只插值裁剪坐标，还同时插值世界坐标、法线与 UV；否则被近平面切开的三角形会"
    "丢失着色信息。裁剪后的凸多边形按扇形拆成三角形，再进入屏幕空间。"
)
body(
    "透视投影下，屏幕空间线性插值属性会产生畸变。程序先插值 1/w 与 attribute/w，再除以"
    "插值后的 1/w，如式(2-2)所示，其中 λ_{i} 是重心坐标，w_{i} 是顶点裁剪坐标。这样法线、"
    "UV 与世界坐标在透视下仍然正确，Phong 高光不会随距离漂移。"
)
formula(
    mr("a = ") + mfrac(
        msum(
            mfrac(msub(mr("λ"), mr("i")) + msub(mr("a"), mr("i")), msub(mr("w"), mr("i"))),
            mr("i"),
        ),
        msum(mfrac(msub(mr("λ"), mr("i")), msub(mr("w"), mr("i"))), mr("i")),
    ),
    "2-2",
)
body(
    "投影后进入 NDC，再映射到屏幕。背面剔除用屏幕多边形的有符号面积判断绕序，"
    "奇数个镜像变换会翻转绕序，因此 DrawOptions 提供 flip_winding 开关；Z 缓冲以 NDC 深度为键，"
    "关闭深度测试时按绘制顺序覆盖，用于演示画家算法的遮挡错误。"
)

heading("2.5 光照与纹理", 2)
body(
    "光照采用单方向光加环境项的 Blinn–Phong 模型，如式(2-3)所示。k_{a}、k_{d}、k_{s} 分别为"
    "环境、漫反射与镜面系数，C_{a}、C_{d}、C_{s} 为对应颜色，N 为法线，L 为指向光源的单位向量，"
    "H 为半程向量，n 为光泽度。半程向量比反射向量少一次求交，适合逐像素计算[5,6]。"
)
formula(
    mr("C = ") + msub(mr("k"), mr("a")) + msub(mr("C"), mr("a"))
    + mr(" + ") + msub(mr("k"), mr("d")) + mr("(N·L)") + msub(mr("C"), mr("d"))
    + mr(" + ") + msub(mr("k"), mr("s")) + msup(mr("(N·H)"), mr("n"))
    + msub(mr("C"), mr("s")),
    "2-3",
)
body(
    "程序实现三种着色频率：Flat 对每个三角形使用面法线计算一次颜色；Gouraud 在三个顶点"
    "分别着色后插值颜色；Phong 逐像素插值法线并重新归一化，再计算光照。法线用模型矩阵"
    "左上 3×3 的逆转置变换，否则非均匀缩放会使法线不再垂直于表面。"
)
body(
    "颜色纹理按 UV 采样棋盘格；几何纹理用正弦高度场对 u、v 求偏导，在切线空间扰动法线；"
    "环境纹理按反射方向采样程序化天空，并叠加太阳亮斑。OBJ 文件提供 vt/vn 时按文件值"
    "拆分顶点，缺少属性时用法线平均与包围盒投影补全。"
)

heading("2.6 光线跟踪与阴影", 2)
body(
    "光线跟踪页使用 Whitted 风格：从相机向每个像素发射主光线，求最近交点，再向光源发射"
    "阴影射线；若阴影射线在到达光源前与场景相交，则该点只保留环境光。球体交点的参数由"
    "式(2-4)给出，其中 b=O·D，c=O·O−r²，O 为光线起点相对球心的向量，D 为单位方向，r 为半径；"
    "取较小且大于 epsilon 的根作为可见交点[7]。"
)
formula(
    mr("t = −b ± ") + msqrt(msup(mr("b"), mr("2")) + mr(" − c")),
    "2-4",
)
body(
    "反射方向按式(2-5)计算，其中 I 为入射方向、N 为归一化法线。镜面球体的反射率设为 0.9，"
    "递归深度最多三次；每次反射都从交点沿法线偏移 epsilon 再发射，避免自相交。"
    "阴影射线同样做偏移，否则球面会出现条纹状阴影痤疮。"
)
formula(
    mr("R = I − 2(I·N)N"),
    "2-5",
)
body(
    "主光线按 2×2 子像素采样，最后做 gamma 编码，因此球体边缘与阴影边界没有明显锯齿。"
    "棋盘地面的颜色由 floor(x) 与 floor(z) 的奇偶决定，同时作为颜色纹理与反射对象；"
    "整页渲染结果缓存在 App 中，按 R 键才重新计算。"
)

heading("2.7 中文界面与高清渲染", 2)
body(
    "界面全部使用中文。Rust 标准库没有字体渲染，为避免引入大型字体引擎，程序把 Noto Sans "
    "SC 的正文 16px、标题 24px 字形离屏栅格化为 alpha 图集，随二进制嵌入；运行时按 UTF-8 "
    "字符串查表并用 canvas.blend 混合[10]。assets/make_font.py 扫描页面字符串，生成 "
    "font_data.rs 与两个 .bin 文件，界面改动后重新运行即可补齐字形。"
)
body(
    "高清渲染采用“逻辑坐标 + 统一倍率”的方案：页面仍按 960×640 布局，canvas 在 line、circle、"
    "triangle、fill_rect 与 blit 入口处把坐标乘 1.5，输出 1440×960 物理像素。三维光栅化器"
    "直接工作在 1005×726 物理视口，光线跟踪图同样按物理分辨率渲染，因此不是把 960×640 的"
    "结果简单放大。"
)

# =========================== 3 问题及解决 =================================

heading("3 程序设计所遇问题及解决", 1)
heading("3.1 镜像后背面剔除把正面全部剔除", 2)
body(
    "问题：三维页加入镜像变换后，开启背面剔除时立方体整个消失。原因是镜像矩阵行列式为负，"
    "顶点绕序被翻转，按 NDC 逆时针判定的“正面”变成了实际背面。"
)
body(
    "解决：在 DrawOptions 中增加 flip_winding，镜像个数为奇数时把有符号面积取反再判断；"
    "同时保留原始法线方向，光照仍按模型表面定义计算。新增 mirrored_front_face_remains_"
    "visible_when_culling_is_enabled 单元测试，覆盖镜像与剔除同时开启的情况。"
)
heading("3.2 切换投影后画面不变化", 2)
body(
    "问题：一点、两点、三点透视最初共用同一个默认旋转姿态，切换投影只改变相机位置，"
    "画面几乎一样，无法说明投影差异。"
)
body(
    "解决：新增 reset_model_pose，在切换投影时清零三维旋转、平移、中心、缩放、镜像与"
    "错切，再按投影设置相机。测试 four_projections_produce_distinct_images 逐像素比较"
    "四种投影，确保结果互不相同。"
)
heading("3.3 OBJ 每帧重复读取", 2)
body(
    "问题：早期实现每帧调用 Mesh::from_obj 读取立方体，窗口帧率被文件解析拖慢，且与"
    "“离线单文件程序”的目标不符。"
)
body(
    "解决：用 include_str! 在编译期嵌入 assets/cube.obj，启动时只解析一次并 normalized；"
    "运行时不再访问文件系统。模型改为按顶点索引绘制，三角形顺序保持不变。"
)
heading("3.4 相邻三角形的共享边重复或漏像素", 2)
body(
    "问题：两个三角形共享一条边时，边界像素可能被写两次，也可能两个都不写，关闭深度"
    "测试后会出现闪烁或缝隙。"
)
body(
    "解决：在边函数填充中实现 top-left 规则：上边与左边归当前三角形，下边与右边不归。"
    "对同一网格的正向与反向绘制顺序做逐像素比较，两条路径结果一致；该规则也用于 Z 缓冲"
    "打开时的稳定遮挡。"
)
heading("3.5 中文界面缺字与系统缩放发虚", 2)
body(
    "问题一：原界面使用 5×7 点阵字体，只有 ASCII，无法显示中文。问题二：窗口缓冲为 "
    "960×640，在 125% 缩放的 Windows 上被系统整体放大，文字边缘发虚。"
)
body(
    "解决：用 Noto Sans SC 生成中文 alpha 图集，正文 16px、标题 24px，按字符串查表绘制；"
    "生成脚本扫描页面源文件，避免漏字。画布改为 960×640 逻辑坐标 ×1.5 输出 1440×960，"
    "并在创建窗口前调用 SetProcessDPIAware；窗口贴左上角，避免 1440×960 居中时被任务栏"
    "遮住底部提示。"
)
heading("3.6 光线跟踪的阴影痤疮与性能", 2)
body(
    "问题：阴影射线从交点直接出发时会立即与自身相交，球面出现细密条纹；把分辨率提高"
    "到 1005×717 并做 2×2 超采样后，单帧计算量又明显增加。"
)
body(
    "解决：阴影与反射射线的起点都沿法线偏移 1e-4，求交时忽略小于 epsilon 的根；"
    "渲染结果按页面缓存，只在首次进入或按 R 时重算。最终 937 万条光线约 397 ms，"
    "窗口其余页面仍保持交互。"
)

# =========================== 4 组队信息 ===================================

heading("4 组队信息与分工情况", 1)
body(
    "本次课程考查为个人独立完成，无组队。程序、测试、截图与报告均由本人完成。"
)

# =========================== 5 课程学习总结 ===============================

heading("5 课程学习总结", 1)
body(
    "这次作业把课堂上的零散知识点串成了一条完整管线。以前理解投影只是“乘一个矩阵”，"
    "实际实现后才意识到齐次裁剪、透视除法、背面剔除、深度测试与属性插值必须严格按顺序"
    "配合；任何一个环节的坐标系或绕序理解错误，都会在最终画面上表现为消失、翻转或闪烁。"
)
body(
    "印象最深的是透视校正插值。最初直接对 UV 和法线做屏幕空间线性插值，近处三角形"
    "纹理明显拉伸；改为插值 attribute/w 与 1/w 后，问题立刻消失。这个过程让我真正理解了"
    "齐次坐标中 w 的含义，而不只是记住公式。"
)
body(
    "工程方面，我学会了用单元测试保护几何算法：两种裁剪器对同一组线段必须一致、相邻"
    "三角形共享边必须无缝、镜像后的背面剔除必须保留正面、四种投影必须产生不同图像。"
    "这些测试比逐张看图更容易定位回归。为了保持零依赖，我也没有引入数学库，而是自己"
    "实现矩阵、法线与求交，虽然多写了代码，但对每一步的数值行为更清楚。"
)
body(
    "对课程的建议是：可以在课堂上增加一次“从顶点到像素”的管线调试演示，展示一个三角形"
    "在裁剪、透视除法与深度测试中的中间结果；这样能更直观地解释为什么属性要在齐次空间"
    "插值、为什么深度要按屏幕空间重心坐标计算。后续如果继续完善，我计划加入软阴影、"
    "折射和纹理图片读取，并补充更严格的性能基准。"
)

# =========================== 参考文献 =====================================

references_heading = heading("参考文献", 1)
references_heading.paragraph_format.page_break_before = True
references = [
    "《计算机图形学》课程考查任务书. 河南理工大学计算机学院, 2026—2027 学年第一学期.",
    "Bresenham J E. Algorithm for computer control of a digital plotter[J]. IBM Systems Journal, 1965, 4(1): 25-30.",
    "Newman W M, Sproull R F. Principles of Interactive Computer Graphics[M]. McGraw-Hill, 1973: 124, 252.",
    "Liang Y D, Barsky B A. A new concept and method for line clipping[J]. ACM Transactions on Graphics, 1984, 3(1): 1-22.",
    "Phong B T. Illumination for computer generated pictures[J]. Communications of the ACM, 1975, 18(6): 311-317.",
    "Blinn J F. Models of light reflection for computer synthesized pictures[J]. ACM SIGGRAPH Computer Graphics, 1977, 11(2): 192-198.",
    "Whitted T. An improved illumination model for shaded display[J]. Communications of the ACM, 1980, 23(6): 343-349.",
    "Foley J D, van Dam A, Feiner S K, Hughes J F. Computer Graphics: Principles and Practice[M]. 3rd ed. Addison-Wesley, 2013.",
    "Rust Project. The Rust Programming Language[EB/OL]. https://www.rust-lang.org/.",
    "Google. Noto Sans SC, SIL Open Font License 1.1[EB/OL]. https://fonts.google.com/noto.",
]
for index, ref in enumerate(references, start=1):
    p = doc.add_paragraph()
    no_auto_space(p)
    fmt = p.paragraph_format
    fmt.line_spacing = 1.0
    fmt.space_before = Pt(0)
    fmt.space_after = Pt(0)
    fmt.left_indent = Cm(0.74)
    fmt.first_line_indent = Cm(-0.74)
    add_text(p, f"[{index}] {ref}", size=10.5)

# =========================== 附录 A =======================================

appendix_heading = heading("附录 A 关键代码", 1)
appendix_heading.paragraph_format.page_break_before = True
heading("A.1 透视校正属性插值", 2)
body(
    "以下代码位于 src/render/pipeline.rs，负责在屏幕空间用 1/w 加权插值法线、世界坐标与 UV；"
    "Gouraud 颜色也走同一套权重。"
)
code_block(
    [
        "let weight_a = edge_bc / area;",
        "let weight_b = edge_ca / area;",
        "let weight_c = edge_ab / area;",
        "let inverse_w = weight_a * inverse_ws[0]",
        "    + weight_b * inverse_ws[1]",
        "    + weight_c * inverse_ws[2];",
        "let inverse = 1.0 / inverse_w;",
        "let normal = attribute([",
        "    attributes[0].normal,",
        "    attributes[1].normal,",
        "    attributes[2].normal,",
        "]);",
        "let world = attribute([",
        "    attributes[0].world,",
        "    attributes[1].world,",
        "    attributes[2].world,",
        "]);",
    ]
)
heading("A.2 光线求交与递归反射", 2)
body(
    "球体求交取判别式的较小正根；反射光线沿法线偏移 epsilon，递归深度由 MAX_DEPTH 控制。"
)
code_block(
    [
        "fn intersect_sphere(",
        "    ray: Ray,",
        "    sphere: &Sphere,",
        ") -> Option<f64> {",
        "    let offset = sub(ray.origin, sphere.center);",
        "    let b = dot(offset, ray.direction);",
        "    let c = dot(offset, offset)",
        "        - sphere.radius * sphere.radius;",
        "    let discriminant = b * b - c;",
        "    if discriminant < 0.0 {",
        "        return None;",
        "    }",
        "    let root = discriminant.sqrt();",
        "    let near = -b - root;",
        "    if near > EPSILON {",
        "        Some(near)",
        "    } else {",
        "        let far = -b + root;",
        "        if far > EPSILON {",
        "            Some(far)",
        "        } else {",
        "            None",
        "        }",
        "    }",
        "}",
        "if reflections && depth < MAX_DEPTH",
        "    && hit.reflectivity > 0.0",
        "{",
        "    let reflected = Ray {",
        "        origin: add(",
        "            hit.point,",
        "            hit.normal.map(|v| v * EPSILON),",
        "        ),",
        "        direction: reflect(",
        "            ray.direction,",
        "            hit.normal,",
        "        ),",
        "    };",
        "    let bounce = trace(",
        "        scene, reflected, depth + 1,",
        "        shadows, reflections, rays,",
        "    );",
        "    color = std::array::from_fn(|i| {",
        "        color[i] * (1.0 - hit.reflectivity)",
        "            + bounce[i] * hit.reflectivity",
        "    });",
        "}",
    ]
)
heading("A.3 齐次裁剪的属性插值", 2)
body(
    "裁剪平面求交时，裁剪坐标与顶点属性使用同一个参数 t 插值，保证新的裁剪顶点携带正确的"
    "世界坐标、法线与 UV。"
)
code_block(
    [
        "fn lerp_vertex(",
        "    a: PolyVertex,",
        "    b: PolyVertex,",
        "    t: f64,",
        ") -> PolyVertex {",
        "    let lerp = |x: f64, y: f64| x + (y - x) * t;",
        "    PolyVertex {",
        "        clip: std::array::from_fn(|i| {",
        "            lerp(a.clip[i], b.clip[i])",
        "        }),",
        "        world: std::array::from_fn(|i| {",
        "            lerp(a.world[i], b.world[i])",
        "        }),",
        "        normal: std::array::from_fn(|i| {",
        "            lerp(a.normal[i], b.normal[i])",
        "        }),",
        "        uv: std::array::from_fn(|i| {",
        "            lerp(a.uv[i], b.uv[i])",
        "        }),",
        "    }",
        "}",
    ]
)

# ---------------------------------------------------------------------------
# 保存并用 Word 更新目录、页码，导出 PDF
# ---------------------------------------------------------------------------

doc.core_properties.title = "小型图形绘制程序——自编 CPU 光栅化与光线跟踪"
doc.core_properties.author = "刘航宇"
doc.core_properties.subject = "《计算机图形学》课程考查报告"
doc.save(str(OUT_DOCX))
print("DOCX:", OUT_DOCX)

# Word COM 更新域（目录页码在保存前不存在，必须由 Word 排版）
import win32com.client  # noqa: E402

word = win32com.client.DispatchEx("Word.Application")
word.Visible = False
word.DisplayAlerts = 0
try:
    document = word.Documents.Open(str(OUT_DOCX))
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

print("PDF :", OUT_PDF)
print("PAGES:", pages)
