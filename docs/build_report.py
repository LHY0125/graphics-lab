"""按课程模板生成《计算机图形学》考查报告，并套用版式规范。

    python docs/build_report.py            # 生成 docx（首次会做两遍分页）
    python docs/build_report.py --pdf      # 另外导出 PDF

版式规范（课程要求）：
  正文        小四宋体，1.3 倍行距，数字与英文 Times New Roman
  一级标题    小三黑体，2 倍行距，居中，编号从 1 开始
  二级标题    四号宋体加粗，1.5 倍行距
  三级标题    小四宋体，1.3 倍行距
  图/表/注    五号宋体，单倍行距；图表按章编序，序号不加标点、名称末尾不加标点
  公式        居中单行，按章编序，编号右端对齐
  页眉页脚    宋体小五居中；目录页页眉「目录」、页脚罗马数字；正文页脚阿拉伯数字从 1 起
  目录、参考文献  不编章节号

分页：目录里的页码由 Word 实测得到（先出一版占位，量完再生成第二版），
目录行数不变，重新生成不会改变分页。
"""

import copy
import json
import os
import re
import sys

from docx import Document
from docx.enum.table import WD_TABLE_ALIGNMENT
from docx.enum.text import WD_ALIGN_PARAGRAPH, WD_TAB_ALIGNMENT, WD_TAB_LEADER
from docx.oxml import OxmlElement, parse_xml
from docx.oxml.ns import qn
from docx.shared import Cm, Pt

TEMPLATE = "docs/计算机图形学考查报告模板.docx"
OUT = "docs/计算机图形学考核报告-刘航宇-引力透镜黑洞动画.docx"
PDF = "docs/计算机图形学考核报告-刘航宇-引力透镜黑洞动画.pdf"
ASSETS = "docs/assets/report"
PAGE_CACHE = "docs/_toc_pages.json"

SONG, HEI, TNR = "宋体", "黑体", "Times New Roman"
XIAOSAN, SIHAO, XIAOSI, WUHAO, XIAOWU = 15.0, 14.0, 12.0, 10.5, 9.0
TEXT_W = 14.66  # 正文宽度（cm）：A4 21cm − 左右各 3.17cm
M_NS = "http://schemas.openxmlformats.org/officeDocument/2006/math"
W_NS = "http://schemas.openxmlformats.org/wordprocessingml/2006/main"
HEADER_TEXT = "《计算机图形学》课程考查报告"

# pPr / sectPr 子元素的合法顺序，插入时用，免得 Word 报文档损坏
PPR_ORDER = [
    "pStyle", "keepNext", "keepLines", "pageBreakBefore", "framePr", "widowControl",
    "numPr", "suppressLineNumbers", "pBdr", "shd", "tabs", "suppressAutoHyphens",
    "kinsoku", "wordWrap", "overflowPunct", "topLinePunct", "autoSpaceDE", "autoSpaceDN",
    "bidi", "adjustRightInd", "snapToGrid", "spacing", "ind", "contextualSpacing",
    "mirrorIndents", "suppressOverlap", "jc", "textDirection", "textAlignment",
    "textboxTightWrap", "outlineLvl", "divId", "cnfStyle", "rPr", "sectPr", "pPrChange",
]
TBL_ORDER = [
    "tblStyle", "tblpPr", "tblOverlap", "bidiVisual", "tblStyleRowBandSize",
    "tblStyleColBandSize", "tblW", "jc", "tblCellSpacing", "tblInd", "tblBorders",
    "shd", "tblLayout", "tblCellMar", "tblLook", "tblCaption", "tblDescription",
]
SECT_ORDER = [
    "footnotePr", "endnotePr", "type", "pgSz", "pgMar", "paperSrc", "pgBorders",
    "lnNumType", "pgNumType", "cols", "formProt", "vAlign", "noEndnote", "titlePg",
    "textDirection", "bidi", "rtlGutter", "docGrid", "printerSettings", "sectPrChange",
]


# ---------------------------------------------------------------- 基础排版

def insert_ordered(parent, child, order):
    """按 schema 顺序把 child 插进 parent。"""
    name = child.tag.split("}")[1]
    later = set(order[order.index(name) + 1:])
    for i, node in enumerate(parent):
        if node.tag.split("}")[1] in later:
            parent.insert(i, child)
            return child
    parent.append(child)
    return child


