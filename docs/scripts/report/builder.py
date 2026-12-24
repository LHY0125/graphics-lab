"""基于新版最终模板的 Word 报告文档构建器。"""

from __future__ import annotations

import datetime as dt
import re
from pathlib import Path

from docx import Document
from docx.enum.table import WD_ALIGN_VERTICAL, WD_TABLE_ALIGNMENT
from docx.enum.text import WD_ALIGN_PARAGRAPH, WD_TAB_ALIGNMENT
from docx.oxml import OxmlElement, parse_xml
from docx.oxml.ns import qn
from docx.opc.constants import RELATIONSHIP_TYPE as RT
from docx.shared import Cm, Pt, RGBColor

from .code_blocks import add_code_block
from .facts import (
    AI_DECLARATION_READY,
    AUTHOR,
    CATEGORY,
    CLASS_NAME,
    PROJECT_TITLE,
    STUDENT_ID,
)
from .omml import M_NS, W_NS

ROOT = Path(__file__).resolve().parents[3]
DOCS = ROOT / "docs"
ASSETS = DOCS / "assets"
TEMPLATE = DOCS / "计算机图形学考查报告模板（最终）.docx"
OUT_DOCX = DOCS / "计算机图形学考核报告-刘航宇-小型图形绘制程序.docx"
OUT_PDF = OUT_DOCX.with_suffix(".pdf")


def _tight_cjk_spacing(text: str) -> str:
    """正文中中文与英文、数字之间不留空格。"""
    pattern = (
        r"(?<=[\u3400-\u4dbf\u4e00-\u9fff])[ \t\u3000]+(?=[A-Za-z0-9])"
        r"|(?<=[A-Za-z0-9])[ \t\u3000]+(?=[\u3400-\u4dbf\u4e00-\u9fff])"
    )
    return re.sub(pattern, "", text)


_SUBSCRIPT = re.compile(r"_\{([^{}]+)\}")


def _add_text_runs(paragraph, text: str, *, bold: bool | None = None):
    """写入正文文字，并把 _{...} 片段排成 Word 数学下标。"""
    text = _tight_cjk_spacing(text)
    position = 0
    for match in _SUBSCRIPT.finditer(text):
        if match.start() > position:
            run = paragraph.add_run(text[position:match.start()])
            if bold is not None:
                run.bold = bold
        subscript = paragraph.add_run(match.group(1))
        subscript.font.subscript = True
        if bold is not None:
            subscript.bold = bold
        position = match.end()
    if position < len(text):
        run = paragraph.add_run(text[position:])
        if bold is not None:
            run.bold = bold


def _no_auto_space(paragraph) -> None:
    ppr = paragraph._p.get_or_add_pPr()
    for tag in ("w:autoSpaceDE", "w:autoSpaceDN"):
        element = ppr.find(qn(tag))
        if element is None:
            element = OxmlElement(tag)
            ppr.append(element)
        element.set(qn("w:val"), "0")


def _set_cover_run_font(run, size: float = 11) -> None:
    run.font.name = "Times New Roman"
    run.font.size = Pt(size)
    rpr = run._element.get_or_add_rPr()
    fonts = rpr.get_or_add_rFonts()
    fonts.set(qn("w:ascii"), "Times New Roman")
    fonts.set(qn("w:hAnsi"), "Times New Roman")
    fonts.set(qn("w:eastAsia"), "宋体")
    fonts.set(qn("w:cs"), "Times New Roman")


def _set_text_font(run, name: str, size: float, bold: bool | None = None) -> None:
    """为文字显式指定中西文字体、字号和可选粗体。"""
    run.font.name = name
    run.font.size = Pt(size)
    rpr = run._element.get_or_add_rPr()
    fonts = rpr.get_or_add_rFonts()
    for attr in ("w:ascii", "w:hAnsi", "w:eastAsia", "w:cs"):
        fonts.set(qn(attr), name)
    if bold is not None:
        run.bold = bold


