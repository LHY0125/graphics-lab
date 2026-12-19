"""报告正文内容：五章正文、参考文献与附录说明。"""

from __future__ import annotations

from .builder import ReportBuilder
from .omml import mfrac, mr, msqrt, msub, msum, msup


def build_content(report: ReportBuilder) -> None:
    heading = report.heading
    body = report.body
    figure = report.figure
    table = report.table
    formula = report.formula
    code_block = report.code_block

    # =========================== 1 程序结果展示 ===============================

    heading("1 程序结果展示", 1)
    body(
        "本作品是一个用 Rust 2021 从零实现的 CPU 图形绘制与光线跟踪程序，桌面外壳为 "
        "Tauri 2，界面由 Vue 3 + TypeScript 负责，默认窗口为 1440×960 逻辑像素。Rust 侧"
        "不使用 OpenGL、DirectX 等图形 API，也不使用游戏引擎；直线、圆、三角形填充、矩阵"
        "变换、裁剪、投影、消隐、光照、纹理采样和光线求交全部由本项目代码计算[1]。"
    )
    body(
        "程序共七个页面，用页签或数字键 1–7 切换：图元光栅化、二维变换、直线裁剪、"
        "三维模型、光照、纹理和光线跟踪。S 键保存当前视口 PNG；无窗口模式执行 "
        "graphics-lab-shot --shot 可一次输出七页视口 PPM，用于算法回归与报告核对。"
    )

    heading("1.1 运行环境与页面总览", 2)
    body(
        "开发与测试环境为 Windows 10/11、Rust stable（x86_64-pc-windows-gnu）、"
        "Tauri 2.13、Vue 3.5、Vite 8 与 pnpm 12。默认窗口为 1440×960 逻辑像素，"
        "Rust 视口固定为 1005×726 物理像素；本机 125% DPI 下界面截图实际为 1800×1200。"
        "程序离线运行，不依赖网络；Blender 导出的 OBJ 与 PNG 贴图编译进 Rust 可执行文件。"
    )
    body(
        "七个页面分别覆盖任务书的 14 项要求：第1页 覆盖基本图元，第2页 覆盖二维基本与复合变换，"
        "第3页 覆盖两种直线裁剪，第4页 覆盖三维变换、模型读取、观察、投影与消隐，第5页 覆盖三种光照，"
        "第6页 覆盖三种纹理，第7页 覆盖光线跟踪与阴影。所有页面都可以现场切换开关或改变参数，"
        "不是预先渲染的图片。"
    )
    body(
        "从运行结构看，Vue 只发送命令并显示快照；Tauri 命令把命令交给 CoreSession，"
        "后者修改唯一的 App 状态并调用 scene::render_viewport。Rust 把 RGBA 原始字节经 "
        "Channel<ArrayBuffer> 发回，Vue 只用 canvas.putImageData 显示。界面层不复制矩阵、"
        "裁剪或光追逻辑，因此替换界面不会影响几何、光栅化与光追模块。"
    )
    body(
        "程序没有使用随机数、系统时间或线程调度来决定画面内容；同一组相机、变换和光照参数"
        "必然得到逐字节一致的结果。因此 --shot 的七页视口 PPM 可以与 golden 做逐字节比较，"
        "测试也可以对像素、矩阵和求交结果做精确比较，而不会因运行环境不同产生偶发差异。"
    )
    body(
        "验证方面，项目使用 cargo fmt --check 保证格式、clippy -D warnings 保证静态检查，"
        "并运行 66 项 Rust 单元测试和 7 项 Vue/Vitest 测试。Rust 测试覆盖矩阵复合、两种"
        "裁剪器的退化输入、相邻三角形共享边、透视校正、镜像后的背面剔除、投影差异、"
        "光照/纹理分支、球体求交、PNG 写盘与确定性渲染；--shot 再对七个视口做端到端像素检查。"
    )

    heading("1.2 图元与二维变换", 2)
    body(
        "图 1-1 是图元页。两条斜线使用 Bresenham 整数算法，覆盖全部八个卦限；圆使用中点圆"
        "算法，只计算一个八分圆后对称写出其余部分；三角形使用边函数逐像素判断内外，"
        "并同时接受顺时针与逆时针两种顶点顺序。页面右上角的面板标出了当前使用的算法。"
    )
    figure("tauri/1-primitives.png", "图1-1 图元光栅化页")
    body(
        "图 1-2 是二维变换页。灰色轮廓是变换前的四边形，青色轮廓是变换后的结果，"
        "两个金色十字分别是原始中心与可移动的变换中心。程序按“缩放 → 镜像 → 错切 → 旋转 → "
        "绕任意中心 → 平移”的顺序复合 3×3 齐次矩阵；右侧面板提供旋转、中心、平移、两轴缩放、"
        "错切与镜像控件，也可用方向键等快捷键调整。"
    )
    figure("tauri/2-transforms.png", "图1-2 二维变换页")
    body(
        "图元页的每个像素都以整数格点为单位。画布在进入 Bresenham 或中点圆之前先按逻辑倍率"
        "换算到物理像素；直线先裁剪到画布范围，避免超大坐标产生巨量无效循环。第1页的三角形"
        "按边函数符号包含边界，三维光栅化器则另外使用 top-left 规则处理共享边，避免重复"
        "写入或漏像素。"
    )
    body(
        "二维页把平移、缩放、旋转、镜像与错切组合为一个 3×3 矩阵。矩阵作用于列向量，最右侧"
        "的变换最先发生；绕任意点 p 的旋转/缩放由 T(p)·R·S·T(−p) 的共轭形式实现，最后再叠加"
        "用户平移。页面同时画出灰色原轮廓和青色变换后轮廓，金色十字标出中心，便于直接观察"
        "“中心保持不动”这一不变量。"
    )
    body(
        "图元页刻意没有开启抗锯齿，直线保持一个像素宽，斜线会出现阶梯；这是为了展示 Bresenham"
        "的整数采样结果，而不是用滤波掩盖走样。二维页的复合矩阵只改变几何位置，不改变画布"
        "分辨率，因此变换后的轮廓仍然保持清晰的像素边界。"
    )

    heading("1.3 直线裁剪与三维模型", 2)
    body(
        "图 1-3 是直线裁剪页。白色矩形是裁剪窗口，灰色线段是裁剪前的原始线段，彩色线段是"
        "裁剪结果。程序同时实现了 Cohen–Sutherland 编码裁剪与 Liang–Barsky 参数裁剪，"
        "可在右侧面板切换；两种算法共享同一组测试用例，并对反向矩形与边界重合等退化情况保持一致。"
    )
    figure("tauri/3-clipping.png", "图1-3 直线裁剪页")
    body(
        "图 1-4 是三维模型页。程序读取内嵌的 Blender OBJ 模型、512×512 基色/法线/AO/粗糙度/金属度/自发光 PNG，经过模型变换、LookAt 观察变换和"
        "投影进入裁剪空间；右侧面板切换一点、两点、三点透视与正交投影。面板还可开关背面剔除、"
        "Z 缓冲、反向绘制，并独立调整三轴旋转、平移、中心、非均匀缩放、错切与镜像；"
        "画面状态和三角形统计随命令返回的快照更新。"
    )
    figure("tauri/4-model.png", "图1-4 Blender三维模型页")
    body(
        "模型资产由 Blender 5.3 制作：assets/blender/make_model.py 在无界面模式下组合倒角箱体、"
        "护角、面板、徽标与提手，执行 Smart UV Project 后导出 OBJ、六张 PNG 与 .blend；"
        "OBJ 写入逐面法线与 vt，基色 PNG 是工业面板贴图。低模复制后经 Simple Subdivision"
        "（2 级）与噪声位移得到 33,152 个顶点的高模，再用 Cycles 的 selected-to-active 把"
        "切线空间法线烘焙到低模 512×512 UV 上；AO 则单独以 32 次采样在低模上烘焙；"
        "粗糙度与金属度由 Blender 按面板、斜纹和铆钉生成灰度图，自发光 PNG 只保留"
        "斜纹和少量面板灯。"
        "Rust 端在编译期嵌入全部资产，启动时只解析一次，第4页 旋转、缩放或切换投影时不需要"
        "重新读文件。"
    )
    body(
        "裁剪页的四条测试线覆盖了完全在外、两端穿过、一端在外以及与边界共线四类情况。"
        "编码裁剪每轮把外侧端点吸附到一条边界，参数裁剪则不断收紧 [t0,t1] 区间；两种算法"
        "输出同一组端点时，页面上的彩色线段完全重合。实现还对反向矩形、零长度线段和非有限"
        "输入做了保护，避免除零或 NaN 进入画布。"
    )
    body(
        "三维页的变换链为“缩放 → 镜像 → 错切 → 旋转 → 绕中心 → 平移”。三个缩放轴现在可以"
        "独立调节，三个坐标面的镜像也可以分别开启；奇数个镜像会把顶点绕序翻转，因此"
        "flip_winding 由镜像个数的奇偶决定，而不是简单跟随某一个布尔开关。"
    )
    body(
        "第4页的四个投影并不是四套光栅化代码，而是共用同一套 4×4 矩阵与裁剪器：一点透视把"
        "相机放在 z 轴上，两点透视把相机放到 y=0 平面，三点透视再增加相机高度，正交投影则"
        "去掉透视除法。Blender OBJ 在编译期嵌入，启动时只解析一次；解析器支持 v/vt/vn 四种"
        "面写法与负索引，并按属性三元组拆分顶点，保证每个面拥有独立的法线和 UV。"
    )

    heading("1.4 光照与纹理", 2)
    body(
        "图 1-5 用同一个球体并排展示均匀着色、平滑着色与 Phong 着色。均匀着色对每个三角形"
        "只计算一次面法线，球面能看到明显的多边形棱面；平滑着色在三个顶点分别计算颜色后插值，"
        "高光被拉成较大的块；Phong 着色逐像素插值并归一化法线，高光最集中、明暗过渡最平滑。"
        "三种模式使用同一方向光、同一材质参数，差异完全来自着色频率与法线处理。"
    )
    figure("tauri/5-lighting.png", "图1-5 光照页")
    body(
        "图 1-6 用三个球体展示颜色纹理、几何纹理与环境纹理。颜色纹理按球面 UV 采样 8×8 红白"
        "棋盘；几何纹理用正弦高度场求切线空间梯度，扰动法线后再做 Phong 着色，球面出现凹凸"
        "高光；环境纹理把视线按法线反射后采样程序化天空、地平线与太阳亮斑，形成镜面金属感。"
    )
    figure("tauri/6-textures.png", "图1-6 纹理页")
    body(
        "光照页三个球体共用同一方向光、环境项、材质和相机，只改变着色频率。Flat 每个三角形"
        "只计算一次面法线，球面能看到明显的多边形棱面；Gouraud 在三个顶点分别计算颜色后"
        "按透视权重插值，高光被拉成较大的块；Phong 逐像素插值并归一化法线，高光最集中、"
        "明暗过渡最平滑。面板上的环境光 0.16、高光 0.55、光泽度 64 是三个球体共用的参数。"
    )
    body(
        "纹理页把“颜色”“几何”“环境”三种效果分开演示：颜色纹理直接替换基色，几何纹理只扰动"
        "法线，环境纹理则按反射方向替换大部分光照结果。凹凸纹理使用 8 周期的正弦高度场，"
        "在对 u、v 求偏导后沿近似切线空间推法线，因此高光会随凹凸起伏；环境纹理使用程序化"
        "天空、地平线和太阳亮斑；这些程序化纹理不依赖外部图片。"
    )

    heading("1.5 光线跟踪与阴影", 2)
    body(
        "图 1-7 是 CPU 光线跟踪页。场景包含三个球体与棋盘地面，主光线按 2×2 超采样发射；"
        "每个交点向点光源发射阴影射线，被球体遮挡的位置只保留环境光，因此地面能看到清晰的"
        "硬阴影。中间球体反射率 0.9，递归追踪三次，能反射出两侧球体、地面与天空；左右球体"
        "保留少量反射，表面能看到棋盘的暗纹。"
    )
    figure("tauri/7-raytrace.png", "图1-7 光线跟踪页")
    body(
        "本机实测该页在 1005×717 分辨率、2×2 超采样、阴影与三次反射全部开启时约发射 "
        "937 万条光线，release 实测约 429.6 ms。渲染结果按帧缓存，只有首次进入页面或"
        "点击“重新渲染”时才重新计算，因此窗口交互仍然流畅。"
    )
    body(
        "主光线由相机位置和像素平面的二维坐标共同决定：forward、right、up 三个正交基把"
        "像素偏移映射到视锥内的方向，再归一化为单位向量。每个像素在 2×2 子像素网格内"
        "均匀取样，四个样本求平均，相当于在像素面积上做规则积分，能明显减轻球体轮廓和"
        "阴影边缘的锯齿。"
    )
    body(
        "阴影射线只检查光源距离之前的交点，避免把光源后方的物体误判为遮挡；反射光线使用"
        "反射率作为能量权重，递归三次后停止。由于主光线、阴影射线和反射射线都使用同一套"
        "球体/平面求交函数，场景中的阴影、反射与直接光照在几何上保持一致，不会出现“亮着但"
        "没有影子”的矛盾。"
    )

    # =========================== 2 程序设计介绍 ===============================

    heading("2 程序设计介绍", 1)
    heading("2.1 总体架构", 2)
    body(
        "程序按“界面—协议—状态—算法”分层。Vue 只负责页签、面板和快捷键提示；"
        "src-tauri 提供 snapshot、dispatch 与 dispatch_and_render 命令；CoreSession 保存"
        "唯一状态并调用 scene::render_viewport；scene 组合 canvas、pipeline、shade、texture "
        "和 raytrace，最后把 RGBA 帧沿 Channel 发回 Vue。总体数据流如图 2-1 所示。"
    )
    figure("fig2_1_architecture.drawio.svg", "图2-1 程序总体流程图", 14.5)
    body(
        "三维光栅化管线如图 2-2 所示。顶点属性随齐次裁剪插值，透视除法后进入屏幕空间，"
        "再依次做背面剔除、重心坐标与 Z 缓冲测试、光照/纹理求值并写入帧缓冲。"
    )
    figure("fig2_2_pipeline.drawio.svg", "图2-2 三维光栅化管线流程图", 14.0)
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
            ["第1页", "Bresenham 直线、中点圆、边函数三角形", "1"],
            ["第2页", "二维基本变换与绕任意中心的复合变换", "2、3"],
            ["第3页", "Cohen–Sutherland 与 Liang–Barsky 裁剪", "6"],
            ["第4页", "Blender 模型（OBJ + 基色/法线/AO/粗糙度/金属度/自发光）、观察、四种投影、背面剔除与 Z 缓冲", "4、5、7、8、9、10"],
            ["第5页", "均匀、平滑与 Phong 三种着色", "11"],
            ["第6页", "颜色、几何与环境三种纹理", "12"],
            ["第7页", "光线跟踪、硬阴影与递归反射", "13、14"],
        ],
        [1.8, 9.2, 3.6],
    )
    body(
        "Rust 核心按职责分为 app、core、scene、render、geometry、model 六组；src-tauri "
        "只做命令与窗口适配，src/ui 只做展示。各模块职责见表 2-2。模块之间只通过明确的数据"
        "结构连接：scene 不知道 Vue，pipeline 不知道具体页面，raytrace 只返回像素数组，"
        "便于分别测试。"
    )
    module_table = table(
        "表2-2 模块划分",
        ["模块", "职责", "关键内容"],
        [
            ["app", "渲染状态", "页面、投影、二维/三维变换、光追缓存"],
            ["core", "会话与帧协议", "CoreSession、Command、Snapshot、RGBA 帧、PNG 保存"],
            ["scene", "七页视口", "图元、变换、裁剪、模型、光照、纹理、光追布局"],
            ["render::canvas", "画布与基本图元", "逻辑坐标、Bresenham、中点圆、边函数、PPM/PNG"],
            ["render::pipeline", "光栅化", "六平面裁剪、透视校正、背面剔除、Z 缓冲"],
            ["render::shade", "光照与纹理", "Blinn–Phong/PBR、法线/AO/粗糙度/金属度/自发光"],
            ["render::texture", "PNG 图片纹理", "解码、UV、法线/AO/粗糙度/金属度/自发光"],
            ["render::raytrace", "光线跟踪", "球/平面求交、阴影射线、递归反射、超采样"],
            ["geometry::geom2d", "二维数学", "矩形、两种裁剪、3×3 仿射矩阵"],
            ["geometry::geom3d", "三维数学", "4×4 矩阵、法线逆转置、LookAt、投影"],
            ["model::mesh", "模型与属性", "OBJ v/vt/vn、负索引、法线/UV 补全、球体"],
            ["src-tauri", "桌面命令层", "Channel、保存对话框、窗口状态"],
            ["src/ui", "Vue 界面", "七页面板、store、键盘、CSS 变量"],
        ],
        [3.2, 3.4, 8.0],
    )
    report.align_left_cells(module_table)

    body(
        "依赖方向可以概括为 src/ui → src-tauri → core → scene → render/geometry/model："
        "Vue 只负责命令与显示，src-tauri 只做 IPC，core 持有唯一状态，render 把几何数据变成"
        "像素，geometry 与 model 不反向依赖任何渲染代码。draw_mesh 的输入是 Mesh、MVP 矩阵、"
        "视口偏移和 DrawOptions，输出是 DrawStats；它不知道当前是第4页还是第5页，也不关心"
        "窗口如何创建。这样同一套光栅化器可以被模型页、光照页和纹理页复用。"
    )
    body(
        "几个核心数据结构承担了模块之间的契约：Canvas 是行优先的 u32 像素缓冲，负责逻辑坐标"
        "到物理像素的缩放；Mesh 把顶点、法线、UV 和三角形索引分开存放，保证光栅化阶段可以"
        "按索引取属性；DrawOptions 集中描述背面剔除、深度测试、绘制顺序、光照、材质和相机；"
        "DrawStats 记录裁剪后提交的三角形数与剔除数，便于测试和调试。"
    )
    body(
        "构建期资源使用 include_str! 与 include_bytes! 嵌入：Blender OBJ 与六张 PBR PNG "
        "不依赖运行目录。测试按模块内联编写，覆盖纯几何、光栅化、着色、光追和 PNG 写盘；"
        "报告生成脚本再通过 Word COM 更新目录、嵌入 SVG 流程图并导出 PDF。"
    )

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
    body(
        "Bresenham 的关键是只用整数加减。设 dx、dy 分别为水平和垂直方向的距离，误差项"
        "err = dx + dy（dy 取负），每步比较 2·err 与 dy、dx：越过阈值就沿副轴前进并修正误差。"
        "由于没有除法，长直线的每一步代价恒定，而且不会像 DDA 那样累积浮点误差。"
    )
    body(
        "中点圆的决策变量从 p = 1 − r 开始，每轮比较圆弧中点在圆内还是圆外：若 p < 0，"
        "中点在圆内，只向右走；否则同时向右上走并更新 p。算出 (x,y) 后，利用八向对称一次写入"
        "八个对称点。半径特别大时，中点循环的迭代次数会超过画布像素数，程序改用逐像素距离"
        "判定，保证最坏情况仍有界。"
    )
    body(
        "三角形的边函数是两个二维向量叉积，几何上等于有符号面积。三个边函数同时非负或"
        "同时非正时，点在三角形内部；边函数除以总面积就是重心坐标，后续可插值深度和"
        "属性。第1页的 Canvas::triangle 包含边界像素；三维光栅化器再使用 top-left 规则，"
        "让共享边只归一个三角形，避免重复写入或漏像素。"
    )
    body(
        "二维矩阵使用齐次坐标 [x,y,1]^T，平移放在第三列。复合顺序固定为 T·R·H·M·S，"
        "其中 H 是错切、M 是镜像；about(p) 再在左右各乘一次平移，形成 T(p)·M·T(−p)。"
        "单元测试把任意中心变换后的中心点代回矩阵，确认它只发生了用户平移，验证共轭结构"
        "没有写反。"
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
    body(
        "编码裁剪用四位区域码表示端点在左、右、上、下哪一侧。两端码按位与非零，说明线段"
        "完全在窗口同一侧，直接拒绝；按位或为零，说明两端都在窗口内，直接接受。否则取一个"
        "外侧端点，按边界求交点参数 t，把端点替换成交点再重新编码。实现设置 32 次迭代上限，"
        "只是对异常浮点值的保护，正常输入几步内就会收敛。"
    )
    body(
        "参数裁剪把边界写成 p·t ≤ q：左边界 p=−dx、q=x0−xmin，右边界 p=dx、q=xmax−x0，"
        "上下边界同理。p<0 时交点从外进入，更新下界 t0；p>0 时交点从内离开，更新上界 t1；"
        "p=0 且 q<0 表示线段平行于该边界且在外侧。最终只在 [t0,t1] 与 [0,1] 的交集内取点，"
        "因此不会产生窗口外的端点。"
    )
    body(
        "两种算法共享 Rect 规范化与非有限值检查，并在测试中比较同一组随机线段的输出。"
        "测试还覆盖反向矩形、相切、零长度线段和完全在外的情况，确保两种实现不会一边接受、"
        "一边拒绝，也不会因浮点舍入产生不同的可见区间。"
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
    body(
        "三维变换使用 4×4 齐次矩阵，模型矩阵由缩放、镜像、错切、旋转和绕任意中心组合而成。"
        "缩放可以是三个轴不同的倍率；镜像可以同时开启多个坐标面，行列式符号由镜像个数决定。"
        "模型矩阵只负责把顶点送入世界空间，观察矩阵再把世界空间转到相机空间，两者不能"
        "交换顺序：相机位置是相对于世界的，先观察再建模会得到错误的中心。"
    )
    body(
        "投影矩阵把视锥或轴对齐盒映射到 NDC。透视矩阵的 w 分量等于 −z_view，透视除法后"
        "远处顶点自然收缩；正交矩阵保持 w=1，不产生近大远小。第4页 用同一个透视矩阵配合不同"
        "相机位置得到一点、两点、三点透视：相机在 z 轴上时只有 z 方向边汇聚；相机在 y=0"
        "平面时竖直边保持平行；相机抬高后三个方向都产生灭点。"
    )
    body(
        "背面剔除在 NDC 中计算有符号面积，屏幕空间再检查退化面积。镜像会翻转绕序，所以"
        "DrawOptions 的 flip_winding 取镜像个数的奇偶。Z 缓冲保存 NDC 深度，深度测试关闭时"
        "按三角形提交顺序覆盖，正好可以对比画家算法的错误遮挡。法线不直接用模型矩阵变换，"
        "而是乘左上 3×3 的逆转置，保证非均匀缩放和错切后仍与表面垂直。"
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
        "第4页的图片纹理则把 Blender 导出的 UV 直接映射到 512×512 基色 PNG 上，按 UV 做双线性采样；"
        "法线 PNG 用同一 UV 采样后，按光栅化器求出的 TBN 把法线扰动到切线空间；"
        "AO PNG 只乘到环境项与漫反射项，不压暗高光；粗糙度 PNG 控制高光指数，"
        "金属度 PNG 在金属 F0 与 4% 介电 F0 之间插值；金属材质的漫反射按 (1−metallic) 衰减。"
        "自发光 PNG 的 RGB 值直接加到最终颜色，不参与光照。"
        "环境纹理按反射方向采样程序化天空，并叠加太阳亮斑。OBJ 文件提供 vt/vn 时按文件值"
        "拆分顶点，缺少属性时用法线平均与包围盒投影补全。"
    )
    body(
        "光照函数先求视线 V 与半程向量 H，再计算 N·L 和 N·H。环境项为材质基色乘 0.16，"
        "漫反射项按方向光颜色逐通道相乘，高光项使用 powf(shininess) 控制衰减宽度。"
        "当法线与视线夹角超过 90° 时，程序把法线翻向观察者，避免背面出现纯黑或负光照；"
        "这不会改变几何法线，只影响着色时的朝向。"
    )
    body(
        "三种着色频率的差异来自采样位置：Flat 在三角形重心求一次颜色，Gouraud 在三个顶点"
        "各求一次再插值，Phong 把法线、世界坐标与 UV 插值到每个像素后再求一次。由于插值"
        "使用透视校正，球体边缘的高光不会因为屏幕空间线性插值而漂移。纹理页则把材质基色、"
        "法线扰动和环境反射分开，便于观察每种纹理实际改变了哪一项。"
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
        "整页渲染结果缓存在 App 中，面板的“重新渲染”按钮才触发重算。"
    )
    body(
        "光线与球体求交时，把 P(t)=O+tD 代入球方程并整理为 t²+2bt+c=0。因为 D 是单位向量，"
        "二次项系数为 1，判别式为 b²−c；先取较小的根，若它落在 epsilon 之前则取较大的根。"
        "阴影射线以交点为起点，沿指向光源的方向前进，t 上限设为光源距离减 epsilon；只要"
        "在区间内找到交点，就判定该点被遮挡。"
    )
    body(
        "反射项按能量守恒混合：color = color·(1−reflectivity) + bounce·reflectivity。递归"
        "深度到 MAX_DEPTH 后不再发射反射射线，避免镜面球体之间无限反弹。子采样使用规则"
        "网格而不是随机抖动，因此渲染是确定性的；2×2 采样把每个像素的四条主光线结果取平均，"
        "在球体轮廓和棋盘边缘上能看到明显的平滑效果。"
    )
    body(
        "性能上，主光线、阴影射线和反射射线分别计数；在本机 1005×717、2×2 超采样、三次"
        "反射全部开启时约 937 万条光线、release 实测约 429.6 ms。窗口只在 第7页首次进入或参数变化时"
        "重算，其他页面不受光追开销影响。"
    )

    heading("2.7 Tauri + Vue 界面与前后端边界", 2)
    body(
        "桌面外壳使用 Tauri 2[10]，界面使用 Vue 3 + TypeScript + Vite。页签、参数滑杆、开关、"
        "状态徽标与快捷键提示全部由 Vue 组件渲染；Rust 只渲染左侧视口。界面颜色、间距和"
        "圆角集中在 CSS 变量，页面标题与说明集中在 config/pages.ts，避免在模板里散落样式值。"
    )
    body(
        "Vue 不实现任何图形算法，也不调用 Canvas 2D 的直线、圆或三角形接口。它只通过 "
        "snapshot 读取只读状态，通过 dispatch / dispatch_and_render 发送 Command；"
        "Viewport 收到 Rust 的 RGBA 原始字节后仅执行 putImageData。这样老师检查算法归属时，"
        "可以直接确认几何、裁剪、光栅化、光照、纹理与光追都在 Rust 侧。"
    )
    body(
        "Rust 侧 CoreSession 是唯一状态源，保存页面、投影、二维/三维变换、消隐开关、"
        "裁剪算法和光追缓存。渲染命令在 spawn_blocking 中执行，避免阻塞 Tauri 主线程；"
        "帧头为 16 字节小端（GLF2、宽、高、格式、页面、保留、frame_id），后接 RGBA8。"
        "前端用 frame_id 丢弃过期帧，保证快速操作时旧帧不会覆盖新帧。"
    )
    body(
        "保存 PNG 时，Vue 只负责打开系统保存对话框，路径交给 Rust 的 save_png 命令；"
        "Rust 按当前页面重新渲染并调用 Canvas::save_png 写出 1005×726（光追页 1005×717）"
        "的 RGB PNG。这样保存结果来自算法本身，而不是浏览器把显示画布截屏。"
    )
    body(
        "默认窗口为 1440×960 逻辑像素，普通页视口 1005×726，光追页视口 1005×717；"
        "在本机 125% DPI 下，真实界面截图输出为 1800×1200。七页截图由运行中的 WebView2 "
        "CDP 捕获，原生 PrintWindow 在高 DPI 下会裁掉右侧面板，因此只作为失败兜底记录。"
    )

    # =========================== 3 问题及解决 =================================

    heading("3 程序设计所遇问题及解决", 1)
    heading("3.1 镜像后背面剔除把正面全部剔除", 2)
    body(
        "问题：三维页加入镜像变换后，开启背面剔除时模型整个消失。原因是镜像矩阵行列式为负，"
        "顶点绕序被翻转，按 NDC 逆时针判定的“正面”变成了实际背面。"
    )
    body(
        "解决：在 DrawOptions 中增加 flip_winding，镜像个数为奇数时把有符号面积取反再判断；"
        "同时保留原始法线方向，光照仍按模型表面定义计算。新增 mirrored_front_face_remains_"
        "visible_when_culling_is_enabled 单元测试，覆盖镜像与剔除同时开启的情况。"
    )
    body(
        "后续加入三轴独立镜像后，这个开关改为按镜像个数的奇偶计算：1 个或 3 个镜像翻转绕序，"
        "2 个镜像等价于一次旋转，不翻转。新增的逐轴测试同时检查矩阵结果与奇偶函数，避免以后"
        "增加镜像轴时再次把模型整块剔除。"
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
    body(
        "测试不只看投影矩阵本身，而是让 App 完成完整渲染后逐像素比较四张画布；如果某个投影"
        "仍复用上一页的姿态，或 reset_model_pose 漏掉缩放/镜像，比较就会失败。最终输出中"
        "一点透视保留正方形正面，两点透视能看到左右两个侧面，三点透视还能看到顶面，正交"
        "投影保持所有平行线平行。"
    )
    heading("3.3 OBJ 每帧重复读取", 2)
    body(
        "问题：早期实现每帧调用 Mesh::from_obj 读取模型，窗口帧率被文件解析拖慢，且与"
        "“离线单文件程序”的目标不符。"
    )
    body(
        "解决：用 include_str! 在编译期嵌入 Blender OBJ，启动时只解析一次并 normalized；"
        "运行时不再访问文件系统。模型改为按顶点索引绘制，三角形顺序保持不变。"
    )
    body(
        "现在的启动路径只解析一次内嵌 OBJ，PBR 贴图也通过 include_bytes! 编译进二进制；"
        "即使把 exe 复制到没有 assets 目录的位置，七页仍能正常显示。归一化时以包围盒中心"
        "为原点、最长轴为直径，避免模型因原始尺度不同而超出投影视锥。"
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
    body(
        "专门的 adjacent_triangles_have_order_independent_shared_edges 测试把两个共享边的"
        "三角形分别按正序和反序绘制，再逐像素比较；结果没有重复写像素，也没有留下缝隙。"
        "这项测试在深度测试开启和关闭两种情况下都运行，因此既能发现填充规则错误，也能发现"
        "深度比较对边界像素的依赖。"
    )
    heading("3.5 原生窗口迁移到 Tauri 后的 DPI 与键盘冲突", 2)
    body(
        "问题一：旧版用 960×640 的 CPU 位图窗口自绘全部界面，在 125% 缩放的 Windows 上"
        "被系统整体放大，文字与线条发虚；问题二：旧版用 F1–F7 切页，而 Tauri/Vue 中浏览器"
        "功能键会与宿主窗口、输入框和系统快捷键冲突；问题三：原生 PrintWindow 在高 DPI 下"
        "只截到 WebView2 布局的左侧部分。"
    )
    body(
        "解决：桌面外壳改为 Tauri 2，Vue 负责页签、面板与文字，Rust 只输出固定 1005×726 "
        "视口；窗口默认 1440×960 逻辑像素，由 WebView2 按系统 DPI 缩放。切页改用数字键 1–7，"
        "投影改为 P 循环，光追改为 Shift+1/2，镜像改为 Shift+5/6/7；输入框聚焦时全局快捷键"
        "暂停，避免参数里的数字误切页面。"
    )
    body(
        "截图不再依赖 PrintWindow：运行中的 WebView2 通过 CDP 的 Page.captureScreenshot "
        "抓取真实页面，本机 125% DPI 下输出 1800×1200；--shot 仍输出 1005×726 的视口 PPM，"
        "专门用于算法回归。两者分工明确，报告截图与像素测试互不替代。"
    )
    heading("3.6 光线跟踪的阴影痤疮与性能", 2)
    body(
        "问题：阴影射线从交点直接出发时会立即与自身相交，球面出现细密条纹；把分辨率提高"
        "到 1005×717 并做 2×2 超采样后，单帧计算量又明显增加。"
    )
    body(
        "解决：阴影与反射射线的起点都沿法线偏移 1e-4，求交时忽略小于 epsilon 的根；"
        "渲染结果按页面缓存，只在首次进入或点击“重新渲染”时重算。最终 937 万条光线在"
        "release 下约 429.6 ms，窗口其余页面仍保持交互。"
    )
    body(
        "确定性测试用同一组参数渲染两次，要求像素数组完全相同；阴影/反射开关测试则分别关闭"
        "两种效果，确认画面发生变化。渲染统计记录主光线、阴影射线与反射射线的总数，便于"
        "把 937 万条光线的开销与画面质量对应起来，而不是只凭主观感受判断性能。"
    )

    # =========================== 4 组队信息 ===================================

    heading("4 组队信息与分工情况", 1)
    body(
        "本次课程考查为个人独立完成，无组队。程序、测试、截图与报告均由本人完成。"
    )
    body(
        "具体工作可以分成四块：一是需求梳理，把任务书的 14 项要求映射到 1–7 七个页面；"
        "二是核心算法，包括二维/三维矩阵、两种直线裁剪、齐次裁剪、透视校正、背面剔除、"
        "Z 缓冲、三种着色、三种程序化纹理与第4页的 PBR/自发光贴图；三是工程实现，包括 Rust "
        "核心包拆分、Tauri 2 + Vue 3 界面、RGBA 帧通道、PNG 保存与 --shot 视口回归；"
        "四是验证与文档，包括 66 项 Rust 测试、7 项前端测试、clippy/fmt、报告排版、"
        "draw.io 流程图与参考文献核验。"
    )
    body(
        "开发工具链为 Rust stable、Tauri 2.13、Vue 3.5、Vite 8、pnpm 12、uv 管理的 Python "
        "环境、Pillow、python-docx、pywin32 与 draw.io。Python 只用于报告和图表，不参与程序"
        "运行；安装包由 Tauri 构建，运行时需要 WebView2。"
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
        "这些测试比逐张看图更容易定位回归。为了不引入额外的数学库，我也没有使用现成的矩阵库，而是自己"
        "实现矩阵、法线与求交，虽然多写了代码，但对每一步的数值行为更清楚。"
    )
    body(
        "对课程的建议是：可以在课堂上增加一次“从顶点到像素”的管线调试演示，展示一个三角形"
        "在裁剪、透视除法与深度测试中的中间结果；这样能更直观地解释为什么属性要在齐次空间"
        "插值、为什么深度要按屏幕空间重心坐标计算。后续如果继续完善，我计划加入软阴影、"
        "折射、更完整的材质系统与更严格的性能基准。"
    )
    body(
        "另一个收获是“先写可验证的不变量，再调画面”。例如共享边不重复、镜像后正面仍可见、"
        "透视校正后纹理不拉伸、同一参数渲染结果确定。这些断言让问题从“看起来不对”变成"
        "可以定位的数值或像素差异，也让我更愿意在改动前先写测试。"
    )
    body(
        "当前实现仍有清楚的边界：只支持三角化或平面凸多边形的 OBJ，没有 MTL 材质系统；第4页 已有基色、法线、AO、粗糙度、金属度与自发光纹理，但尚未支持多材质；"
        "光追使用硬阴影与固定递归深度，没有软阴影、折射和景深；光栅页没有抗锯齿。这些不是"
        "任务书的硬性要求，但都是后续可以继续深入的方向。"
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
        "Tauri Contributors. Tauri 2 Documentation[EB/OL]. https://tauri.app/.",
    ]
    for index, ref in enumerate(references, start=1):
        report.add_reference(index, ref)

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

    heading("A.4 基本图元与直线裁剪", 2)
    body(
        "以下代码位于 src/render/canvas.rs。直线部分只使用整数误差项，先由画布裁剪保证端点"
        "在视口内；圆部分利用八向对称，只枚举一个八分圆。"
    )
    code_block(
        [
            "let dx = (x1 - x0).abs();",
            "let sx = if x0 < x1 { 1 } else { -1 };",
            "let dy = -(y1 - y0).abs();",
            "let sy = if y0 < y1 { 1 } else { -1 };",
            "let mut err = dx + dy;",
            "loop {",
            "    self.put(x0, y0, color);",
            "    if x0 == x1 && y0 == y1 { break; }",
            "    let e2 = 2 * err;",
            "    if e2 >= dy { err += dy; x0 += sx; }",
            "    if e2 <= dx { err += dx; y0 += sy; }",
            "}",
            "let mut x = r;",
            "let mut y = 0;",
            "let mut err = 1 - r;",
            "while x >= y {",
            "    self.put(cx + x, cy + y, color);",
            "    self.put(cx - x, cy + y, color);",
            "    self.put(cx + x, cy - y, color);",
            "    self.put(cx - x, cy - y, color);",
            "    self.put(cx + y, cy + x, color);",
            "    self.put(cx - y, cy + x, color);",
            "    self.put(cx + y, cy - x, color);",
            "    self.put(cx - y, cy - x, color);",
            "    y += 1;",
            "    if err < 0 {",
            "        err += 2 * y + 1;",
            "    } else {",
            "        x -= 1;",
            "        err += 2 * (y - x) + 1;",
            "    }",
            "}",
        ]
    )
    body(
        "三角形填充使用边函数。对屏幕点 q，三个有符号面积同号时点在三角形内；"
        "有符号面积同时给出重心坐标，可用于插值深度与属性。"
    )
    code_block(
        [
            "let area = edge(p[0], p[1], p[2]);",
            "if area == 0 { return; }",
            "for y in y0..=y1 {",
            "    let row = y as usize * self.width;",
            "    for x in x0..=x1 {",
            "        let q = [x as i128, y as i128];",
            "        let e0 = edge(p[1], p[2], q);",
            "        let e1 = edge(p[2], p[0], q);",
            "        let e2 = edge(p[0], p[1], q);",
            "        let inside = if area > 0 {",
            "            e0 >= 0 && e1 >= 0 && e2 >= 0",
            "        } else {",
            "            e0 <= 0 && e1 <= 0 && e2 <= 0",
            "        };",
            "        if inside {",
            "            self.pixels[row + x as usize] = color;",
            "        }",
            "    }",
            "}",
            "fn edge(a: [i128; 2], b: [i128; 2], p: [i128; 2]) -> i128 {",
            "    (b[0] - a[0]) * (p[1] - a[1])",
            "        - (b[1] - a[1]) * (p[0] - a[0])",
            "}",
        ]
    )
    body(
        "直线裁剪使用 Liang–Barsky 参数区间。每条边界给出 p·t≤q：p<0 收紧下界 t0，"
        "p>0 收紧上界 t1；p=0 且 q<0 直接拒绝。最终取 [t0,t1] 与 [0,1] 的交集。"
    )
    code_block(
        [
            "for (p, q) in [",
            "    (-dx, x0 - xmin),",
            "    (dx, xmax - x0),",
            "    (-dy, y0 - ymin),",
            "    (dy, ymax - y0),",
            "] {",
            "    if p == 0.0 {",
            "        if q < 0.0 { return None; }",
            "    } else {",
            "        let r = q / p;",
            "        if r.is_nan() { return None; }",
            "        if p < 0.0 {",
            "            if r > t1 { return None; }",
            "            if r > t0 { t0 = r; }",
            "        } else {",
            "            if r < t0 { return None; }",
            "            if r < t1 { t1 = r; }",
            "        }",
            "    }",
            "}",
        ]
    )
    heading("A.5 二维共轭与三维复合变换", 2)
    body(
        "以下代码分别来自 src/geometry/geom2d.rs 与 src/ui/app.rs。二维 about 用平移把中心"
        "移到原点；三维 transform_3d 先组合三轴镜像、缩放、错切与旋转，再套用同一个共轭结构。"
    )
    code_block(
        [
            "pub fn about(self, pivot: [f64; 2]) -> Self {",
            "    Self::translation(pivot[0], pivot[1])",
            "        * self",
            "        * Self::translation(-pivot[0], -pivot[1])",
            "}",
            "let mut mirror = Mat4::IDENTITY;",
            "for (axis, enabled) in self.mirror3.iter().enumerate() {",
            "    if *enabled {",
            "        mirror = mirror * Mat4::reflect(axis);",
            "    }",
            "}",
            "let operation = Mat4::rotation(2, self.rotation3[2])",
            "    * Mat4::rotation(1, self.rotation3[1])",
            "    * Mat4::rotation(0, self.rotation3[0])",
            "    * Mat4::shear(0, self.shear3)",
            "    * Mat4::scale(self.scale3)",
            "    * mirror;",
            "Mat4::translation(self.translation3)",
            "    * operation.about(self.pivot3)",
        ]
    )
    heading("A.6 Blinn–Phong 光照", 2)
    body(
        "以下代码位于 src/render/shade.rs。它与正文式(2-3)对应：diffuse 是 N·L，halfway 是"
        "L 与 V 的半程向量，highlight 是 (N·H)^n 乘以镜面系数。"
    )
    code_block(
        [
            "let diffuse = dot(normal, to_light).max(0.0);",
            "let halfway = normalize_or(",
            "    [",
            "        to_light[0] + view[0],",
            "        to_light[1] + view[1],",
            "        to_light[2] + view[2],",
            "    ],",
            "    view,",
            ");",
            "let highlight = if diffuse > 0.0 {",
            "    material.specular",
            "        * dot(normal, halfway)",
            "            .max(0.0)",
            "            .powf(material.shininess)",
            "} else {",
            "    0.0",
            "};",
            "let mut color = std::array::from_fn(|channel| {",
            "    base[channel]",
            "        * (light.ambient + diffuse * light.color[channel])",
            "        + highlight * light.color[channel]",
            "});",
        ]
    )
    report.code_blocks.assert_consumed()