def fmt_run(run, size, east=SONG, bold=False, latin=TNR):
    """字号 + 中西文字体：中文走 eastAsia，数字与英文走 Times New Roman。"""
    run.font.size = Pt(size)
    run.font.bold = bold
    run.font.name = latin
    rpr = run._element.get_or_add_rPr()
    rf = rpr.find(qn("w:rFonts"))
    if rf is None:
        rf = OxmlElement("w:rFonts")
        rpr.insert(0, rf)
    rf.set(qn("w:ascii"), latin)
    rf.set(qn("w:hAnsi"), latin)
    rf.set(qn("w:eastAsia"), east)
    return run


def style_par(par, size, spacing, east=SONG, bold=False, indent=0.0,
              align=None, before=0.0, after=0.0, keep_next=False, latin=TNR):
    pf = par.paragraph_format
    pf.line_spacing = spacing
    pf.space_before = Pt(before)
    pf.space_after = Pt(after)
    pf.first_line_indent = Pt(size * indent) if indent else Pt(0)
    if align is not None:
        par.alignment = align
    if keep_next:
        pf.keep_with_next = True
    for run in par.runs:
        fmt_run(run, size, east, bold, latin)
    return par


def add_runs(par, text, size, east=SONG, bold=False):
    """支持 ~x~ 下标标记，其余原样成 run。"""
    for i, chunk in enumerate(re.split(r"~([^~]*)~", text)):
        if not chunk:
            continue
        run = par.add_run(chunk)
        fmt_run(run, size, east, bold)
        if i % 2 == 1:
            run.font.subscript = True
    return par


def add_par(doc, text="", size=XIAOSI, spacing=1.3, east=SONG, bold=False,
            indent=2.0, align=None, before=0.0, after=0.0, keep_next=False):
    p = doc.add_paragraph()
    if text:
        add_runs(p, text, size, east, bold)
    return style_par(p, size, spacing, east, bold, indent, align, before, after, keep_next)


def add_heading(doc, text, level):
    if level == 1:
        return add_par(doc, text, XIAOSAN, 2.0, HEI, False, 0.0,
                       WD_ALIGN_PARAGRAPH.CENTER, 12.0, 6.0, True)
    if level == 2:
        return add_par(doc, text, SIHAO, 1.5, SONG, True, 0.0,
                       WD_ALIGN_PARAGRAPH.LEFT, 6.0, 3.0, True)
    return add_par(doc, text, XIAOSI, 1.3, SONG, False, 0.0,
                   WD_ALIGN_PARAGRAPH.LEFT, 3.0, 0.0, True)


def add_image(doc, path, width_cm=14.5):
    p = doc.add_paragraph()
    p.alignment = WD_ALIGN_PARAGRAPH.CENTER
    p.paragraph_format.line_spacing = 1.0
    p.paragraph_format.space_before = Pt(6)
    p.paragraph_format.space_after = Pt(3)
    p.paragraph_format.keep_with_next = True
    p.add_run().add_picture(path, width=Cm(width_cm))
    return p


def add_caption(doc, text):
    """图名：图下方居中，五号宋体单倍行距，序号不加标点。"""
    p = doc.add_paragraph()
    p.add_run(text)
    return style_par(p, WUHAO, 1.0, SONG, False, 0.0,
                     WD_ALIGN_PARAGRAPH.CENTER, 0.0, 9.0)


def set_table_borders(table):
    """模板里没有表格样式，直接写 tblBorders：0.5 pt 单线。"""
    tbl_pr = table._tbl.tblPr
    borders = OxmlElement("w:tblBorders")
    for edge in ("top", "left", "bottom", "right", "insideH", "insideV"):
        el = OxmlElement("w:" + edge)
        el.set(qn("w:val"), "single")
        el.set(qn("w:sz"), "4")
        el.set(qn("w:space"), "0")
        el.set(qn("w:color"), "auto")
        borders.append(el)
    insert_ordered(tbl_pr, borders, TBL_ORDER)


def add_note(doc, text):
    """图注：分图说明放在图题下方，五号宋体单倍行距。"""
    p = doc.add_paragraph()
    p.add_run(text)
    return style_par(p, WUHAO, 1.0, SONG, False, 0.0,
                     WD_ALIGN_PARAGRAPH.CENTER, 0.0, 9.0)


