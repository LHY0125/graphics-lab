"""Rust 代码摘录的语法配色与段落排版。"""

from __future__ import annotations

import re

from docx.enum.text import WD_ALIGN_PARAGRAPH, WD_LINE_SPACING
from docx.oxml import OxmlElement
from docx.oxml.ns import qn
from docx.shared import Pt, RGBColor

CODE_KEYWORDS = {
    "as", "async", "await", "break", "const", "continue", "crate", "dyn",
    "else", "enum", "extern", "false", "fn", "for", "if", "impl", "in",
    "let", "loop", "match", "mod", "move", "mut", "pub", "ref", "return",
    "self", "Self", "static", "struct", "super", "trait", "true", "type",
    "union", "unsafe", "use", "where", "while",
}

SYNTAX_COLORS = {
    "keyword": (0x00, 0x66, 0x99),
    "type": (0x26, 0x7F, 0x99),
    "function": (0x79, 0x5E, 0x26),
    "number": (0x09, 0x86, 0x58),
    "constant": (0x00, 0x70, 0xC1),
    "comment": (0x00, 0x80, 0x00),
    "string": (0xA3, 0x15, 0x15),
    "variable": (0x00, 0x10, 0x80),
    "punctuation": (0x33, 0x33, 0x33),
    "default": (0x00, 0x00, 0x00),
}

PRIMITIVE_TYPES = {
    "bool", "char", "str", "i8", "i16", "i32", "i64", "i128", "isize",
    "u8", "u16", "u32", "u64", "u128", "usize", "f32", "f64",
}
_IDENTIFIER = re.compile(r"[A-Za-z_][A-Za-z0-9_]*")
_NUMBER = re.compile(
    r"(?:0x[0-9A-Fa-f_]+|0b[01_]+|[0-9][0-9_]*(?:\.[0-9_]+)?"
    r"(?:[eE][+-]?[0-9]+)?)"
)
CODE_FONT_SIZE = 9.0
CODE_LINE_HEIGHT = 13.0


def _syntax_tokens(line: str) -> list[tuple[str, str]]:
    """粗粒度 Rust 词法切分，用于报告中的关键代码摘录。"""
    tokens: list[tuple[str, str]] = []
    index = 0
    while index < len(line):
        char = line[index]
        if char in " \t":
            end = index + 1
            while end < len(line) and line[end] in " \t":
                end += 1
            tokens.append(("default", line[index:end]))
            index = end
        elif line.startswith("//", index):
            tokens.append(("comment", line[index:]))
            break
        elif char in "\"'":
            quote = char
            end = index + 1
            while end < len(line):
                if line[end] == "\\":
                    end += 2
                elif line[end] == quote:
                    end += 1
                    break
                else:
                    end += 1
            tokens.append(("string", line[index:end]))
            index = end
        elif char.isdigit():
            match = _NUMBER.match(line, index)
            if match is None:
                tokens.append(("default", char))
                index += 1
            else:
                tokens.append(("number", match.group()))
                index = match.end()
        elif char.isalpha() or char == "_":
            match = _IDENTIFIER.match(line, index)
            assert match is not None
            tokens.append(("ident", match.group()))
            index = match.end()
        else:
            end = index + 1
            while end < len(line) and line[end] in "(){}[],:;.+-*/%=<>!&|^~?":
                end += 1
            tokens.append(("punctuation", line[index:end]))
            index = end

    for position, (kind, text) in enumerate(tokens):
        if kind != "ident":
            continue
        if text in CODE_KEYWORDS:
            tokens[position] = ("keyword", text)
        elif text in PRIMITIVE_TYPES or text in {"Option", "Some", "None", "Result", "Ok", "Err"}:
            tokens[position] = ("type", text)
        elif re.fullmatch(r"[A-Z][A-Z0-9_]+", text):
            tokens[position] = ("constant", text)
        elif text[0].isupper():
            tokens[position] = ("type", text)
        else:
            previous = tokens[position - 1][1] if position else ""
            following = ""
            for next_kind, next_text in tokens[position + 1:]:
                if next_kind != "default" or next_text.strip():
                    following = next_text
                    break
            if previous == "fn" or following.startswith("("):
                tokens[position] = ("function", text)
            else:
                tokens[position] = ("variable", text)
    return tokens


def _set_code_run(run, text: str, kind: str) -> None:
    run.text = text
    run.font.name = "Consolas"
    rpr = run._element.get_or_add_rPr()
    fonts = rpr.get_or_add_rFonts()
    fonts.set(qn("w:ascii"), "Consolas")
    fonts.set(qn("w:hAnsi"), "Consolas")
    fonts.set(qn("w:eastAsia"), "宋体")
    fonts.set(qn("w:cs"), "宋体")
    run.font.size = Pt(CODE_FONT_SIZE)
    if kind == "keyword":
        run.bold = True
    run.font.color.rgb = RGBColor(*SYNTAX_COLORS[kind])


def add_code_block(doc, lines: list[str]) -> None:
    """把给定代码行按等宽字体与 Rust 语法配色追加到文档。"""
    for line in lines:
        paragraph = doc.add_paragraph()
        paragraph.alignment = WD_ALIGN_PARAGRAPH.LEFT
        fmt = paragraph.paragraph_format
        fmt.line_spacing_rule = WD_LINE_SPACING.AT_LEAST
        fmt.line_spacing = Pt(CODE_LINE_HEIGHT)
        fmt.space_before = Pt(0)
        fmt.space_after = Pt(0)
        fmt.first_line_indent = None
        ppr = paragraph._p.get_or_add_pPr()
        for tag in ("w:autoSpaceDE", "w:autoSpaceDN"):
            element = OxmlElement(tag)
            element.set(qn("w:val"), "0")
            ppr.append(element)
        shd = OxmlElement("w:shd")
        shd.set(qn("w:val"), "clear")
        shd.set(qn("w:color"), "auto")
        shd.set(qn("w:fill"), "FFFFFF")
        ppr.append(shd)
        rpr = ppr.find(qn("w:rPr"))
        if rpr is None:
            rpr = OxmlElement("w:rPr")
            ppr.append(rpr)
        fonts = rpr.find(qn("w:rFonts"))
        if fonts is None:
            fonts = OxmlElement("w:rFonts")
            rpr.append(fonts)
        fonts.set(qn("w:ascii"), "Consolas")
        fonts.set(qn("w:hAnsi"), "Consolas")
        fonts.set(qn("w:eastAsia"), "宋体")
        fonts.set(qn("w:cs"), "宋体")
        for tag, value in (("w:sz", str(int(CODE_FONT_SIZE * 2))), ("w:szCs", str(int(CODE_FONT_SIZE * 2)))):
            element = OxmlElement(tag)
            element.set(qn("w:val"), value)
            rpr.append(element)
        for kind, text in _syntax_tokens(line):
            run = paragraph.add_run()
            _set_code_run(run, text, kind)
        if not line:
            # 空行保留段落高度与等宽字体，避免代码块内空行被正文行距撑开。
            run = paragraph.add_run(" ")
            _set_code_run(run, " ", "default")
