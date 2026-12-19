"""OMML 公式片段构造器。"""

from xml.sax.saxutils import escape

M_NS = "http://schemas.openxmlformats.org/officeDocument/2006/math"
W_NS = "http://schemas.openxmlformats.org/wordprocessingml/2006/main"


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
        "<m:rad><m:radPr><m:degHide m:val=\"1\"/></m:radPr><m:deg>"
        f"</m:deg><m:e>{expr}</m:e></m:rad>"
    )


def msum(expr: str, subscript: str, superscript: str = "") -> str:
    sup_xml = f"<m:sup>{superscript}</m:sup>" if superscript else "<m:sup/>"
    return (
        '<m:nary><m:naryPr><m:chr m:val="∑"/>'
        '<m:limLoc m:val="undOvr"/></m:naryPr>'
        f"<m:sub>{subscript}</m:sub>{sup_xml}<m:e>{expr}</m:e></m:nary>"
    )


def mmatrix(rows: list[list[str]]) -> str:
    if not rows or not rows[0] or any(len(row) != len(rows[0]) for row in rows):
        raise ValueError("矩阵行数或列数不一致")
    col_count = len(rows[0])
    body = "".join(
        "<m:mr>" + "".join(f"<m:e>{cell}</m:e>" for cell in row) + "</m:mr>"
        for row in rows
    )
    matrix = (
        "<m:m><m:mPr><m:mcs><m:mc><m:mcPr>"
        f'<m:count m:val="{col_count}"/><m:mcJc m:val="center"/>'
        "</m:mcPr></m:mc></m:mcs></m:mPr>"
        f"{body}</m:m>"
    )
    return (
        '<m:d><m:dPr><m:begChr m:val="("/><m:endChr m:val=")"/></m:dPr>'
        f"<m:e>{matrix}</m:e></m:d>"
    )