def mrun(text, upright=False):
    """一个公式字符段；upright 用于 color、emit 这类多字母名。"""
    style = '<m:rPr><m:sty m:val="p"/></m:rPr>' if upright else ""
    esc = text.replace("&", "&amp;").replace("<", "&lt;")
    return (
        "<m:r>" + style +
        '<w:rPr><w:rFonts w:ascii="Cambria Math" w:hAnsi="Cambria Math"/>'
        '<w:sz w:val="24"/></w:rPr>'
        '<m:t xml:space="preserve">' + esc + "</m:t></m:r>"
    )


def msup(base, sup):
    return "<m:sSup><m:e>" + base + "</m:e><m:sup>" + sup + "</m:sup></m:sSup>"


def msub(base, sub):
    return "<m:sSub><m:e>" + base + "</m:e><m:sub>" + sub + "</m:sub></m:sSub>"


def mfrac(num, den):
    return "<m:f><m:num>" + num + "</m:num><m:den>" + den + "</m:den></m:f>"


def add_formula(doc, body, number):
    """公式：OMML 公式对象居中，编号用右对齐制表位放在行末。"""
    p = doc.add_paragraph()
    stops = p.paragraph_format.tab_stops
    stops.add_tab_stop(Cm(TEXT_W / 2), WD_TAB_ALIGNMENT.CENTER)
    stops.add_tab_stop(Cm(TEXT_W), WD_TAB_ALIGNMENT.RIGHT)
    p.add_run().add_tab()
    p._p.append(parse_xml(
        '<m:oMath xmlns:m="%s" xmlns:w="%s">%s</m:oMath>' % (M_NS, W_NS, body)))
    tail = p.add_run()
    tail.add_tab()
    p.add_run("(%s)" % number)
    return style_par(p, XIAOSI, 1.3, SONG, False, 0.0,
                     WD_ALIGN_PARAGRAPH.LEFT, 6.0, 6.0)


EQ1 = (mrun("a") + mrun(" = ") + mrun("−1.5·") + msup(mrun("h"), mrun("2"))
       + mrun("·") + mfrac(mrun("x"), msup(mrun("r"), mrun("5"))))
EQ2 = (mrun("color", True) + mrun(" ← ") + mrun("color", True) + mrun(" + ")
       + mrun("emit", True) + mrun("·") + mrun("T") + mrun("·") + mrun("ds", True)
       + mrun("，") + mrun("T") + mrun(" ← ") + mrun("T") + mrun("·(1 − ")
       + mrun("σ") + mrun("·") + mrun("ds", True) + mrun(")"))
EQ3 = (mrun("top", True) + mrun(" = 0.6·(0.45 + 1.55·")
       + msub(mrun("h"), mrun("1")) + mrun(" + 0.45·(")
       + msub(mrun("h"), mrun("2")) + mrun(" − 0.5))"))


# ---------------------------------------------------------------- 分节与页眉页脚

def end_section_at(par):
    """把分节符放进 par 的 pPr：该段成为当前节的最后一段。"""
    sect = copy.deepcopy(par.part.document.element.body.find(qn("w:sectPr")))
    insert_ordered(par._p.get_or_add_pPr(), sect, PPR_ORDER)


def set_page_field(par, size=XIAOWU):
    fld = OxmlElement("w:fldSimple")
    fld.set(qn("w:instr"), "PAGE")
    run = OxmlElement("w:r")
    t = OxmlElement("w:t")
    t.text = "1"
    run.append(t)
    fld.append(run)
    par._p.append(fld)
    style_par(par, size, 1.0, SONG, False, 0.0, WD_ALIGN_PARAGRAPH.CENTER)


def set_header(section, text):
    hdr = section.header
    hdr.is_linked_to_previous = False
    par = hdr.paragraphs[0]
    par.text = ""
    par.add_run(text)
    style_par(par, XIAOWU, 1.0, SONG, False, 0.0, WD_ALIGN_PARAGRAPH.CENTER)
    ppr = par._p.get_or_add_pPr()
    bdr = OxmlElement("w:pBdr")
    bottom = OxmlElement("w:bottom")
    bottom.set(qn("w:val"), "single")
    bottom.set(qn("w:sz"), "6")
    bottom.set(qn("w:space"), "1")
    bottom.set(qn("w:color"), "auto")
    bdr.append(bottom)
    insert_ordered(ppr, bdr, PPR_ORDER)


