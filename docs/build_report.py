"""按课程模板生成《计算机图形学》考查报告。

模板 docs/计算机图形学考查报告模板.docx 的五个小节标题与编号保留，
正文与配图由本脚本插入。
"""

import os

from docx import Document
from docx.enum.text import WD_ALIGN_PARAGRAPH
from docx.oxml.ns import qn
from docx.shared import Cm, Pt

TEMPLATE = "docs/计算机图形学考查报告模板.docx"
OUT = "docs/计算机图形学考核报告-刘航宇-引力透镜黑洞动画.docx"
ASSETS = "docs/assets/report"


def set_body(par, text="", size=10.5, indent=True, bold=False):
    par.paragraph_format.line_spacing = 1.5
    par.paragraph_format.space_after = Pt(0)
    if indent:
        par.paragraph_format.first_line_indent = Pt(size * 2)
    if text:
        run = par.add_run(text)
        run.font.size = Pt(size)
        run.font.name = "宋体"
        run._element.rPr.rFonts.set(qn("w:eastAsia"), "宋体")
        run.font.bold = bold
    return par


def new_par(anchor, text="", **kw):
    """在 anchor 之后插入一个段落。"""
    p = anchor.part.document.add_paragraph()
    set_body(p, text, **kw)
    anchor._p.addnext(p._p)
    return p


def new_image(anchor, path, width_cm=14.5):
    p = anchor.part.document.add_paragraph()
    p.alignment = WD_ALIGN_PARAGRAPH.CENTER
    p.add_run().add_picture(path, width=Cm(width_cm))
    anchor._p.addnext(p._p)
    return p


def new_caption(anchor, text):
    p = anchor.part.document.add_paragraph()
    p.alignment = WD_ALIGN_PARAGRAPH.CENTER
    run = p.add_run(text)
    run.font.size = Pt(9)
    run.font.name = "宋体"
    run._element.rPr.rFonts.set(qn("w:eastAsia"), "宋体")
    anchor._p.addnext(p._p)
    return p


