"""附录代码读取、校验与 Rust 语法配色。"""

from __future__ import annotations

import re
from pathlib import Path

from docx import Document
from docx.enum.text import WD_LINE_SPACING
from docx.oxml import OxmlElement
from docx.oxml.ns import qn
from docx.shared import Pt

from .builder import no_auto_space, set_run_font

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


def _is_code_paragraph(paragraph) -> bool:
    return any(
        (run.font.name or "").replace(" ", "").lower().startswith("consolas")
        for run in paragraph.runs
    )


def _normalized_code(text: str) -> str:
    return text.replace("\xa0", " ").rstrip()


def _syntax_tokens(line: str) -> list[tuple[str, str]]:
    """粗粒度 Rust 词法切分；附录只含表达式和函数体，不解析宏与生命周期。"""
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

    # 标识符分类：关键字、类型、常量、函数、普通变量。
    for position, (kind, text) in enumerate(tokens):
        if kind != "ident":
            continue
        if text in CODE_KEYWORDS:
            tokens[position] = ("keyword", text)
            continue
        if text in PRIMITIVE_TYPES or text in {"Option", "Some", "None"}:
            tokens[position] = ("type", text)
            continue
        if re.fullmatch(r"[A-Z][A-Z0-9_]+", text):
            tokens[position] = ("constant", text)
            continue
        if text[0].isupper():
            tokens[position] = ("type", text)
            continue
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


def _add_syntax_runs(paragraph, line: str) -> None:
    for kind, text in _syntax_tokens(line):
        run = paragraph.add_run(text)
        set_run_font(
            run,
            east="宋体",
            west="Consolas",
            size=10.5,
            bold=True if kind == "keyword" else None,
            color=SYNTAX_COLORS[kind],
        )
        for node in run._element.findall(qn("w:t")):
            node.set(qn("xml:space"), "preserve")


class CodeBlocks:
    """按顺序消费代码插入文档，每次构建只允许使用一遍。"""

    def __init__(self, source: Path):
        self.source = source
        self.groups: list[list] | None = None
        self.index = 0

    def _load(self) -> list[list]:
        if not self.source.exists() or self.source.stat().st_size == 0:
            raise RuntimeError(f"缺少可用的代码插入文档：{self.source}")
        source = Document(str(self.source))
        groups: list[list] = []
        current: list = []
        for paragraph in source.paragraphs:
            if paragraph.text.strip() == "":
                if current:
                    groups.append(current)
                    current = []
                continue
            if not _is_code_paragraph(paragraph):
                raise RuntimeError(
                    f"代码插入文档第 {len(groups) + 1} 组包含非代码段落："
                    f"{paragraph.text[:40]!r}"
                )
            current.append(paragraph)
        if current:
            groups.append(current)
        if not groups:
            raise RuntimeError(f"代码插入文档没有代码：{self.source}")
        return groups

    def _next(self, lines: list[str]) -> list:
        if self.groups is None:
            self.groups = self._load()
        if self.index >= len(self.groups):
            raise RuntimeError(
                f"代码插入文档缺少第 {self.index + 1} 组代码；"
                f"第一行应为 {lines[0]!r}"
            )
        group = self.groups[self.index]
        expected = [_normalized_code(line) for line in lines]
        actual = [_normalized_code(paragraph.text) for paragraph in group]
        if len(actual) != len(expected):
            raise RuntimeError(
                f"代码插入文档第 {self.index + 1} 组行数不一致："
                f"{len(actual)} != {len(expected)}"
            )
        for line_number, (source, wanted) in enumerate(zip(actual, expected), 1):
            if source.lstrip() != wanted.lstrip():
                raise RuntimeError(
                    f"代码插入文档第 {self.index + 1} 组第 {line_number} 行"
                    f"与构建脚本不一致：\n  source={source!r}\n  wanted={wanted!r}"
                )
        self.index += 1
        return group

    def assert_consumed(self) -> None:
        if self.groups is None:
            self.groups = self._load()
        if self.index != len(self.groups):
            raise RuntimeError(
                f"代码插入文档还有 {len(self.groups) - self.index} 组"
                "代码未使用；检查 content.py 的 code_block 顺序"
            )

    def add(self, doc, lines: list[str]) -> None:
        source_group = self._next(lines)
        for line, source_paragraph in zip(lines, source_group):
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
            _add_syntax_runs(p, line)