def set_footer_page(section):
    ftr = section.footer
    ftr.is_linked_to_previous = False
    par = ftr.paragraphs[0]
    par.text = ""
    set_page_field(par)


def set_numbering(section, fmt, start=1):
    sect = section._sectPr
    pg = sect.find(qn("w:pgNumType"))
    if pg is None:
        pg = OxmlElement("w:pgNumType")
        insert_ordered(sect, pg, SECT_ORDER)
    pg.set(qn("w:fmt"), fmt)
    pg.set(qn("w:start"), str(start))


# ---------------------------------------------------------------- 目录

def load_pages():
    if os.path.exists(PAGE_CACHE):
        with open(PAGE_CACHE, encoding="utf-8") as f:
            return json.load(f)
    return {}


def add_toc(doc, entries, pages):
    add_par(doc, "目录", XIAOSAN, 2.0, HEI, False, 0.0,
            WD_ALIGN_PARAGRAPH.CENTER, 0.0, 12.0)

    def entry(text, level):
        p = doc.add_paragraph()
        pf = p.paragraph_format
        pf.tab_stops.add_tab_stop(Cm(TEXT_W), WD_TAB_ALIGNMENT.RIGHT, WD_TAB_LEADER.DOTS)
        pf.left_indent = Pt(XIAOSI * 2 * (level - 1))
        p.add_run(text + "\t" + str(pages.get(text, 0)))
        style_par(p, XIAOSI, 1.3, SONG, False, 0.0, WD_ALIGN_PARAGRAPH.LEFT)
        return p

    last = None
    for text, level in entries:
        last = entry(text, level)
    return last


def measure_pages(path, targets):
    """用 Word 打开成品，量出每个标题所在页（物理页），返回 {标题: 页}。"""
    import win32com.client as win32

    app = win32.DispatchEx("Word.Application")
    app.Visible = False
    app.DisplayAlerts = 0
    found = {}
    try:
        doc = app.Documents.Open(os.path.abspath(path), ReadOnly=True)
        try:
            for i in range(1, doc.Paragraphs.Count + 1):
                rng = doc.Paragraphs(i).Range
                text = rng.Text.replace("\r", "").replace("\x07", "").strip()
                if text in targets and text not in found:
                    found[text] = int(rng.Information(3))  # wdActiveEndPageNumber
        finally:
            doc.Close(False)
    finally:
        app.Quit()
    return found


def export_pdf(path):
    import win32com.client as win32

    app = win32.DispatchEx("Word.Application")
    app.Visible = False
    app.DisplayAlerts = 0
    try:
        doc = app.Documents.Open(os.path.abspath(path), ReadOnly=True)
        try:
            doc.ExportAsFixedFormat(
                OutputFileName=os.path.abspath(PDF),
                ExportFormat=17,  # wdExportFormatPDF
                OpenAfterExport=False,
            )
        finally:
            doc.Close(False)
    finally:
        app.Quit()


# ---------------------------------------------------------------- 正文内容

CHAPTERS = [
    ("1", "程序结果展示", [
        ("1.1", "成片规格"),
        ("1.2", "阴影与光子环"),
        ("1.3", "光栅段"),
        ("1.4", "云模型对比"),
        ("1.5", "CPU与GPU一致性"),
        ("1.6", "配乐与署名"),
    ]),
    ("2", "程序设计介绍", [
        ("2.1", "三条流水线"),
        ("2.2", "单帧计算流程"),
        ("2.3", "体积盘模型"),
        ("2.4", "相机与吸积盘参数"),
    ]),
    ("3", "程序设计所遇问题及解决", [
        ("3.1", "噪声与数值"),
        ("3.2", "画面问题"),
        ("3.3", "环境与性能"),
    ]),
    ("4", "组队信息与分工情况", []),
    ("5", "课程学习总结", []),
]
REF_TITLE = "参考文献"