def main():
    doc = Document(TEMPLATE)
    ps = doc.paragraphs

    # 封面：题目与姓名（整段重写，避免残留模板文字）
    def rewrite(par, text):
        for r in list(par.runs)[1:]:
            r._element.getparent().remove(r._element)
        par.runs[0].text = text

    rewrite(ps[9], "题    目  《星际穿越》式引力透镜黑洞动画")
    rewrite(ps[10], "姓    名  刘航宇")

    # 找到五个小节标题
    heads = {p.text.strip(): p for p in doc.paragraphs}

    # 删掉模板里示例截图那一整段（含图，无文字）
    for p in doc.paragraphs:
        if not p.text.strip() and p._p.findall('.//' + qn('w:drawing')):
            p._p.getparent().remove(p._p)

    # 删除正文占位段（含示例图）
    for key in ["将主要程序运行结果截图，并加编号与图名显示，如下图：", "图1 三角形光栅化（重心坐标法）",
                "主要介绍程序的整体设计、类的设计，及有关函数的设计与实现；",
                "将程序设计过程中所遇的问题进行记录，同时给出具体解决方法；",
                "如有组队，则介绍组队队员信息与分工情况。如无组队，则填无。",
                "课程学习总结与反思，收获与建议等。"]:
        p = heads.get(key)
        if p is not None:
            p._p.getparent().remove(p._p)

    # ---------- 一、程序结果展示 ----------
    cur = heads["程序结果展示"]
    cur = new_par(cur, "作品是一段 25.0 秒、1920×1080、30 fps、共 750 帧的短片，由座舱段（5 s）与贴地飞行段（20 s）"
                       "直接拼接而成，H.264 编码约 14 MB。全部像素由自写管线产生：没有图形 API，没有游戏引擎，"
                       "CPU 侧（Rust）为权威实现，GPU 侧（CuPy）是同一套算法的 f32 移植，两者在相同采样下 PSNR 85 dB。")
    cur = new_image(cur, os.path.join(ASSETS, "fig1_storyboard.png"))
    cur = new_caption(cur, "图1 成片分镜：座舱段（左上）、拼接点（右上）、贴地飞行（左下）与末端逼近（右下）")

    cur = new_par(cur, "黑洞阴影边缘是整条管线里最难做对的地方：光子球附近的临界光线会绕行多圈，"
                       "在阴影外侧堆出一条与解析临界碰撞参数 b_c = 2.598 r_s 对应的亮环；再往外是被引力透镜"
                       "抬起、翻转的吸积盘背面像。下图是从成片中裁出的阴影边缘。")
    cur = new_image(cur, os.path.join(ASSETS, "fig2_ring.png"), 13.5)
    cur = new_caption(cur, "图2 阴影、光子环与透镜化盘像（成片第 300 帧裁切）")

    cur = new_par(cur, "光栅段与光追段共用同一台虚拟相机，但走的是完全不同的路径：透视投影、视口变换、"
                       "三角形重心坐标光栅化、深度缓冲与 Phong 着色全部由手写代码完成；座舱仪表则由"
                       "Bresenham 直线、中点圆与 Cohen–Sutherland 裁剪绘制。下图是光栅路径的独立演示："
                       "1684 个顶点、3296 个三角形的 OBJ 网格，右上角的罗盘用中点圆画外圈、放射刻度用直线，"
                       "左下角的刻度尺经过 Cohen–Sutherland 裁剪。")
    cur = new_image(cur, os.path.join(ASSETS, "fig_raster_ship.png"), 14.5)
    cur = new_caption(cur, "图3 光栅段：OBJ 网格、Z-buffer 遮挡、Phong 着色与座舱 HUD")

    cur = new_par(cur, "云海的形态经过三轮迭代才从“绸缎”变成“积云”：第一版用密度平方直接驱动发光，"
                       "剪切又快，画面上只剩发光的细丝；最终版把剪切放慢到原来的 27%，给云顶加上脊状项，"
                       "并把噪声频率与密度幂次同时提高。")
    cur = new_image(cur, os.path.join(ASSETS, "fig4_cloud.png"), 14.5)
    cur = new_caption(cur, "图4 同一帧的云模型对比：左为第一版（绸缎状细丝），右为最终版（积云团块）")

    cur = new_par(cur, "两套实现对同一场景、同一帧的渲染结果如下（4 spp，关闭景深以对齐采样）。"
                       "差异只来自 f32 与 f64 的舍入，肉眼不可分辨。")
    cur = new_image(cur, os.path.join(ASSETS, "fig5_parity.png"), 14.5)
    cur = new_caption(cur, "图5 CPU（f64）与 GPU（f32）渲染对照，PSNR 85.00 dB")

    cur = new_par(cur, "成片配乐使用 Kevin MacLeod 的《Impact Lento》（incompetech.com），按 Creative Commons "
                       "Attribution 4.0 许可使用；截取第 5–30 秒，做 1.5 秒淡入与 2.5 秒淡出，并按 −16 LUFS 归一化。"
                       "完整署名：\"Impact Lento\" Kevin MacLeod (incompetech.com), Licensed under Creative Commons: "
                       "By Attribution 4.0 License, http://creativecommons.org/licenses/by/4.0/")

    # ---------- 二、程序设计介绍 ----------
    cur = heads["程序设计介绍"]
    cur = new_par(cur, "程序分为三条互相独立的流水线，共用同一套数学与相机定义：", indent=True)
    table_rows = [
        ("光追主体", "blackhole/（Rust，零依赖）", "测地线积分、体积盘、天空、色调映射"),
        ("GPU 移植", "gpu/（Python + CuPy RawKernel）", "同一算法的 f32/CUDA 版本，批量出帧"),
        ("光栅与 HUD", "blackhole/src/{raster,obj,xform,hud}.rs", "透视投影、Z-buffer、Phong、Bresenham/中点圆/裁剪"),
    ]
    for name, where, what in table_rows:
        cur = new_par(cur, f"● {name}：{where} —— {what}", indent=False)

    cur = new_par(cur, "一帧的计算流程如下：")
    flow = [
        "相机按 look_at 建正交基，像素中心反投影为初始方向；景深开启时在光圈内抖动着色器原点并交于焦平面。",
        "光线在史瓦西度规中以 RK4 积分：a = −1.5·h²·x/r⁵，h = |x×v| 沿光线守恒，只在起点算一次。",
        "每一步把线段交给体积积分器，按 0.07 r_s 的子步做前向合成：color += emit·T·ds，T *= 1−σ·ds。",
        "命中视界（r < 1）则终止；逃逸到 2.8 倍初始半径外则取天空立方体贴图并叠加地平线辉光。",
        "HDR 结果经 ACES 色调映射、去饱和、对比、泛光与 γ 编码写出 PPM。",
    ]
    for i, s in enumerate(flow, 1):
        cur = new_par(cur, f"{i}. {s}")

    cur = new_par(cur, "体积盘是本作品的核心。云顶高度由两个尺度的分形噪声决定，"
                       "top = 0.6·(0.45 + 1.55·h₁ + 0.45·(h₂−0.5))，其中 h₁ 叠加了脊状项 1−|2h−1|，"
                       "使等值面出现尖脊；密度取峰状噪声的 1.8 次幂，再乘竖直包络与内外缘收敛。"
                       "发光不再是密度的平方，而是密度 × 朝内缘光源的光深 × 顶面浮雕，"
                       "这样云团才有受光面与暗缝，而不是一团均匀的雾。")

    cur = new_par(cur, "吸积盘与相机都用几何单位（r_s = 1、G = c = 1、M = 0.5）。盘内缘取最内稳定圆轨道 3 r_s，"
                       "外缘 14 r_s，半厚 0.6 r_s，色温 4500 K；相机沿 r 8.6→7.6、y 1.45→1.2 的贴地轨迹飞行，"
                       "俯角 7°、视场 52°，视线由切向偏向黑洞 0.62，黑洞因此被推到画面右侧并被画幅切掉一部分。")

    cur = new_par(cur, "光栅段的矩阵运算集中在 xform.rs：Mat4 负责平移、旋转、缩放、透视与 look_at，"
                       "Mat3 负责 HUD 的二维平移、旋转与错切（标尺刻度即由错切生成）。三角形经过近平面裁剪后投影到屏幕，"
                       "用重心坐标插值深度与法线，再做 Z-buffer 测试与 Phong 着色。")

    # ---------- 三、问题与解决 ----------
    cur = heads["程序设计所遇问题及解决"]
    problems = [
        ("噪声接缝", "用 atan2 取角向坐标时，φ 在 ±π 处跳变，画面上留下一条竖直硬缝。",
         "改为把采样点旋转到共转系（绕 y 轴旋转 −Ω(r)·t）后再取三维噪声，接缝消失，且天然带开普勒差速。"),
        ("整数溢出", "stars 的整数哈希在 cell_x = −1 时发生下溢，debug 构建直接 panic。",
         "五处 a·k + b 形式的混入统一改用 wrapping_mul / wrapping_add，release 与 debug 行为一致。"),
        ("GPU 环境", "NVRTC 在中文路径下报 cannot open source file \"cupy/complex.cuh\"。",
         "把 CuPy 环境放到纯 ASCII 路径 D:/Code/.venvs/bh-gpu，问题消失；GPU 侧只跑 f32。"),
        ("精度取舍", "f64 在 GPU 上只有 f32 的 1/64 吞吐（0.19 vs 5.56 TFLOPS）。",
         "GPU 只做 f32，CPU 保留 f64 作为权威；实测 480p 82.5 dB、1080p 79.9 dB，视觉等价。"),
        ("CPU/GPU 不一致", "改完云模型后两边 PSNR 只有 13 dB，CPU 整幅偏亮。",
         "定位到 GPU 在“点在云层外但还在辉光区”时提前 return，丢掉了辉光；改为辉光与云叠加后再判断，PSNR 回到 40 dB。"),
        ("云像绸缎", "发光 ∝ 密度² 且剪切过快，云被拉成发光的径向细丝。",
         "发光改为密度 × 光深 × 浮雕，剪切 3.0→0.8，云顶加脊状项，噪声频率 1.8→3.2、密度幂次 1.8，才出现积云团块。"),
        ("天空水平硬边", "体积积分的粗筛条件把 |y|>1.8 的整段跳过，辉光被拦腰截断，画面上留下一条分界线。",
         "粗筛上限从 3 倍半厚度提到 6 倍，硬边消失，单帧耗时只增加约 9%。"),
        ("光子环椒盐", "阴影边缘的亮环不足 2 px，36 spp 下仍呈点状噪点。",
         "合成前对背景做 σ≈1.1 px 的可分离高斯（HUD 与飞船在之后绘制，保持锐利），噪点消失。"),
    ]
    for title, cause, fix in problems:
        cur = new_par(cur, f"（{problems.index((title, cause, fix)) + 1}）{title}：{cause}", indent=False)
        cur = new_par(cur, f"解决：{fix}")

    # ---------- 四、组队 ----------
    cur = heads["组队信息与分工情况等"]
    cur = new_par(cur, "无组队，独立完成。")

    # ---------- 五、总结 ----------
    cur = heads["课程学习总结"]
    cur = new_par(cur, "这门课最有价值的部分是把“图形学”从一组公式变成一条能跑出画面的管线。"
                       "写光栅化时，重心坐标、透视校正与深度缓冲在纸上是三行公式，落到代码里却要先解决"
                       "近平面裁剪、背面朝向与插值精度；写光线追踪时，测地线积分看起来只是一个 RK4，"
                       "真正决定画面的是步长、终止条件与体积采样密度之间的取舍。")
    cur = new_par(cur, "第二个收获是“先测再调”。云模型的三轮迭代里，凭感觉改参数往往会越改越糟；"
                       "把参考片的平均亮度、近黑像素占比、饱和中位数测出来，再对照自己的画面，"
                       "才知道问题出在曝光、构图还是模型本身。CPU/GPU 的 13 dB 差异也是靠逐区域取均值定位的。")
    cur = new_par(cur, "第三点是工程上的克制：Rust 侧坚持零外部依赖，并行只用 std::thread::scope，"
                       "所有随机性由 hash01 派生，保证换线程数画面不变；GPU 侧只在 f32 上做移植，"
                       "并把“改算法必须同步两侧”写成约束。这些规矩让后期反复重渲 600 帧时，"
                       "每次改动都可复现、可对照。")
    cur = new_par(cur, "建议：课程可以增加一次“同一场景、不同实现”的对照作业（例如光栅与光追各出一版），"
                       "比单独讲管线更容易看清两种范式的边界。")

    doc.save(OUT)
    print("已生成", OUT)


if __name__ == "__main__":
    main()