def _append_hyperlink(
    paragraph,
    url: str,
    link_text: str,
    *,
    latin_font: str,
    east_asia: str,
    size_pt: float,
) -> None:
    """向段落追加真正的 Word HYPERLINK 超链接。"""
    rel_id = paragraph.part.relate_to(url, RT.HYPERLINK, is_external=True)
    hyperlink = OxmlElement("w:hyperlink")
    hyperlink.set(qn("r:id"), rel_id)
    hyperlink.set(qn("w:history"), "1")
    run = OxmlElement("w:r")
    rpr = OxmlElement("w:rPr")
    fonts = OxmlElement("w:rFonts")
    fonts.set(qn("w:ascii"), latin_font)
    fonts.set(qn("w:hAnsi"), latin_font)
    fonts.set(qn("w:eastAsia"), east_asia)
    fonts.set(qn("w:cs"), latin_font)
    rpr.append(fonts)
    color = OxmlElement("w:color")
    color.set(qn("w:val"), "0563C1")
    rpr.append(color)
    size_value = str(int(round(size_pt * 2)))
    for tag in ("w:sz", "w:szCs"):
        size = OxmlElement(tag)
        size.set(qn("w:val"), size_value)
        rpr.append(size)
    underline = OxmlElement("w:u")
    underline.set(qn("w:val"), "single")
    rpr.append(underline)
    run.append(rpr)
    text = OxmlElement("w:t")
    text.set("{http://www.w3.org/XML/1998/namespace}space", "preserve")
    text.text = link_text
    run.append(text)
    hyperlink.append(run)
    paragraph._p.append(hyperlink)


def _replace_paragraph_text(paragraph, text: str) -> None:
    runs = list(paragraph.runs)
    if runs:
        runs[0].text = text
        for run in runs[1:]:
            run._r.getparent().remove(run._r)
    else:
        run = paragraph.add_run(text)
        _set_cover_run_font(run, 11)


def _clear_cover_cell_shading(cell) -> None:
    """清除模板中用于标记填写区域的浅黄色底纹，提交版使用白底。"""
    tc_pr = cell._tc.get_or_add_tcPr()
    for shading in tc_pr.findall(qn("w:shd")):
        tc_pr.remove(shading)


def _fill_cover_cell(cell, lines: list[str] | str) -> None:
    _clear_cover_cell_shading(cell)
    values = [lines] if isinstance(lines, str) else list(lines)
    paragraphs = list(cell.paragraphs)
    while len(paragraphs) < len(values):
        paragraphs.append(cell.add_paragraph())
    for paragraph, text in zip(paragraphs, values):
        _replace_paragraph_text(paragraph, text)
    for extra in paragraphs[len(values):]:
        extra._p.getparent().remove(extra._p)


def _apply_template_table_style(tbl) -> None:
    """与新版模板表格一致：灰色细网格边框、零单元格内边距。"""
    tbl_pr = tbl._tbl.tblPr
    borders = OxmlElement("w:tblBorders")
    for side in ("top", "left", "bottom", "right", "insideH", "insideV"):
        element = OxmlElement(f"w:{side}")
        element.set(qn("w:val"), "single")
        element.set(qn("w:sz"), "4")
        element.set(qn("w:space"), "0")
        element.set(qn("w:color"), "808080")
        borders.append(element)
    existing_borders = tbl_pr.find(qn("w:tblBorders"))
    if existing_borders is not None:
        tbl_pr.remove(existing_borders)
    tbl_pr.append(borders)
    margins = OxmlElement("w:tblCellMar")
    for side in ("top", "left", "bottom", "right"):
        element = OxmlElement(f"w:{side}")
        element.set(qn("w:w"), "0")
        element.set(qn("w:type"), "dxa")
        margins.append(element)
    existing_margins = tbl_pr.find(qn("w:tblCellMar"))
    if existing_margins is not None:
        tbl_pr.remove(existing_margins)
    tbl_pr.append(margins)


def _set_tbl_fixed(tbl, widths_cm: list[float]) -> None:
    tbl.autofit = False
    tbl.alignment = WD_TABLE_ALIGNMENT.CENTER
    tbl_pr = tbl._tbl.tblPr
    _apply_template_table_style(tbl)
    layout = tbl_pr.find(qn("w:tblLayout"))
    if layout is None:
        layout = OxmlElement("w:tblLayout")
        tbl_pr.append(layout)
    layout.set(qn("w:type"), "fixed")
    width_twips = int(round(sum(widths_cm) / 2.54 * 1440))
    tbl_w = tbl_pr.find(qn("w:tblW"))
    if tbl_w is None:
        tbl_w = OxmlElement("w:tblW")
        tbl_pr.append(tbl_w)
    tbl_w.set(qn("w:w"), str(width_twips))
    tbl_w.set(qn("w:type"), "dxa")
    for index, width_cm in enumerate(widths_cm):
        tbl.columns[index].width = Cm(width_cm)
        for cell in tbl.columns[index].cells:
            cell.width = Cm(width_cm)