PROBLEMS = {
    "3.1": [
        ("噪声接缝", "用 atan2 取角向坐标时，φ 在 ±π 处跳变，画面上留下一条竖直硬缝。",
         "改为把采样点旋转到共转系（绕 y 轴旋转 −Ω(r)·t）后再取三维噪声，接缝消失，且天然带开普勒差速。"),
        ("整数溢出", "stars 的整数哈希在 cell_x = −1 时发生下溢，debug 构建直接 panic。",
         "五处 a·k + b 形式的混入统一改用 wrapping_mul / wrapping_add，release 与 debug 行为一致。"),
        ("CPU/GPU 不一致", "改完云模型后两边 PSNR 只有 13 dB，CPU 整幅偏亮。",
         "定位到 GPU 在“点在云层外但还在辉光区”时提前 return，丢掉了辉光；改为辉光与云叠加后再判断，PSNR 回到 40 dB。"),
    ],
    "3.2": [
        ("云像绸缎", "发光 ∝ 密度² 且剪切过快，云被拉成发光的径向细丝。",
         "发光改为密度 × 光深 × 浮雕，剪切 3.0→0.8，云顶加脊状项，噪声频率 1.8→3.2、密度幂次 1.8，才出现积云团块。"),
        ("天空水平硬边", "体积积分的粗筛条件把 |y|>1.8 的整段跳过，辉光被拦腰截断，画面上留下一条分界线。",
         "粗筛上限从 3 倍半厚度提到 6 倍，硬边消失，单帧耗时只增加约 9%。"),
        ("光子环椒盐", "阴影边缘的亮环不足 2 px，36 spp 下仍呈点状噪点。",
         "合成前对背景做 σ≈1.1 px 的可分离高斯（飞船在之后叠加，保持锐利），噪点消失。"),
    ],
    "3.3": [
        ("GPU 环境", "NVRTC 在中文路径下报 cannot open source file “cupy/complex.cuh”。",
         "把 CuPy 环境放到纯 ASCII 路径 D:/Code/.venvs/bh-gpu，问题消失；GPU 侧只跑 f32。"),
        ("精度取舍", "f64 在 GPU 上只有 f32 的 1/64 吞吐（0.19 vs 5.56 TFLOPS）。",
         "GPU 只做 f32，CPU 保留 f64 作为权威；实测 480p 82.5 dB、1080p 79.9 dB，视觉等价。"),
    ],
}

REFERENCES = [
    "James O, von Tunzelmann E, Franklin P, et al. Gravitational lensing by spinning black holes in "
    "astrophysics, and in the movie Interstellar[J]. Classical and Quantum Gravity, 2015, 32(6): 065001.",
    "Luminet J P. Image of a spherical black hole with thin accretion disk[J]. Astronomy and "
    "Astrophysics, 1979, 75: 228-235.",
    "mdreem. gr_raytracer: Schwarzschild and Kerr ray tracing[CP/OL]. "
    "https://github.com/mdreem/gr_raytracer.",
    "MacLeod K. Impact Lento[Z/OL]. incompetech.com, 2014. Licensed under CC BY 4.0, "
    "https://creativecommons.org/licenses/by/4.0/.",
]


def build():
    pages = load_pages()
    doc = Document(TEMPLATE)

    # 封面
    def rewrite(par, text):
        for r in list(par.runs)[1:]:
            r._element.getparent().remove(r._element)
        par.runs[0].text = text

    ps = doc.paragraphs
    rewrite(ps[9], "题    目  《星际穿越》式引力透镜黑洞动画")
    rewrite(ps[10], "姓    名  刘航宇")

    # 删掉模板正文（五个小节的标题与占位文字、示例图），封面保留
    cover_end = ps[19]
    for p in ps[20:]:
        p._p.getparent().remove(p._p)
    end_section_at(cover_end)

    # 目录页
    entries = []
    for num, title, subs in CHAPTERS:
        entries.append((f"{num} {title}", 1))
        entries += [(f"{sn} {st}", 2) for sn, st in subs]
    entries.append((REF_TITLE, 1))
    toc_last = add_toc(doc, entries, pages)
    end_section_at(toc_last)

    # ---------- 1 程序结果展示 ----------
    add_heading(doc, "1 程序结果展示", 1)
    add_heading(doc, "1.1 成片规格", 2)
    add_par(doc, "作品是一段 25.0 秒、1920×1080、30 fps、共 750 帧的短片，由座舱段（5 s）与贴地飞行段（20 s）"
                 "直接拼接而成，H.264 编码约 14 MB。全部像素由自写管线产生：没有图形 API，没有游戏引擎，"
                 "CPU 侧（Rust）为权威实现，GPU 侧（CuPy）是同一套算法的 f32 移植，两者在相同采样下 PSNR 85 dB。")
    add_image(doc, os.path.join(ASSETS, "fig1_storyboard.png"))
    add_caption(doc, "图1-1 成片分镜")
    add_note(doc, "（a）座舱段；（b）拼接点；（c）贴地飞行；（d）末端逼近")

    add_heading(doc, "1.2 阴影与光子环", 2)
    add_par(doc, "黑洞阴影边缘是整条管线里最难做对的地方：光子球附近的临界光线会绕行多圈，"
                 "在阴影外侧堆出一条与解析临界碰撞参数 b~c~ = 2.598 r~s~ 对应的亮环；再往外是被引力透镜"
                 "抬起、翻转的吸积盘背面像。图1-2 是从成片中裁出的阴影边缘。")
    add_image(doc, os.path.join(ASSETS, "fig2_ring.png"), 13.5)
    add_caption(doc, "图1-2 阴影、光子环与透镜化盘像（成片第 300 帧裁切）")

    add_heading(doc, "1.3 光栅段", 2)
    add_par(doc, "光栅段与光追段共用同一台虚拟相机，但走的是完全不同的路径：透视投影、视口变换、"
                 "三角形重心坐标光栅化、深度缓冲与 Phong 着色全部由手写代码完成，飞船边缘再按 2×2 超采样合成。"
                 "图1-3 是光栅路径的独立演示：1684 个顶点、3296 个三角形的 OBJ 网格，"
                 "折面明暗与环内遮挡都由 Z-buffer 给出。")
    add_image(doc, os.path.join(ASSETS, "fig_raster_ship.png"), 14.5)
    add_caption(doc, "图1-3 光栅段：OBJ 网格、Z-buffer 遮挡与 Phong 着色")

    add_heading(doc, "1.4 云模型对比", 2)
    add_par(doc, "云海的形态经过三轮迭代才从“绸缎”变成“积云”：第一版用密度平方直接驱动发光，"
                 "剪切又快，画面上只剩发光的细丝；最终版把剪切放慢到原来的 27%，给云顶加上脊状项，"
                 "并把噪声频率与密度幂次同时提高。")
    add_image(doc, os.path.join(ASSETS, "fig4_cloud.png"), 14.5)
    add_caption(doc, "图1-4 同一帧的云模型对比")
    add_note(doc, "（a）第一版：绸缎状细丝；（b）最终版：积云团块")

    add_heading(doc, "1.5 CPU与GPU一致性", 2)
    add_par(doc, "两套实现对同一场景、同一帧的渲染结果如图1-5（4 spp，关闭景深以对齐采样）。"
                 "差异只来自 f32 与 f64 的舍入，肉眼不可分辨。")
    add_image(doc, os.path.join(ASSETS, "fig5_parity.png"), 14.5)
    add_caption(doc, "图1-5 CPU（f64）与 GPU（f32）渲染对照，PSNR 85.00 dB")
    add_note(doc, "（a）CPU 权威实现（f64）；（b）GPU 移植（f32）")

    add_heading(doc, "1.6 配乐与署名", 2)
    add_par(doc, "成片配乐使用 Kevin MacLeod 的《Impact Lento》（incompetech.com），按 Creative Commons "
                 "Attribution 4.0 许可使用；截取第 5–30 秒，做 1.5 秒淡入与 2.5 秒淡出，并按 −16 LUFS 归一化。"
                 "完整署名：“Impact Lento” Kevin MacLeod (incompetech.com), Licensed under Creative Commons: "
                 "By Attribution 4.0 License, http://creativecommons.org/licenses/by/4.0/")

    # ---------- 2 程序设计介绍 ----------
    add_heading(doc, "2 程序设计介绍", 1)
    add_heading(doc, "2.1 三条流水线", 2)
    add_par(doc, "程序分为三条互相独立的流水线，共用同一套数学与相机定义，如表2-1 所示。")
    rows = [
        ("光追主体", "blackhole/（Rust，零依赖）", "测地线积分、体积盘、天空、色调映射"),
        ("GPU 移植", "gpu/（Python + CuPy RawKernel）", "同一算法的 f32/CUDA 版本，批量出帧"),
        ("光栅段", "blackhole/src/{raster,obj,xform}.rs", "透视投影、Z-buffer、Phong、2×2 超采样"),
    ]
    cap = doc.add_paragraph()
    cap.add_run("表2-1 三条流水线的分工")
    style_par(cap, WUHAO, 1.0, SONG, False, 0.0, WD_ALIGN_PARAGRAPH.CENTER, 6.0, 3.0, True)
    table = doc.add_table(rows=len(rows) + 1, cols=3)
    table.alignment = WD_TABLE_ALIGNMENT.CENTER
    set_table_borders(table)
    for row in table.rows:
        for cell in row.cells:
            cell.width = Cm(TEXT_W / 3)
    head = ["组成", "位置", "职责"]
    for j, text in enumerate(head):
        cell = table.rows[0].cells[j]
        cell.text = ""
        cell.paragraphs[0].add_run(text)
        style_par(cell.paragraphs[0], WUHAO, 1.0, SONG, True, 0.0, WD_ALIGN_PARAGRAPH.CENTER)
    for i, row in enumerate(rows, 1):
        for j, text in enumerate(row):
            cell = table.rows[i].cells[j]
            cell.text = ""
            cell.paragraphs[0].add_run(text)
            style_par(cell.paragraphs[0], WUHAO, 1.0, SONG, False, 0.0, WD_ALIGN_PARAGRAPH.LEFT)

    add_heading(doc, "2.2 单帧计算流程", 2)
    add_par(doc, "一帧的计算流程分为五步：")
    add_par(doc, "1. 相机按 look_at 建正交基，像素中心反投影为初始方向；景深开启时在光圈内抖动"
                 "着色器原点并交于焦平面。", indent=0.0)
    add_par(doc, "2. 光线在史瓦西度规中以 RK4 积分，加速度见式(2-1)，其中 h = |x×v| 沿光线守恒，"
                 "只在起点算一次。", indent=0.0)
    add_formula(doc, EQ1, "2-1")
    add_par(doc, "3. 每一步把线段交给体积积分器，按 0.07 r~s~ 的子步做前向合成，见式(2-2)。", indent=0.0)
    add_formula(doc, EQ2, "2-2")
    add_par(doc, "4. 命中视界（r < 1）则终止；逃逸到 2.8 倍初始半径外则取天空立方体贴图并叠加地平线辉光。", indent=0.0)
    add_par(doc, "5. HDR 结果经 ACES 色调映射、去饱和、对比、泛光与 γ 编码写出 PPM。", indent=0.0)

    add_heading(doc, "2.3 体积盘模型", 2)
    add_par(doc, "体积盘是本作品的核心。云顶高度由两个尺度的分形噪声决定，见式(2-3)，其中 h₁ 叠加了"
                 "脊状项 1−|2h−1|，使等值面出现尖脊；密度取峰状噪声的 1.8 次幂，再乘竖直包络与内外缘收敛。")
    add_formula(doc, EQ3, "2-3")
    add_par(doc, "发光不再是密度的平方，而是密度 × 朝内缘光源的光深 × 顶面浮雕，"
                 "这样云团才有受光面与暗缝，而不是一团均匀的雾。")

    add_heading(doc, "2.4 相机与吸积盘参数", 2)
    add_par(doc, "吸积盘与相机都用几何单位（r~s~ = 1、G = c = 1、M = 0.5）。盘内缘取最内稳定圆轨道 3 r~s~，"
                 "外缘 14 r~s~，半厚 0.6 r~s~，色温 4500 K；相机沿 r 8.6→7.6、y 1.45→1.2 的贴地轨迹飞行，"
                 "俯角 7°、视场 52°，视线由切向偏向黑洞 0.62，黑洞因此被推到画面右侧并被画幅切掉一部分。")
    add_par(doc, "光栅段的矩阵运算集中在 xform.rs：Mat4 负责平移、旋转、缩放、透视与 look_at。"
                 "三角形经过近平面裁剪后投影到屏幕，用重心坐标插值深度与法线，再做 Z-buffer 测试与 Phong 着色。")

    # ---------- 3 问题与解决 ----------
    add_heading(doc, "3 程序设计所遇问题及解决", 1)
    index = 1
    for sub, title in [("3.1", "噪声与数值"), ("3.2", "画面问题"), ("3.3", "环境与性能")]:
        add_heading(doc, f"{sub} {title}", 2)
        for name, cause, fix in PROBLEMS[sub]:
            add_par(doc, f"（{index}）{name}：{cause}", indent=0.0)
            add_par(doc, f"解决：{fix}")
            index += 1

    # ---------- 4 组队 ----------
    add_heading(doc, "4 组队信息与分工情况", 1)
    add_par(doc, "无组队，独立完成。")

    # ---------- 5 总结 ----------
    add_heading(doc, "5 课程学习总结", 1)
    add_par(doc, "这门课最有价值的部分是把“图形学”从一组公式变成一条能跑出画面的管线。"
                 "写光栅化时，重心坐标、透视校正与深度缓冲在纸上是三行公式，落到代码里却要先解决"
                 "近平面裁剪、背面朝向与插值精度；写光线追踪时，测地线积分看起来只是一个 RK4，"
                 "真正决定画面的是步长、终止条件与体积采样密度之间的取舍。")
    add_par(doc, "第二个收获是“先测再调”。云模型的三轮迭代里，凭感觉改参数往往会越改越糟；"
                 "把参考片的平均亮度、近黑像素占比、饱和中位数测出来，再对照自己的画面，"
                 "才知道问题出在曝光、构图还是模型本身。CPU/GPU 的 13 dB 差异也是靠逐区域取均值定位的。")
    add_par(doc, "第三点是工程上的克制：Rust 侧坚持零外部依赖，并行只用 std::thread::scope，"
                 "所有随机性由 hash01 派生，保证换线程数画面不变；GPU 侧只在 f32 上做移植，"
                 "并把“改算法必须同步两侧”写成约束。这些规矩让后期反复重渲 600 帧时，"
                 "每次改动都可复现、可对照。")
    add_par(doc, "建议：课程可以增加一次“同一场景、不同实现”的对照作业（例如光栅与光追各出一版），"
                 "比单独讲管线更容易看清两种范式的边界。")

    # ---------- 参考文献（不编号） ----------
    add_heading(doc, REF_TITLE, 1)
    for ref in REFERENCES:
        p = doc.add_paragraph()
        p.add_run(ref)
        style_par(p, WUHAO, 1.0, SONG, False, 0.0, WD_ALIGN_PARAGRAPH.LEFT, 0.0, 3.0)

    # ---------- 三节：封面 / 目录 / 正文 ----------
    sections = doc.sections
    assert len(sections) == 3, f"分了 {len(sections)} 节，应为 3 节"
    sections[0].header.is_linked_to_previous = False
    sections[0].footer.is_linked_to_previous = False
    set_header(sections[1], "目录")
    set_footer_page(sections[1])
    set_numbering(sections[1], "upperRoman", 1)
    set_header(sections[2], HEADER_TEXT)
    set_footer_page(sections[2])
    set_numbering(sections[2], "decimal", 1)

    doc.save(OUT)
    return entries


def main():
    entries = build()
    if "--pdf" in sys.argv:
        export_pdf(OUT)
        print("已导出", PDF)
        return

    try:
        phys = measure_pages(OUT, {text for text, _ in entries})
    except Exception as exc:  # Word 不可用就保留占位页码
        print("警告：无法用 Word 量分页（%s），目录页码留 0" % exc)
        return

    first = phys.get(entries[0][0])
    if not first:
        print("警告：没量到第一章所在页，目录页码留 0")
        return
    offset = first - 1
    old = load_pages()
    pages = {}
    for text, _level in entries:
        if text in phys:
            pages[text] = phys[text] - offset
        elif text in old:
            pages[text] = old[text]
    pages = {k: v for k, v in pages.items() if v > 0}

    with open(PAGE_CACHE, "w", encoding="utf-8") as f:
        json.dump(pages, f, ensure_ascii=False, indent=1)
    build()  # 用真实页码再生成一版，分页不变
    print("目录页码：", json.dumps(pages, ensure_ascii=False))
    print("已生成", OUT)


if __name__ == "__main__":
    main()