class ReportBuilder:
    """封装新模板的封面填充、段落、表格、图、公式与代码块排版。"""

    def __init__(self, facts: dict):
        if not TEMPLATE.exists():
            raise FileNotFoundError(f"找不到新版报告模板：{TEMPLATE}")
        self.facts = facts
        self.doc = Document(str(TEMPLATE))
        self.svg_figures: list[tuple[str, Path, float]] = []
        self._set_body_fonts()
        self._fill_cover()
        self._strip_template_body()

    # ------------------------------------------------------------------
    # 模板初始化
    # ------------------------------------------------------------------

    def _set_body_fonts(self) -> None:
        """正文中文用宋体，英文和数字用 Times New Roman；行距保持模板 1.5 倍。"""
        style = self.doc.styles["Normal"]
        rpr = style.element.rPr
        if rpr is None:
            rpr = OxmlElement("w:rPr")
            style.element.append(rpr)
        fonts = rpr.find(qn("w:rFonts"))
        if fonts is None:
            fonts = OxmlElement("w:rFonts")
            rpr.insert(0, fonts)
        fonts.set(qn("w:ascii"), "Times New Roman")
        fonts.set(qn("w:hAnsi"), "Times New Roman")
        fonts.set(qn("w:eastAsia"), "宋体")
        fonts.set(qn("w:cs"), "Times New Roman")

    def _fill_cover(self) -> None:
        stats = self.facts["code_stats"]["groups"]["total"]
        total_lines = stats["effective_lines"]
        rows = self.doc.tables[0].rows
        _fill_cover_cell(rows[0].cells[1], PROJECT_TITLE)
        _fill_cover_cell(rows[1].cells[1], AUTHOR)
        _fill_cover_cell(rows[1].cells[3], CLASS_NAME)
        _fill_cover_cell(rows[2].cells[1], STUDENT_ID)
        # 教师姓名单元格保留模板原有文字与格式。
        _fill_cover_cell(rows[3].cells[1], CATEGORY)
        _fill_cover_cell(
            rows[4].cells[1],
            [f"总行数：{total_lines}行", f"自写核心代码：{total_lines}行"],
        )
        _fill_cover_cell(rows[4].cells[3], list(self.facts["development_period_lines"]))
        _fill_cover_cell(rows[5].cells[1], f"约{self.facts['total_hours_text']}小时")
        _fill_cover_cell(
            rows[5].cells[3],
            "□ 无    ☑ 有（见第七节）" if AI_DECLARATION_READY else "□ 无    □ 有（见第七节）",
        )

    def _strip_template_body(self) -> None:
        cover_table = self.doc.tables[0]._tbl
        body = self.doc.element.body
        seen_cover = False
        for child in list(body):
            if child is cover_table:
                seen_cover = True
                continue
            if not seen_cover:
                continue
            if child.tag == qn("w:sectPr"):
                continue
            body.remove(child)

    # ------------------------------------------------------------------
    # 正文元素
    # ------------------------------------------------------------------

    def heading(self, text: str, level: int = 1):
        style_name = {1: "标题 11", 2: "标题 21", 3: "标题 31"}[level]
        paragraph = self.doc.add_paragraph(style=style_name)
        _no_auto_space(paragraph)
        paragraph.add_run(text)
        paragraph.paragraph_format.keep_with_next = True
        if level == 1:
            paragraph.paragraph_format.page_break_before = True
        return paragraph

    def body(self, text: str, indent: bool = True):
        paragraph = self.doc.add_paragraph()
        _no_auto_space(paragraph)
        paragraph.alignment = WD_ALIGN_PARAGRAPH.LEFT
        paragraph.paragraph_format.widow_control = True
        if indent:
            paragraph.paragraph_format.first_line_indent = Cm(0.85)
        _add_text_runs(paragraph, text)
        return paragraph

    def body_with_link(
        self,
        before: str,
        url: str,
        link_text: str,
        after: str = "",
        indent: bool = True,
    ):
        """正文段落内嵌可点击的 Word 超链接。"""
        paragraph = self.doc.add_paragraph()
        _no_auto_space(paragraph)
        paragraph.alignment = WD_ALIGN_PARAGRAPH.LEFT
        paragraph.paragraph_format.widow_control = True
        if indent:
            paragraph.paragraph_format.first_line_indent = Cm(0.85)
        if before:
            paragraph.add_run(_tight_cjk_spacing(before))

        _append_hyperlink(
            paragraph,
            url,
            link_text,
            latin_font="Times New Roman",
            east_asia="宋体",
            size_pt=12.0,
        )

        if after:
            paragraph.add_run(_tight_cjk_spacing(after))
        return paragraph

    def right_body(self, text: str):
        paragraph = self.doc.add_paragraph()
        _no_auto_space(paragraph)
        paragraph.alignment = WD_ALIGN_PARAGRAPH.RIGHT
        paragraph.paragraph_format.first_line_indent = None
        paragraph.add_run(text)
        return paragraph

    def lead_body(self, lead: str, text: str, indent: bool = True):
        paragraph = self.doc.add_paragraph()
        _no_auto_space(paragraph)
        paragraph.alignment = WD_ALIGN_PARAGRAPH.LEFT
        paragraph.paragraph_format.widow_control = True
        if indent:
            paragraph.paragraph_format.first_line_indent = Cm(0.85)
        _add_text_runs(paragraph, lead, bold=True)
        _add_text_runs(paragraph, text)
        return paragraph

    def caption(self, text: str, keep_with_next: bool = False):
        paragraph = self.doc.add_paragraph()
        _no_auto_space(paragraph)
        paragraph.alignment = WD_ALIGN_PARAGRAPH.CENTER
        paragraph.paragraph_format.first_line_indent = None
        paragraph.paragraph_format.keep_with_next = keep_with_next
        paragraph.paragraph_format.keep_together = True
        paragraph.paragraph_format.space_before = Pt(3)
        paragraph.paragraph_format.space_after = Pt(2)
        paragraph.paragraph_format.line_spacing = 1.0
        run = paragraph.add_run(text)
        _set_text_font(run, "宋体", 10.5)
        return paragraph

    def figure_note(self, text: str):
        paragraph = self.doc.add_paragraph()
        _no_auto_space(paragraph)
        paragraph.alignment = WD_ALIGN_PARAGRAPH.CENTER
        paragraph.paragraph_format.first_line_indent = None
        paragraph.paragraph_format.space_before = Pt(0)
        paragraph.paragraph_format.space_after = Pt(4)
        paragraph.paragraph_format.line_spacing = 1.0
        run = paragraph.add_run(text)
        _set_text_font(run, "宋体", 10.5)
        return paragraph

    def label(self, text: str):
        paragraph = self.doc.add_paragraph()
        _no_auto_space(paragraph)
        paragraph.alignment = WD_ALIGN_PARAGRAPH.LEFT
        paragraph.paragraph_format.first_line_indent = None
        paragraph.paragraph_format.keep_with_next = True
        paragraph.paragraph_format.space_before = Pt(6)
        paragraph.paragraph_format.space_after = Pt(2)
        paragraph.paragraph_format.line_spacing = 1.0
        run = paragraph.add_run(text)
        _set_text_font(run, "宋体", 10.5, bold=True)
        return paragraph

    def figure(
        self,
        relative_path: str,
        caption_text: str,
        width_cm: float = 15.0,
        note: str | None = None,
    ):
        path = ASSETS / relative_path
        if not path.exists():
            raise FileNotFoundError(path)
        paragraph = self.doc.add_paragraph()
        _no_auto_space(paragraph)
        paragraph.alignment = WD_ALIGN_PARAGRAPH.CENTER
        paragraph.paragraph_format.first_line_indent = None
        paragraph.paragraph_format.keep_with_next = True
        paragraph.paragraph_format.space_before = Pt(6)
        paragraph.paragraph_format.space_after = Pt(0)
        if path.suffix.lower() == ".svg":
            marker = f"@@REPORT_SVG_{len(self.svg_figures)}@@"
            run = paragraph.add_run(marker)
            run.font.size = Pt(9)
            self.svg_figures.append((marker, path, width_cm))
        else:
            paragraph.add_run().add_picture(str(path), width=Cm(width_cm))
        self.caption(caption_text, keep_with_next=note is not None)
        if note:
            self.figure_note(note)
        return paragraph

    def _new_table(self, widths_cm: list[float]):
        tbl = self.doc.add_table(rows=0, cols=len(widths_cm))
        tbl.style = self.doc.styles["网格型1"]
        _set_tbl_fixed(tbl, widths_cm)
        return tbl

    @staticmethod
    def _set_cell_paragraph(paragraph, align=WD_ALIGN_PARAGRAPH.LEFT, bold: bool = False, size: float = 10.5):
        _no_auto_space(paragraph)
        paragraph.alignment = align
        paragraph.paragraph_format.first_line_indent = None
        paragraph.paragraph_format.line_spacing = 1.0
        paragraph.paragraph_format.space_before = Pt(0)
        paragraph.paragraph_format.space_after = Pt(0)
        for run in paragraph.runs:
            _set_text_font(run, "宋体", size, bold=True if bold else None)

    def set_cell_text(self, cell, text, *, align=WD_ALIGN_PARAGRAPH.LEFT, bold: bool = False, size: float = 10.5):
        values = str(text).split("\n")
        first = True
        for value in values:
            value = _tight_cjk_spacing(value)
            paragraph = cell.paragraphs[0] if first else cell.add_paragraph()
            first = False
            paragraph.add_run(value)
            self._set_cell_paragraph(paragraph, align=align, bold=bold, size=size)
        cell.vertical_alignment = WD_ALIGN_VERTICAL.CENTER

    def add_table(
        self,
        caption_text: str,
        headers: list[str],
        rows: list[list[str]],
        widths_cm: list[float],
        *,
        center_columns: set[int] | None = None,
    ):
        self.caption(caption_text, keep_with_next=True)
        tbl = self._new_table(widths_cm)
        center_columns = center_columns or set()
        header_row = tbl.add_row()
        tr_pr = header_row._tr.get_or_add_trPr()
        tr_pr.append(OxmlElement("w:tblHeader"))
        for index, header in enumerate(headers):
            cell = header_row.cells[index]
            self.set_cell_text(cell, header, align=WD_ALIGN_PARAGRAPH.CENTER, bold=True, size=10.5)
        for row_data in rows:
            row = tbl.add_row()
            row._tr.get_or_add_trPr().append(OxmlElement("w:cantSplit"))
            for index, value in enumerate(row_data):
                align = (
                    WD_ALIGN_PARAGRAPH.CENTER
                    if index in center_columns
                    else WD_ALIGN_PARAGRAPH.LEFT
                )
                self.set_cell_text(row.cells[index], value, align=align)
        return tbl

    @staticmethod
    def _result_figure_paragraph(paragraph, *, keep_with_next: bool = False) -> None:
        _no_auto_space(paragraph)
        paragraph.alignment = WD_ALIGN_PARAGRAPH.CENTER
        paragraph.paragraph_format.first_line_indent = None
        paragraph.paragraph_format.line_spacing = 1.0
        paragraph.paragraph_format.space_before = Pt(0)
        paragraph.paragraph_format.space_after = Pt(0)
        paragraph.paragraph_format.keep_together = True
        paragraph.paragraph_format.keep_with_next = keep_with_next

    def add_result_table(
        self,
        caption_text: str,
        headers: list[str],
        rows: list[dict],
        widths_cm: list[float],
        *,
        image_width_cm: float = 5.8,
    ):
        """生成模板第二章的三列结果表，截图与图题放在中间单元格内。"""
        self.caption(caption_text, keep_with_next=True)
        tbl = self._new_table(widths_cm)
        header_row = tbl.add_row()
        header_row._tr.get_or_add_trPr().append(OxmlElement("w:tblHeader"))
        for index, header in enumerate(headers):
            self.set_cell_text(
                header_row.cells[index],
                header,
                align=WD_ALIGN_PARAGRAPH.CENTER,
                bold=True,
                size=10.5,
            )
        for item in rows:
            row = tbl.add_row()
            row._tr.get_or_add_trPr().append(OxmlElement("w:cantSplit"))
            function_cell, figure_cell, explanation_cell = row.cells
            self.set_cell_text(function_cell, item["function"], align=WD_ALIGN_PARAGRAPH.LEFT)
            self.set_cell_text(
                explanation_cell,
                item["explanation"],
                align=WD_ALIGN_PARAGRAPH.LEFT,
            )
            for cell in (function_cell, explanation_cell):
                cell.vertical_alignment = WD_ALIGN_VERTICAL.TOP

            path = ASSETS / item["image"]
            if not path.exists():
                raise FileNotFoundError(path)
            figure_paragraph = figure_cell.paragraphs[0]
            self._result_figure_paragraph(figure_paragraph, keep_with_next=True)
            figure_paragraph.add_run().add_picture(str(path), width=Cm(image_width_cm))
            caption_paragraph = figure_cell.add_paragraph()
            self._result_figure_paragraph(caption_paragraph, keep_with_next=bool(item.get("note")))
            caption_paragraph.paragraph_format.space_before = Pt(1)
            caption_run = caption_paragraph.add_run(item["caption"])
            _set_text_font(caption_run, "宋体", 10.5)
            if item.get("note"):
                note_paragraph = figure_cell.add_paragraph()
                self._result_figure_paragraph(note_paragraph)
                note_run = note_paragraph.add_run(_tight_cjk_spacing(item["note"]))
                _set_text_font(note_run, "宋体", 10.5)
            figure_cell.vertical_alignment = WD_ALIGN_VERTICAL.TOP
        return tbl

    def code(self, caption_text: str, lines: list[str]):
        self.label(caption_text)
        add_code_block(self.doc, lines)
        return lines

    def formula(self, inner: str, number: str):
        paragraph = self.doc.add_paragraph()
        _no_auto_space(paragraph)
        paragraph.alignment = WD_ALIGN_PARAGRAPH.LEFT
        fmt = paragraph.paragraph_format
        fmt.first_line_indent = None
        fmt.keep_together = True
        fmt.line_spacing = 1.0
        fmt.space_before = Pt(6)
        fmt.space_after = Pt(6)
        fmt.tab_stops.add_tab_stop(Cm(8.0), WD_TAB_ALIGNMENT.CENTER)
        fmt.tab_stops.add_tab_stop(Cm(16.0), WD_TAB_ALIGNMENT.RIGHT)
        paragraph.add_run().add_tab()
        paragraph._p.append(parse_xml(f'<m:oMath xmlns:m="{M_NS}" xmlns:w="{W_NS}">{inner}</m:oMath>'))
        paragraph.add_run().add_tab()
        run = paragraph.add_run(f"({number})")
        run.font.size = Pt(12)
        return paragraph

    def reference(self, index: int, text: str) -> None:
        paragraph = self.doc.add_paragraph()
        _no_auto_space(paragraph)
        paragraph.paragraph_format.first_line_indent = None
        paragraph.alignment = WD_ALIGN_PARAGRAPH.LEFT
        paragraph.paragraph_format.left_indent = Cm(0.74)
        paragraph.paragraph_format.first_line_indent = Cm(-0.74)
        paragraph.paragraph_format.line_spacing = 1.0
        paragraph.paragraph_format.space_before = Pt(0)
        paragraph.paragraph_format.space_after = Pt(1)
        content = f"[{index}] {text}"
        urls = list(re.finditer(r"https?://[^\s，。；、）)\]]+", content))
        if not urls:
            run = paragraph.add_run(content)
            _set_text_font(run, "宋体", 10.5)
            return
        position = 0
        for match in urls:
            if match.start() > position:
                run = paragraph.add_run(content[position:match.start()])
                _set_text_font(run, "宋体", 10.5)
            _append_hyperlink(
                paragraph,
                match.group(),
                match.group(),
                latin_font="宋体",
                east_asia="宋体",
                size_pt=10.5,
            )
            position = match.end()
        if position < len(content):
            run = paragraph.add_run(content[position:])
            _set_text_font(run, "宋体", 10.5)

    def save_docx(self) -> Path:
        props = self.doc.core_properties
        props.title = "小型图形绘制程序——自编 CPU 光栅化与光线跟踪"
        props.author = AUTHOR
        props.subject = "《计算机图形学》课程考查报告"
        self.doc.save(str(OUT_DOCX))
        print("DOCX:", OUT_DOCX)
        return OUT_DOCX
