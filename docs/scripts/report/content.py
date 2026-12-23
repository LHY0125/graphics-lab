"""新版九章报告正文内容。"""

from __future__ import annotations

import re
import textwrap
from pathlib import Path

from .builder import ROOT, ReportBuilder
from .facts import AI_DECLARATION_READY, AUTHOR, STUDENT_ID
from .omml import mfrac, mmatrix, mr, msqrt, msub, msum, msup


def _excerpt(relative: str, start: str, end: str, after: int = 0) -> list[str]:
    lines = (ROOT / relative).read_text(encoding="utf-8").splitlines()
    start_index = next((i for i, line in enumerate(lines) if start in line), None)
    if start_index is None:
        raise ValueError(f"找不到代码起点 {start!r}: {relative}")
    end_index = next(
        (i for i in range(start_index, len(lines)) if end in lines[i]),
        None,
    )
    if end_index is None:
        raise ValueError(f"找不到代码终点 {end!r}: {relative}")
    chunk = lines[start_index:end_index + after + 1]
    return textwrap.dedent("\n".join(chunk)).splitlines()


def _join_snippets(*snippets: list[str]) -> list[str]:
    lines: list[str] = []
    for index, snippet in enumerate(snippets):
        if index:
            lines.append("// ...")
        lines.extend(snippet)
    return lines


def build_content(report: ReportBuilder) -> None:
    facts = report.facts
    stats = facts["code_stats"]
    groups = stats["groups"]
    rust = groups["rust"]
    frontend = groups["frontend"]
    total = groups["total"]
    problem_times = facts["problem_times"]

    # =========================== 一、需求分析与总体设计 ===========================

    report.heading("一、需求分析与总体设计", 1)
    report.heading("1.1 任务目标与功能清单", 2)
    report.body(
        "本作品是《计算机图形学》课程任务书第（1）类“小型图形绘制程序”的自编实现[1]，"
        "作品类别为VI类。程序运行于Windows 10/11桌面环境，使用Rust自编CPU算法完成"
        "基本图元、二维/三维变换、直线裁剪、三维模型读取、观察与投影、消隐、光照、"
        "纹理、光线跟踪与阴影；Tauri 2负责窗口与进程通信，Vue 3 + TypeScript负责"
        "页签、参数面板、状态显示与快捷键提示。程序不使用OpenGL、WebGL/WebGPU、"
        "图形API、游戏引擎或GPU渲染管线。"
    )
    report.body(
        "程序以七个任务页面组织任务书14项要求：第1页图元光栅化，第2页二维变换，"
        "第3页直线裁剪，第4页三维模型与消隐，第5页光照与着色，第6页纹理映射，"
        "第7页光线跟踪与阴影。另设第8页图形真实感串联：同一花瓶模型按线框、Phong着色、"
        "PBR纹理和地面投影阴影四阶段并列展示。八页均可通过页签或"
        "数字键1—8切换；第2、3、4页可在右侧面板调整参数，第7页可切换Whitted/路径追踪，"
        "并调整阴影、反射、透明折射、软阴影与采样参数，参数变化后由Rust重新渲染；"
        "第1、5、6页和第8页为展示页。功能清单见表1-1，"
        "证据编号指向第二章运行结果图、第三章关键代码或正文算法说明。"
    )
    report.add_table(
        "表1-1 任务目标与功能清单",
        ["序号", "功能点", "对应课程知识点", "实现方式\n（OpenGL/自编/第三方）", "完成情况", "证据编号\n（图/表/代码）"],
        [
            ["1", "基本图元光栅化（直线、圆、三角形）", "直线、圆与填充图元的光栅化", "自编（Rust CPU）", "已完成", "图2-1、代码1、代码3"],
            ["2", "二维几何基本变换（平移、缩放、旋转、对称、错切）", "二维齐次矩阵与基本变换", "自编（Rust CPU）", "已完成", "图2-2、代码2、3.1节"],
            ["3", "二维几何复合变换（相对任意点的旋转、缩放）", "二维复合变换与共轭", "自编（Rust CPU）", "已完成", "图2-2、代码2、3.1节"],
            ["4", "三维几何基本变换（平移、缩放、旋转、对称、错切）", "三维齐次矩阵与基本变换", "自编（Rust CPU）", "已完成", "图2-4、代码2、3.3节"],
            ["5", "三维几何复合变换（相对任意点的旋转、缩放）", "三维复合变换与共轭", "自编（Rust CPU）", "已完成", "图2-4、代码2、3.3节"],
            ["6", "直线裁剪（编码裁剪、梁友栋裁剪）", "Cohen–Sutherland / Liang–Barsky", "自编（Rust CPU）", "已完成", "图2-3、代码3、3.2节"],
            ["7", "3D模型读取与显示", "OBJ网格读取、属性补全与显示", "自编（Rust CPU）", "已完成", "图2-4、代码6"],
            ["8", "观察变换", "LookAt观察矩阵与相机坐标", "自编（Rust CPU）", "已完成", "图2-4、代码4、3.3节"],
            ["9", "投影变换：正投影、透视投影（一点、两点、三点）", "投影矩阵与相机预设", "自编（Rust CPU）", "已完成", "图2-4、代码4、3.3节"],
            ["10", "消隐（背面剔除法、Z缓存消隐）", "背面剔除、Z缓冲与top-left规则", "自编（Rust CPU）", "已完成", "图2-4、代码5、3.3节"],
            ["11", "光照（均匀着色、平滑着色、Phong着色）", "Flat / Gouraud / Phong着色", "自编（Rust CPU）", "已完成", "图2-5、代码7、式(3-9)"],
            ["12", "纹理映射（颜色纹理、几何纹理、环境纹理）", "程序化纹理与PNG纹理采样", "自编（Rust CPU）", "已完成", "图2-6、图2-4、代码6、代码7"],
            ["13", "光线跟踪", "球/平面求交、递归反射与路径追踪", "自编（Rust CPU）", "已完成", "图2-7、代码8"],
            ["14", "阴影", "硬/软阴影、区域光采样与透明衰减", "自编（Rust CPU）", "已完成", "图2-7、代码8"],
            ["15", "图形真实感串联", "同一模型四阶段：线框、光照、纹理、阴影", "自编（Rust CPU）", "已完成", "图2-8、表2-1"],
        ],
        [0.9, 3.0, 3.2, 3.5, 2.0, 3.4],
        center_columns={0, 3, 4, 5},
    )

    report.heading("1.2 总体结构与开发环境", 2)
    report.body(
        "程序按“Vue界面—Tauri命令—CoreSession—scene/render”分层。Vue负责页签、"
        "右侧面板、快捷键提示、帧显示，并通过dialog插件打开系统文件对话框；Tauri提供snapshot、dispatch、dispatch_and_render、"
        "save_png命令；CoreSession保存唯一的App状态并调用scene::render_viewport；"
        "scene组合Canvas、光栅化管线、光照、纹理与光线跟踪；Rust把RGBA原始字节经"
        "Channel发回Vue，Vue只用canvas.putImageData显示。总体数据流如图1-1所示。"
    )
    report.figure("report/fig2_1_architecture.drawio.svg", "图1-1 程序总体架构图", 15.0)
    report.body(
        "三维光栅化管线如图1-2所示：模型顶点先乘模型、观察与投影矩阵进入齐次裁剪空间，"
        "经过六个裁剪平面后用透视除法映射到屏幕；随后执行背面剔除、重心坐标插值、"
        "透视校正、Z缓冲测试、光照/纹理求值和帧缓冲写入。裁剪时世界坐标、法线与UV"
        "随齐次坐标一起插值，保证被近平面切开的三角形仍携带正确属性。"
    )
    report.figure("report/fig2_2_pipeline.drawio.svg", "图1-2 三维光栅化管线流程图", 14.5)
    report.body(
        "Rust核心库graphics-lab-core不依赖窗口或前端，负责全部图形算法与状态；"
        "src-tauri只做命令、锁、线程调度、插件注册与Rust侧PNG写盘；src/ui负责面板交互、"
        "发送Command、显示Snapshot与RGBA帧，并调用系统打开/保存对话框，不实现任何矩阵、"
        "裁剪、光栅化或光追逻辑。各模块职责见表1-2。"
    )
    report.add_table(
        "表1-2 程序模块划分",
        ["模块", "主要职责", "关键文件或内容"],
        [
            ["Rust核心库（src/src-core）", "保存唯一状态；实现几何、场景、光栅化、着色、纹理、光追和离线回归", "app.rs、config.rs、core/、geometry/、model/、render/、scene/、bin/shot.rs"],
            ["Tauri桌面外壳（src/src-tauri）", "提供命令入口、后台渲染线程、RGBA帧Channel、dialog插件注册、Rust侧PNG写盘和图标资源", "src/lib.rs、src/main.rs、tauri.conf.json、build.rs"],
            ["Vue 3界面（src/ui）", "渲染页签、参数滑杆、开关、状态栏与快捷键，显示Rust帧缓冲并调用系统打开/保存对话框", "App.vue、components/、pages/、stores/scene.ts、lib/backend.ts、lib/keyboard.ts、styles/"],
            ["Blender资源脚本（assets）", "原有第4页科技箱体及第8页花瓶的OBJ、线框笼、PBR PNG贴图与导出脚本", "assets/blender/make_model.py、prepare_vase.py、blender_model.*、antique_vase*"],
        ],
        [3.8, 4.6, 7.6],
    )
    report.body(
        "操作系统与运行环境：Windows 10/11（x64），运行Tauri应用需要WebView2运行时；"
        "开发与验证机使用Windows 11，界面捕获为1800×1200像素，"
        "对应程序1440×960逻辑窗口。"
    )
    report.body(
        "编程语言与开发工具：Rust 1.100.1（stable-x86_64-pc-windows-gnu，Cargo 1.100.1）、"
        "Tauri 2.13.1、Node.js 24.24.0、pnpm 12.29.0（仓库与CI锁定，本机CLI为12.30.1）、"
        "Vue 3.5.47、TypeScript 5.9.3、Vite 8.4.3、Vitest 5.1.2；模型与贴图由Blender 5.3"
        "离线生成/处理；第8页原始花瓶为Poly Haven的Antique Ceramic Vase 01（CC0）。"
    )
    report.body(
        "第三方依赖：Rust侧直接依赖serde、png、tauri、tauri-plugin-dialog和构建依赖"
        "tauri-build；前端直接依赖vue、@tauri-apps/api、@tauri-apps/plugin-dialog，"
        "开发依赖TypeScript、Vite、Vitest、jsdom和@vitejs/plugin-vue等。图形算法由本人"
        "在AI辅助下编写、修改并审核，不使用第三方图形库；AI工具使用见7.1，第三方来源、"
        "版本、许可证和未修改源码的说明见7.2。"
    )
    report.body(
        "编译与运行步骤：在仓库根目录执行cargo test -p graphics-lab-core运行86项Rust"
        "单元测试，执行cargo clippy -p graphics-lab-core --all-targets -- -D warnings"
        "与cargo fmt --all --check做静态检查；进入src目录执行pnpm install安装前端依赖，"
        "执行pnpm --dir ui build构建前端资源；再回到仓库根目录执行cargo check -p "
        "graphics-lab-tauri检查桌面外壳；随后回到src目录执行pnpm tauri dev启动窗口，"
        "执行pnpm tauri build生成release可执行文件和NSIS安装包。Windows GNU工具链需要MSYS2/MinGW的"
        "windres在PATH中；由于仓库路径含中文，还需把CARGO_TARGET_DIR设为纯ASCII路径，"
        "例如用户目录下的graphics-lab-target。离线回归可在仓库根目录执行cargo run -p "
        "graphics-lab-core --bin graphics-lab-shot --release -- --shot --out-dir "
        "target/phase6-shot，生成八页视口PPM并执行python docs/qa/compare_shot.py --current "
        "target/phase6-shot --viewport与golden基线比较。"
    )
    report.body_with_link(
        "项目源码仓库：",
        "https://github.com/LHY0125/graphics-lab",
        "https://github.com/LHY0125/graphics-lab",
        "（GitHub），对应参考文献[2]，包含本项目源码、测试、CI配置和版本发布记录。",
    )
    report.body(
        "测试与验证概况：Rust核心库包含86项单元测试，覆盖矩阵复合、两种裁剪、"
        "图元边界、OBJ解析、法线补全、透视校正、镜像剔除、共享边、光照/纹理分支、"
        "光追求交、花瓶四阶段渲染、PNG写盘和确定性渲染；Vue侧包含8项Vitest测试，"
        "覆盖页面命令、PNG保存调用、旧帧丢弃、数字键1—8与变换快捷键、输入框聚焦保护。"
        "另用八页视口PPM做逐字节golden回归，报告中的八页截图来自最终Tauri+Vue界面。"
    )

    # =========================== 二、程序结果展示 ===========================

    report.heading("二、程序结果展示", 1)
    report.body(
        "本章按表1-1的功能清单展示最终程序的八页运行结果，逐项汇总于表2-1。截图均由"
        "运行中的Tauri 2 + Vue 3窗口通过WebView2 CDP捕获；其中第7页在光追扩展完成后重拍，"
        "其余页面在后续重构中保持默认渲染结果不变。"
        "每行分别给出对应功能、截图图名、运行条件、结果说明及验证方法，不以截图代替"
        "算法说明。"
    )
    result_rows = [
        {
            "function": "功能1 基本图元光栅化\n（直线、圆、三角形）",
            "image": "tauri/1-primitives.png",
            "caption": "图2-1 第1页图元光栅化",
            "note": "（Bresenham直线、中点圆、边函数三角形）",
            "explanation": (
                "运行条件：第1页默认参数。预期：直线按Bresenham整数误差步进，圆按八向对称生成，"
                "三角形按边函数填充并兼容两种绕序。实际：画面同时展示多条直线、圆与填充三角形。"
                "验证：单元测试覆盖全部八个卦限、圆对称、超大半径、反向线段与两种顶点绕序；"
                "第1页视口参与--shot与golden逐字节比较。"
            ),
        },
        {
            "function": "功能2、功能3 二维基本变换与复合变换",
            "image": "tauri/2-transforms.png",
            "caption": "图2-2 第2页二维变换",
            "note": "（绕任意中心的旋转、缩放、平移、镜像与错切）",
            "explanation": (
                "运行条件：第2页默认参数（旋转27.5°、变换中心(210,240)、平移(0,0)、"
                "缩放(1,1)、X←Y错切0.24、Y←X错切0、镜像关闭）。预期：变换结果符合3×3"
                "齐次矩阵复合，绕任意中心变换时中心点保持不动。实际：画面显示默认旋转与"
                "X←Y错切后的青色轮廓，灰色原始轮廓与变换中心、图形参考中心两个金色十字同时可见；平移、缩放、"
                "双向错切和镜像由面板操作及单元测试验证。验证：mat3_about_keeps_pivot_fixed"
                "等测试确认共轭结构；二维页面通过面板操作和确定性渲染验证。"
            ),
        },
        {
            "function": "功能6 直线裁剪\n（编码裁剪、梁友栋裁剪）",
            "image": "tauri/3-clipping.png",
            "caption": "图2-3 第3页直线裁剪对照",
            "note": "（Cohen–Sutherland与Liang–Barsky）",
            "explanation": (
                "运行条件：第3页默认参数，可在面板切换裁剪算法。预期：两种算法对同一矩形"
                "产生一致的可见线段，窗口外部分被正确裁剪或拒绝。实际：浅色裁剪窗口（上边与"
                "金色水平线段重合）、窗口内外线段与右侧面板的算法选中状态同屏显示。验证："
                "测试覆盖反向矩形、边界相切、零长度、非有限输入，并随机比较两种裁剪器输出一致。"
            ),
        },
        {
            "function": "功能4、5、7、8、9、10 三维变换、模型、观察、投影与消隐",
            "image": "tauri/4-model.png",
            "caption": "图2-4 第4页三维模型与消隐",
            "note": "（Blender OBJ、四种投影、背面剔除与Z缓冲）",
            "explanation": (
                "运行条件：第4页默认一点透视，可在面板切换一点/两点/三点/正交投影、三维"
                "变换、背面剔除、Z缓冲、反向绘制与OBJ加载。预期：模型显示完整、四种投影可"
                "区分、镜像后正面仍可见。实际：截图为默认状态下内嵌Blender科技箱体模型及基色、"
                "法线、AO、粗糙度、金属度、自发光贴图结果；截图未逐一展示四种投影或镜像消隐"
                "效果，这些分支由Rust单元测试覆盖。验证：模型解析、投影预设、镜像绕序、共享边"
                "与深度测试均有Rust单元测试；第4页视口参与golden回归。"
            ),
        },
        {
            "function": "功能11 光照\n（Flat、Gouraud、Phong）",
            "image": "tauri/5-lighting.png",
            "caption": "图2-5 第5页光照与着色",
            "note": "（同一球体的Flat/Gouraud/Phong对照）",
            "explanation": (
                "运行条件：第5页同时显示三个球体的Flat、Gouraud、Phong着色。预期：Flat呈"
                "面片颜色，Gouraud在顶点着色后插值，Phong逐像素插值法线并计算高光。"
                "实际：三个球体亮度过渡与高光集中程度明显不同。验证：shading_modes_"
                "produce_distinct_lighting测试逐像素区分三种模式；光照采用Blinn–Phong半程"
                "向量实现，见式(3-9)。"
            ),
        },
        {
            "function": "功能12 纹理\n（颜色、几何、环境）",
            "image": "tauri/6-textures.png",
            "caption": "图2-6 第6页纹理映射",
            "note": "（颜色棋盘、正弦凹凸、环境反射）",
            "explanation": (
                "运行条件：第6页展示颜色棋盘纹理、正弦高度场凹凸纹理和环境反射纹理三个球体。"
                "预期：三者分别改变基色、法线和反射颜色。实际：左中右球体可见棋盘格、"
                "波纹状凹凸高光与环境天空亮斑。验证：texture_modes_produce_distinct_surfaces"
                "以及纹理采样、法线扰动、环境反射单元测试通过。第4页模型还把基色、法线、AO、"
                "粗糙度、金属度和自发光六张PNG贴图映射到Blender模型。"
            ),
        },
        {
            "function": "功能13、14 光线跟踪与阴影",
            "image": "tauri/7-raytrace.png",
            "caption": "图2-7 第7页光线跟踪与阴影",
            "note": "（Whitted/路径追踪、硬/软阴影、透明折射与反射）",
            "explanation": (
                "运行条件：第7页默认仍为Whitted + 硬阴影 + 递归反射基线；面板可切换Whitted/"
                "路径追踪，开启透明折射与软阴影（软阴影需将阴影采样数调到大于1），并调整IOR、"
                "透射率、光源半径、阴影采样、路径反弹和每轴1—4采样数，参数变化后清空光追缓存"
                "重算。预期：默认画面中球体与棋盘地面遮挡并投射硬阴影、镜面球递归反射；开启扩展"
                "后出现玻璃折射，采样数大于1时出现面光源半影，路径追踪出现间接光。"
                "实际：视口以1005×717像素由Rust渲染，截图显示"
                "完整Tauri+Vue界面；“重新渲染”按钮发送空SetRay以清缓存重算。验证："
                "shadows_and_reflections_change_the_image、soft_shadow_changes_the_image、"
                "refraction_changes_the_scene_and_is_deterministic与路径追踪确定性测试通过；"
                "八页golden保持默认Whitted画面逐字节一致。"
            ),
        },
        {
            "function": "图形真实感串联",
            "image": "tauri/8-overview.png",
            "caption": "图2-8 第8页图形真实感串联",
            "note": "（同一花瓶：Model→Shading→Textures→Shadow）",
            "explanation": (
                "运行条件：第8页固定同一花瓶、同一相机、同一投影与光照。预期：四格分别"
                "显示线框、Phong灰模、PBR青花瓷贴图和地面投影硬阴影，模型取景与姿态一致。"
                "实际：四格均非空且阶段画面互异；线框按完整模型包围盒对齐，阴影由方向光"
                "地面投影生成。验证：overview_renders_four_nonblank_panels、"
                "overview_stages_are_visually_distinct与overview_render_is_deterministic"
                "通过；八页golden逐字节比较通过。"
            ),
        },
    ]
    report.add_result_table(
        "表2-1 程序运行结果展示",
        ["对应功能", "运行结果与图名", "结果说明及验证"],
        result_rows,
        [2.6, 6.4, 7.0],
        image_width_cm=5.8,
    )

    # =========================== 三、核心算法与程序实现 ===========================

    report.heading("三、核心算法与程序实现", 1)
    report.body(
        "本章按本人完成的核心算法与模块展开，每个模块依次说明算法原理、实现流程、"
        "关键代码、课程知识对应和正确性与性能验证。代码均摘录自当前src目录。"
    )

    # ----- 3.1
    report.heading("3.1 基本图元与二维几何变换", 2)
    report.lead_body(
        "算法原理。",
        "直线使用Bresenham整数误差算法：每一步只在主轴前进一格，比较误差项的两倍与"
        "主轴、副轴增量，决定副轴是否前进，因此不需要浮点除法[3]。圆采用中点圆算法，"
        "只计算一个八分圆，再按x/y互换与正负号映射到八个对称点；半径特别大时改用逐像素"
        "距离判定，避免中点循环迭代次数超过画布像素数。三角形采用边函数：对屏幕点P，"
        "三条有向边与P的叉积同号（或同为零）时P在三角形内，边函数由式(3-1)定义，"
        "叉积值与有向面积同时给出重心坐标[4]。二维变换使用3×3齐次矩阵，绕任意点p的变换"
        "通过共轭结构T(p)·M·T(−p)实现，中心点保持不动。",
    )
    report.formula(
        msub(mr("E"), mr("ab"))
        + mr("(")
        + mr("P")
        + mr(") = (")
        + msub(mr("x"), mr("b"))
        + mr(" − ")
        + msub(mr("x"), mr("a"))
        + mr(")(")
        + msub(mr("y"), mr("P"))
        + mr(" − ")
        + msub(mr("y"), mr("a"))
        + mr(") − (")
        + msub(mr("y"), mr("b"))
        + mr(" − ")
        + msub(mr("y"), mr("a"))
        + mr(")(")
        + msub(mr("x"), mr("P"))
        + mr(" − ")
        + msub(mr("x"), mr("a"))
        + mr(")"),
        "3-1",
    )
    report.body(
        "边函数值的比例给出重心权重；二维齐次点变换如式(3-2)所示，其中左上2×2块包含"
        "旋转、缩放、错切与镜像，第三列为平移。"
    )
    report.formula(
        mmatrix([[mr("x′")], [mr("y′")], [mr("1")]])
        + mr(" = ")
        + mmatrix(
            [
                [mr("a"), mr("c"), msub(mr("t"), mr("x"))],
                [mr("b"), mr("d"), msub(mr("t"), mr("y"))],
                [mr("0"), mr("0"), mr("1")],
            ]
        )
        + mr("·")
        + mmatrix([[mr("x")], [mr("y")], [mr("1")]]),
        "3-2",
    )
    report.lead_body(
        "实现流程。",
        "二维点先进入Canvas的逻辑/物理缩放换算；直线与圆在画布外时先做边界裁剪或"
        "外接矩形筛选，三角形先求包围盒再逐像素判断边函数符号。页面交互由Vue面板"
        "发送set2d、nudge2d、setMirror2d等Command，由CoreSession修改App状态并调用"
        "scene::render_viewport重新绘制。二维变换固定按“缩放→镜像→错切→旋转→绕中心→"
        "平移”的顺序组合矩阵。",
    )
    code1 = _join_snippets(
        _excerpt(
            "src/src-core/src/render/canvas.rs",
            "let dx = (x1 - x0).abs();",
            "y0 += sy;",
            after=2,
        ),
        _excerpt(
            "src/src-core/src/render/canvas.rs",
            "let mut x = r;",
            "err += 2 * (y - x) + 1;",
            after=2,
        ),
    )
    report.code("代码1 基本图元光栅化（src/src-core/src/render/canvas.rs）", code1)
    code3 = _join_snippets(
        _excerpt(
            "src/src-core/src/geometry/geom2d.rs",
            "pub fn about(self, pivot: [f64; 2]) -> Self {",
            "* Self::translation(-pivot[0], -pivot[1])",
            after=1,
        ),
        _excerpt(
            "src/src-core/src/app.rs",
            "pub(crate) fn transform_3d(&self) -> Mat4 {",
            "Mat4::translation(self.translation3) * operation.about(self.pivot3)",
            after=1,
        ),
        _excerpt(
            "src/src-core/src/app.rs",
            "pub(crate) fn mirror_flips_winding(&self) -> bool {",
            "self.mirror3.iter().filter(|&&enabled| enabled).count() % 2 == 1",
            after=1,
        ),
    )
    report.code("代码2 二维共轭与三维复合变换（src/src-core/src/geometry/geom2d.rs、src/src-core/src/app.rs）", code3)
    report.lead_body(
        "课程知识对应。",
        "本模块对应任务书第1—5项：直线、圆、三角形光栅化，二维基本变换、二维复合变换、"
        "三维基本变换与三维复合变换；涉及齐次坐标、矩阵复合、绕任意点变换和镜像/错切。",
    )
    report.lead_body(
        "正确性与性能。",
        "canvas单元测试覆盖直线八个卦限、水平/垂直/对角/反向退化线段、圆八向对称、"
        "负半径、超大半径和两种三角形绕序；Mat3测试检查右乘复合顺序与about中心不动；"
        "App测试检查三维非均匀缩放与三轴独立镜像。直线和普通圆随长度/半径增长，"
        "三角形按外接矩形扫描，超大圆兜底最多遍历整幅画布且对超大输入设有边界保护。",
    )

    # ----- 3.2
    report.heading("3.2 直线裁剪", 2)
    report.lead_body(
        "算法原理。",
        "Cohen–Sutherland算法用四位区域码表示端点相对窗口左、右、上、下的位置：两端"
        "编码按位与非零时整条线段在同一窗外侧，直接拒绝；按位或为零时全部在窗口内，"
        "直接接受；否则选择窗外端点，求它与对应边界直线的交点并替换端点后重新编码[5]。"
        "Liang–Barsky算法把线段写成参数形式，并将四条边界整理为关于t的不等式，"
        "见式(3-3)，用参数区间[t_{0},t_{1}]收紧可见范围[6]。",
    )
    report.formula(
        mr("P(t) = ")
        + msub(mr("P"), mr("0"))
        + mr(" + t(")
        + msub(mr("P"), mr("1"))
        + mr(" − ")
        + msub(mr("P"), mr("0"))
        + mr("),    ")
        + msub(mr("p"), mr("i"))
        + mr("t ≤ ")
        + msub(mr("q"), mr("i"))
        + mr(",  i = 1, 2, 3, 4"),
        "3-3",
    )
    report.body("式中，P_{0}、P_{1}为线段端点，t∈[0,1]为参数；p_{i}、q_{i}由四条边界分别构造。")
    report.lead_body(
        "实现流程。",
        "Rect::new先规范化反向矩形并检查非有限坐标。编码裁剪最多迭代32次，每次选一个"
        "窗外端点，按代码判定顺序先处理上边界，再处理下边界和右边界，最后处理左边界，"
        "求与对应边界直线的交点并更新区域码；参数裁剪对每个(p,q)处理p=0且q<0的平行"
        "拒绝，p<0时更新下界t_{0}，p>0时更新上界t_{1}，最后取[t_{0},t_{1}]∩[0,1]并代回端点。"
        "第3页通过面板在两种算法之间切换，对同一组线段和同一裁剪矩形分别显示结果；"
        "两者一致性由单元测试中的随机线段比较验证。",
    )
    code2 = _join_snippets(
        _excerpt(
            "src/src-core/src/render/canvas.rs",
            "let points = points.map(|point| self.scaled_point(point));",
            "self.pixels[row + x as usize] = color;",
            after=4,
        ),
        _excerpt(
            "src/src-core/src/geometry/geom2d.rs",
            "for (p, q) in [",
            "t1 = r;",
            after=4,
        ),
    )
    report.code("代码3 边函数三角形与Liang–Barsky直线裁剪（canvas.rs、geom2d.rs）", code2)
    report.lead_body(
        "课程知识对应。",
        "本模块对应任务书第6项直线裁剪，以及二维图元填充边界；涉及区域编码、参数化"
        "不等式裁剪、边界退化与数值保护。",
    )
    report.lead_body(
        "正确性与性能。",
        "测试包括Cohen–Sutherland边界用例、Liang–Barsky边界用例、非有限输入拒绝、"
        "反向矩形和随机线段一致性比较；两种实现都在常数次循环内完成（编码循环上限32次），"
        "参数裁剪只需一轮四边界计算，不会随线段长度增加计算量。",
    )

    # ----- 3.3
    report.heading("3.3 三维观察、投影、齐次裁剪与消隐", 2)
    report.lead_body(
        "算法原理。",
        "观察变换由look_at构造：以eye−target归一化得到相机后方轴，以世界up与后方轴叉乘"
        "得到右轴，再叉乘得到相机上轴，最后把相机位置平移到原点。透视投影矩阵把视锥映射"
        "到NDC，w分量等于−z_{view}，透视除法使远处顶点自然收缩；正交投影保持w=1，不产生"
        "近大远小[4]。设s=1/tan(fov/2)，n、F分别为近、远平面距离，aspect为宽高比，"
        "透视投影矩阵如式(3-4)。三角形逐个处理时先用六个平面x±w、y±w、z±w做"
        "Sutherland–Hodgman裁剪，再把凸多边形按扇形拆成三角形。屏幕空间属性不能直接"
        "线性插值，程序改用式(3-5)的透视校正插值。消隐同时支持背面剔除与Z缓冲：在NDC"
        "空间（y向上）用有符号面积判断绕序，有符号面积按式(3-6)计算，正面积即逆时针"
        "正面；flip_winding对该判定取反后用于背面剔除，NDC深度作为Z键。镜像矩阵行列式"
        "为负会翻转绕序，因此按开启镜像轴个数的奇偶决定是否翻转正面判定。",
    )
    report.formula(
        msub(mr("M"), mr("persp"))
        + mr(" = ")
        + mmatrix(
            [
                [mfrac(mr("s"), mr("aspect")), mr("0"), mr("0"), mr("0")],
                [mr("0"), mr("s"), mr("0"), mr("0")],
                [
                    mr("0"),
                    mr("0"),
                    mfrac(mr("n + F"), mr("n − F")),
                    mfrac(mr("2nF"), mr("n − F")),
                ],
                [mr("0"), mr("0"), mr("−1"), mr("0")],
            ]
        ),
        "3-4",
    )
    report.formula(
        mr("a = ")
        + mfrac(
            msum(
                mfrac(
                    msub(mr("λ"), mr("i"))
                    + mr("·")
                    + msub(mr("a"), mr("i")),
                    msub(mr("w"), mr("i")),
                ),
                mr("i"),
            ),
            msum(mfrac(msub(mr("λ"), mr("i")), msub(mr("w"), mr("i"))), mr("i")),
        ),
        "3-5",
    )
    report.body(
        "式中，λ_{i}为屏幕空间重心权重（边函数值除以有向面积），a_{i}为待插值的顶点属性，"
        "w_{i}为透视除法前裁剪空间坐标的w分量。"
    )
    report.formula(
        msub(mr("A"), mr("ndc"))
        + mr(" = ")
        + mfrac(mr("1"), mr("2"))
        + msum(
            mr("(")
            + msub(mr("x"), mr("i"))
            + msub(mr("y"), mr("i+1"))
            + mr(" − ")
            + msub(mr("x"), mr("i+1"))
            + msub(mr("y"), mr("i"))
            + mr(")"),
            mr("i=0"),
            mr("n−1"),
        ),
        "3-6",
    )
    report.body(
        "式中，x_{i}、y_{i}为顶点坐标，按多边形环序并取下标模n；flip_winding为真时对有符号"
        "面积取反后再判正面。"
    )
    report.lead_body(
        "实现流程。",
        "模型顶点先由模型矩阵变换位置、法线矩阵变换法线，再乘观察和投影矩阵得到齐次裁剪"
        "坐标；若任一顶点越出裁剪体，逐平面裁剪并插值clip/world/normal/uv；随后用1/w做"
        "透视除法并映射到视口坐标。光栅化器在NDC空间用有符号面积判断正面（flip_winding"
        "取反），屏幕有向面积只用于判断投影是否退化，再做背面剔除；扫描像素时采用"
        "top-left规则覆盖边界，插值1/w和attribute/w，"
        "逐像素比较Z缓冲，最后交给光照/纹理函数求色。",
    )
    code4 = _join_snippets(
        _excerpt(
            "src/src-core/src/geometry/geom3d.rs",
            "pub fn look_at(eye: [f64; 3], target: [f64; 3]) -> Self {",
            "Self([r, u, b, [0., 0., 0., 1.]])",
            after=1,
        ),
        _excerpt(
            "src/src-core/src/geometry/geom3d.rs",
            "pub fn perspective(fovy_radians: f64, aspect: f64, near: f64, far: f64) -> Self {",
            "[0., 0., -1., 0.],",
            after=2,
        ),
        _excerpt(
            "src/src-core/src/render/pipeline.rs",
            "fn lerp_vertex(a: PolyVertex, b: PolyVertex, t: f64) -> PolyVertex {",
            "uv: std::array::from_fn(|i| lerp(a.uv[i], b.uv[i])),",
            after=2,
        ),
    )
    report.code("代码4 观察矩阵、透视矩阵与齐次裁剪顶点插值（geom3d.rs、pipeline.rs）", code4)
    code5 = _join_snippets(
        _excerpt(
            "src/src-core/src/render/pipeline.rs",
            "let weight_a = edge_bc / area;",
            "[u, v]",
            after=1,
        ),
        _excerpt(
            "src/src-core/src/render/pipeline.rs",
            "let front_area = if options.flip_winding {",
            "stats.culled += 1;",
            after=2,
        ),
        _excerpt(
            "src/src-core/src/render/pipeline.rs",
            "let flat_color = match options.shading {",
            "Shading::Gouraud | Shading::Phong => None,",
            after=1,
        ),
    )
    report.code("代码5 透视校正、背面剔除与Flat着色采样（src/src-core/src/render/pipeline.rs）", code5)
    report.lead_body(
        "课程知识对应。",
        "本模块对应第4、5项三维基本/复合变换，第8—10项观察变换、四种投影与消隐；"
        "涉及齐次坐标、视锥裁剪、透视除法、透视校正插值、NDC绕序判断、背面剔除与Z缓冲；"
        "top-left规则属于光栅化共享边覆盖规则。",
    )
    report.lead_body(
        "正确性与性能。",
        "pipeline测试检查绕序背面剔除、镜像正面保留、相邻三角形共享边随绘制顺序不变、"
        "近平面裁剪、透视近平面可见部分、画家顺序反转、Z缓冲保留较近面、视口偏移、"
        "三种着色差异和裁剪后Flat纹理采样；App测试检查四种投影产生不同图像及三维"
        "变换/镜像组合。裁剪在齐次坐标中按视锥平面求交，三角形光栅化在裁剪后的包围盒内"
        "扫描，Z缓冲比较为常数时间；使用面积阈值与齐次w有限性检查防止退化，异常/非有限"
        "输入直接跳过。",
    )

    # ----- 3.4
    report.heading("3.4 OBJ模型读取、法线补全与纹理采样", 2)
    report.lead_body(
        "算法原理。",
        "OBJ解析支持v、vt、vn和四种面索引写法v、v/vt、v//vn、v/vt/vn，并把一基索引"
        "换算为零基，负索引相对当前数组末尾解析。为支持硬边和UV接缝，渲染顶点按"
        "(position, texcoord, normal)三元组拆分；如果法线数组为空，或任一面的任一顶点"
        "缺少vn，则整张网格回退生成法线：对每个扇形三角形计算叉积并按源位置索引累计"
        "（面积加权），归一化后再赋给拆分后的渲染顶点，法线累计按式(3-7)，避免UV接缝"
        "两侧出现光照断层。缺少vt时把"
        "x/z包围盒投影到[0,1]生成纹理坐标。PNG贴图解码为RGB像素后按UV环绕做双线性采样，"
        "v轴翻转以匹配OBJ纹理坐标方向。",
    )
    report.formula(
        msub(mr("N"), mr("v"))
        + mr(" = normalize(")
        + msum(msub(mr("A"), mr("f")) + msub(mr("n"), mr("f")), mr("f"))
        + mr(")"),
        "3-7",
    )
    report.body("式中，f遍历共享该源位置的三角形，A_{f}为三角形面积，n_{f}为单位面法线。")
    report.lead_body(
        "实现流程。",
        "Mesh::from_obj逐行解析并验证面索引、共面性和凸性，解析失败返回错误，空输入返回"
        "空网格；App::load_model_from_obj在解析失败或结果不含三角形时返回错误并保留当前"
        "模型。Mesh::normalized以包围盒中心和最长轴直径归一化到[-1,1]；Blender脚本在建模阶段"
        "完成倒角、UV投影、高模细分/位移及法线/AO/粗糙度/金属度/自发光PNG烘焙，导出"
        "OBJ与六张贴图；编译时通过include_str!和include_bytes!嵌入二进制，运行时不依赖"
        "assets目录。采样器对u、v取rem_euclid(1.0)，四个邻点取整并按式(3-8)做双线性混合。",
    )
    report.formula(
        mr("T(u,v) = (1−α)(1−β)")
        + msub(mr("T"), mr("00"))
        + mr(" + α(1−β)")
        + msub(mr("T"), mr("10"))
        + mr(" + (1−α)β")
        + msub(mr("T"), mr("01"))
        + mr(" + αβ")
        + msub(mr("T"), mr("11")),
        "3-8",
    )
    report.body("式中，α、β为相邻纹素之间的小数坐标，T_{ij}为四个邻点的纹理值。")
    code6 = _join_snippets(
        _excerpt(
            "src/src-core/src/model/mesh.rs",
            "let use_uv = !texcoords.is_empty()",
            "normals = Self::generate_normals(&positions, &faces);",
            after=1,
        ),
        _excerpt(
            "src/src-core/src/model/mesh.rs",
            "fn generate_normals(positions: &[[f64; 3]], faces: &[Vec<Corner>]) -> Vec<[f64; 3]> {",
            ".collect()",
            after=1,
        ),
        _excerpt(
            "src/src-core/src/render/texture.rs",
            "pub fn sample(&self, uv: [f64; 2]) -> [f64; 3] {",
            "mix(top, bottom, ty)",
            after=1,
        ),
    )
    report.code("代码6 OBJ缺失法线补全与纹理双线性采样（mesh.rs、texture.rs）", code6)
    report.lead_body(
        "课程知识对应。",
        "本模块对应第7项3D模型读取与显示和第12项纹理映射；涉及OBJ索引、顶点属性拆分、"
        "面积加权法线、UV参数化、PNG像素解码与双线性过滤。",
    )
    report.lead_body(
        "正确性与性能。",
        "测试覆盖斜杠字段解析、相对负索引、越界/非凸/非平面拒绝、归一化后包围盒、"
        "四边形UV/法线拆分、内嵌Blender OBJ完整性、UV接缝面积加权法线、已有法线硬边保留、"
        "法线抵消回退、球体单位法线，以及内嵌基色/粗糙度/金属度/AO/法线PNG解码。"
        "解析只在加载模型时执行一次，法线生成对每个三角形做一次叉积并线性累加，采样为"
        "常数次像素访问，运行期没有反复读取磁盘。",
    )

    # ----- 3.5
    report.heading("3.5 光照与材质计算", 2)
    report.lead_body(
        "算法原理。",
        "光照采用单方向光加环境项的Blinn–Phong模型，见式(3-9)：diffuse为max(N·L,0)，"
        "halfway为L与视线V的半程向量，highlight为specular·max(N·H,0)^shininess[7,8]，"
        "当max(N·L,0)=0时高光项为0。"
        "Flat在三角形重心计算一次颜色，Gouraud在三个顶点计算颜色后做透视校正插值，Phong"
        "逐像素插值法线/世界坐标/UV再到每个像素计算光照。第4页近似metallic-roughness材质"
        "读取基色、法线、AO、粗糙度、金属度和自发光贴图：金属材质漫反射按(1−metallic)"
        "衰减，高光指数随粗糙度变化，法线贴图在切线空间扰动法线，AO乘到环境与漫反射项，"
        "自发光直接叠加。",
    )
    report.formula(
        mr("C = ")
        + msub(mr("k"), mr("a"))
        + msub(mr("C"), mr("a"))
        + mr(" + ")
        + msub(mr("k"), mr("d"))
        + mr("max(N·L,0)")
        + msub(mr("C"), mr("d"))
        + mr(" + ")
        + msub(mr("k"), mr("s"))
        + msup(mr("max(N·H,0)"), mr("n"))
        + msub(mr("C"), mr("s")),
        "3-9",
    )
    report.lead_body(
        "实现流程。",
        "shade::surface先构造从表面指向相机的视线V并归一化法线，若法线背向观察者则翻转"
        "着色法线；按Texture方式替换基色、采样PNG并读取PBR参数或扰动法线；随后求方向光"
        "L、max(N·L,0)与半程向量H，计算diffuse与highlight并叠加环境项；环境纹理会用反射"
        "方向采样程序化天空并按比例混合。程序化颜色纹理为棋盘格，几何纹理用正弦高度场"
        "偏导生成切线空间凹凸，环境纹理按反射方向生成亮斑和天空渐变。",
    )
    code7 = _join_snippets(
        _excerpt(
            "src/src-core/src/render/shade.rs",
            "let to_light = normalize_or(light.direction, [0., 1., 0.]);",
            "material.specular * dot(normal, halfway).max(0.0).powf(material.shininess)",
            after=3,
        ),
        _excerpt(
            "src/src-core/src/render/shade.rs",
            "let mut color = if let Some((roughness, metallic, emissive)) = pbr_maps {",
            "+ highlight * light.color[channel]",
            after=2,
        ),
    )
    report.code("代码7 Blinn–Phong与近似PBR材质计算（src/src-core/src/render/shade.rs）", code7)
    report.lead_body(
        "课程知识对应。",
        "本模块对应第11项光照（均匀着色、平滑着色、Phong着色）和第12项纹理映射；涉及"
        "光线方向、法线、半程向量、镜面高光、纹理坐标与切线空间法线、金属/粗糙度材质。",
    )
    report.lead_body(
        "正确性与性能。",
        "测试覆盖：light_direction_changes_diffuse_and_specular验证方向光改变漫反射与高光；"
        "shading_modes_produce_distinct_lighting验证三种着色频率结果不同；"
        "texture_modes_produce_distinct_surfaces验证三种纹理结果不同；"
        "normal_map_perturbs_normal_and_keeps_unit_length与bump_perturbs_normals_but_keeps_"
        "unit_length验证扰动后法线仍为单位长度；环境纹理测试验证亮斑与暗地面。光照逐像素"
        "只做常数次向量点乘、powf与纹理采样，PNG贴图首次访问时OnceLock解码后缓存，避免"
        "每帧重复解码。",
    )

    # ----- 3.6
    report.heading("3.6 光线跟踪、折射与路径追踪", 2)
    report.lead_body(
        "算法原理。",
        "第7页默认采用Whitted风格光线跟踪[9]：从相机按像素视角发射主光线，与场景中的"
        "球体和棋盘地面求最近交点；命中后向光源发射阴影射线，若射线在到达光源前与物体"
        "相交则该点的直接漫反射与高光被遮蔽；镜面交点按反射方向递归发射反射线，并按"
        "反射率混合局部颜色与反射颜色，如式(3-12)。球体交点参数由式(3-10)给出，其中O为"
        "光线起点相对球心的向量，D为单位方向向量，r为半径，b=O·D，c=O·O−r²，取大于"
        "EPSILON的最近正根；反射方向由式(3-11)计算；默认每像素在2×2子像素网格上取平均。",
    )
    report.formula(
        mr("t = −b ± ") + msqrt(msup(mr("b"), mr("2")) + mr(" − c")),
        "3-10",
    )
    report.formula(mr("R = I − 2(I·N)N"), "3-11")
    report.formula(
        mr("C = (1 − ρ)")
        + msub(mr("C"), mr("local"))
        + mr(" + ρ")
        + msub(mr("C"), mr("reflect")),
        "3-12",
    )
    report.body(
        "式中，ρ为交点反射率，C_{local}为局部光照颜色，C_{reflect}为递归追踪得到的反射颜色。"
    )
    report.body(
        "折射、软阴影与路径追踪。开启透明/折射后，中央球体成为电介质玻璃：按Snell定律"
        "式(3-13)求折射方向，用Schlick Fresnel近似式(3-14)分配反射与透射能量，全内反射时"
        "只保留反射分支；进入介质时按该次球体交点厚度做一次Beer–Lambert吸收，介质内后续"
        "反射段尚未逐段衰减，属于当前近似。开启软阴影后，固定光源变为可设半径的区域光，"
        "在光源面上按确定性低差异序列采样并平均阴影可见性；阴影采样数大于1时形成半影，"
        "采样数为1或半径为零时退化为硬阴影。路径追踪模式以渲染方程式(3-15)为理论参照，"
        "使用Monte Carlo路径采样：Lambertian表面采用余弦加权半球采样，镜面与电介质按"
        "反射率/Fresnel及透射率概率选择分支；不透明命中点对区域光做一次固定强度单点直接"
        "采样（Blinn–Phong近似，未计算面积光PDF和距离平方衰减），超过路径深度时终止；"
        "当前未实现俄罗斯轮盘与独立路径吞吐量数组。"
    )
    report.formula(
        msub(mr("n"), mr("1"))
        + mr(" sin ")
        + msub(mr("θ"), mr("1"))
        + mr(" = ")
        + msub(mr("n"), mr("2"))
        + mr(" sin ")
        + msub(mr("θ"), mr("2")),
        "3-13",
    )
    report.formula(
        mr("F = ")
        + msub(mr("F"), mr("0"))
        + mr(" + (1 − ")
        + msub(mr("F"), mr("0"))
        + mr(")(1 − cos")
        + msub(mr("θ"), mr("i"))
        + msup(mr(")"), mr("5"))
        + mr("，")
        + msub(mr("F"), mr("0"))
        + mr(" = ")
        + msup(
            mr("(")
            + mfrac(
                msub(mr("n"), mr("1")) + mr(" − ") + msub(mr("n"), mr("2")),
                msub(mr("n"), mr("1")) + mr(" + ") + msub(mr("n"), mr("2")),
            )
            + mr(")"),
            mr("2"),
        ),
        "3-14",
    )
    report.formula(
        msub(mr("L"), mr("o"))
        + mr(" = ")
        + msub(mr("L"), mr("e"))
        + mr(" + ∫ ")
        + msub(mr("f"), mr("r"))
        + msub(mr("L"), mr("i"))
        + mr(" cos")
        + msub(mr("θ"), mr("i"))
        + mr(" d")
        + msub(mr("ω"), mr("i")),
        "3-15",
    )
    report.body(
        "式中，n_{1}、n_{2}为两侧折射率，θ_{1}、θ_{2}为入射角与折射角，F_{0}为法线入射"
        "Fresnel反射率，θ_{i}为入射角；式(3-15)中L_{o}、L_{e}、f_{r}、L_{i}分别表示出射"
        "辐亮度、自发光、双向散射分布函数（BSDF）和入射辐亮度，ω_{i}、ω_{o}为入射与"
        "出射方向，积分域为法线半球；程序以该式为理论参照，采用上述近似直接采样。"
    )
    report.lead_body(
        "实现流程。",
        "渲染时构造eye、target、前向/右向/上向正交基，根据视场角、宽高比和采样偏移计算"
        "像素方向；trace_whitted/trace_path统计光线数量并经intersect_scene找最近交点。"
        "默认Whitted路径先计算环境/漫反射/高光，再按式(3-12)递归反射，最大反射深度为3；"
        "软阴影分支在1—16个区域光样本上计算阴影射线透射率并取平均，遇到透明球时继续沿"
        "阴影方向穿行并按Fresnel、透射率和吸收衰减，不透明遮挡返回零。路径追踪按像素与"
        "子采样坐标初始化splitmix64流，路径内顺序推进并对亚像素位置做分层抖动；主光线"
        "命中后对不透明点取一次随机区域光直接样本，再按余弦加权半球或Fresnel/透射率概率"
        "递归，达到路径深度上限即终止。所有参数修改清空rt_image和rt_stats；点击重新渲染"
        "发送空SetRay以清缓存重算，最终颜色经gamma编码写入像素。",
    )
    code8 = _join_snippets(
        _excerpt(
            "src/src-core/src/render/raytrace.rs",
            "let eta = n1 / n2;",
            "refracted: Some(refracted),",
            after=2,
        ),
        _excerpt(
            "src/src-core/src/render/raytrace.rs",
            "let samples = settings.shadow_samples.max(1);",
            "color[channel] += direct[channel];",
            after=1,
        ),
        _excerpt(
            "src/src-core/src/render/raytrace.rs",
            "let direction = cosine_sample(normal, rng);",
            "result[channel] += bounce[channel] * hit.color[channel];",
            after=2,
        ),
    )
    report.code("代码8 Snell/Fresnel折射、区域光软阴影与路径追踪采样（src/src-core/src/render/raytrace.rs）", code8)
    report.lead_body(
        "课程知识对应。",
        "本模块对应第13项光线跟踪和第14项阴影，并扩展折射/透明、Fresnel反射、区域光"
        "软阴影、Monte Carlo路径采样和间接光照近似；涉及射线参数方程、球/平面求交、判别式、"
        "最近交点、阴影透射率、递归反射/折射、余弦加权半球采样和确定性随机数。",
    )
    report.lead_body(
        "正确性与性能。",
        "raytrace测试覆盖球体正面求交、阴影遮挡、阴影/反射开关、Snell法线入射、全内反射、"
        "Fresnel法线入射、Beer–Lambert吸收、软阴影半径、透明球阴影透射、折射与路径追踪"
        "确定性、路径反弹深度和天空颜色；主光线、阴影射线、反射/折射与路径反弹合计为"
        "总光线计数，与耗时一起返回界面显示。默认Whitted + 硬阴影 + 固定反射深度3保持"
        "旧画面与八页golden；Whitted下每像素采样数、折射分支和阴影样本数增加光线数，"
        "路径追踪下每像素采样数与路径深度决定反弹光线数；界面实时显示rays和耗时；"
        "参数变更会清空缓存，其他页面不承担光追开销。",
    )

    # ----- 3.7
    report.heading("3.7 Tauri与Vue桌面集成及前后端边界", 2)
    report.lead_body(
        "算法原理与边界。",
        "为了符合现代桌面应用与课程任务书对界面和自编算法边界的要求，程序将窗口与显示"
        "交给Tauri 2和Vue 3，Rust只保留唯一图形状态与算法实现。Rust与前端之间的契约是"
        "Command、Snapshot、RenderResult和RGBA帧：Vue不复制矩阵或算法状态，只发送命令、"
        "显示快照和调用putImageData；这样既方便用Vue做页签/面板，也能证明所有图形计算"
        "仍在Rust中完成。",
    )
    report.lead_body(
        "实现流程。",
        "Tauri启动时创建Arc<Mutex<CoreSession>>；snapshot返回当前状态，dispatch修改命令，"
        "dispatch_and_render在spawn_blocking中先执行命令再渲染当前页，把帧通过Channel"
        "发回Vue；save_png由Rust按路径重新渲染并写出PNG。帧头固定16字节，依次为魔数"
        "GLF2、u16宽、u16高、u8格式、u8页号、u16保留和u32 frame_id，之后跟RGBA8原始"
        "像素；前端用递增的nextFrameId生成请求帧号，并通过isStaleFrame判断并丢弃过期帧。"
        "键盘映射把1—8映射为切页、P循环投影、"
        "Shift+1/2切换光追阴影/反射、Shift+5/6/7切换三轴镜像，输入框聚焦时暂停全局快捷键。",
    )
    code9 = _join_snippets(
        _excerpt(
            "src/src-tauri/src/lib.rs",
            "async fn dispatch_and_render(",
            ".map_err(|error| format!(\"渲染任务失败: {error}\"))?",
            after=1,
        ),
        _excerpt(
            "src/ui/src/stores/scene.ts",
            "export function isStaleFrame(frameId: number, latestFrameId: number): boolean {",
            "  return frameId < latestFrameId;",
            after=1,
        ),
        _excerpt(
            "src/ui/src/stores/scene.ts",
            "  async function run(command: Command, label = commandLabel(command)): Promise<boolean> {",
            "      busy.value = false;",
            after=2,
        ),
    )
    report.code("代码9 Tauri帧通道与Vue旧帧过滤（src/src-tauri/src/lib.rs、src/ui/src/stores/scene.ts）", code9)
    report.lead_body(
        "课程知识对应。",
        "本模块是程序实现与工程结构的支撑，不替代图形算法；涉及前后端职责边界、异步"
        "阻塞任务、二进制协议、状态快照和输入事件映射，对应任务书对完整程序与交互的"
        "要求。",
    )
    report.lead_body(
        "正确性与性能。",
        "前端8项Vitest测试覆盖页面命令映射、保存PNG调用、旧帧丢弃、数字键1—8切页、方向键"
        "变换、Shift镜像/裁剪快捷键和输入框焦点保护；Rust86项测试覆盖全部算法模块。"
        "Rust渲染放在spawn_blocking线程，避免阻塞Tauri事件循环；截图由WebView2 CDP捕获，"
        "不依赖高DPI下会裁切的PrintWindow。",
    )

    # =========================== 四、程序设计所遇问题及解决 ===========================

    report.heading("四、程序设计所遇问题及解决", 1)
    report.body(
        "下面记录开发过程中具有代表性的问题。问题耗时按相应Git修复提交所在的密集开发段"
        "统计：相邻提交间隔超过3小时视为未开发，单提交开发段按1小时计；与其他问题共享"
        "同一开发段的，在耗时列注明统计口径。"
    )
    problem_rows = [
            [
                "1",
                "三维模型在启用多个镜像轴组合后再开启背面剔除时，偶数个镜像轴下原本正面"
                "会被误剔除或出现缺面。",
                "奇数个镜像轴会翻转绕序，偶数个镜像轴行列式为正、绕序恢复；若仍按单一镜像"
                "状态翻转正面判定，就会把正面当成背面。定位到app.rs的镜像轴组合与"
                "pipeline.rs的front_area判定。",
                "关闭背面剔除可以避免消失，但无法演示消隐；固定对正面取反只适合奇数个"
                "镜像轴，若只按单个轴取反则多轴组合会出错。比较不同镜像轴组合后，改为按"
                "开启镜像轴个数的奇偶决定是否翻转。",
                "App::mirror_flips_winding在奇数个镜像时返回真，DrawOptions::flip_winding"
                "传给光栅化器翻转到正判定；mirrored_front_face_remains_visible_when_culling_"
                "is_enabled及三轴镜像测试通过。",
                f"约{problem_times['mirror']}小时（12-06开发段，含首版三维管线调试）",
            ],
            [
                "2",
                "切页或变换与保存同帧时文件名与像素不一致；OBJ缺法线时UV接缝出现光照断层；"
                "裁剪后Flat着色纹理采样位置错误。",
                "主循环先处理输入再渲染，保存发生在当前帧绘制前；法线按渲染顶点累加导致"
                "接缝两侧顶点无法共享平均值；Flat着色用裁剪后顶点UV求面颜色。通过审查"
                "保存时序、mesh拆分键和pipeline裁剪路径定位。",
                "对比立即保存与渲染后保存，选择由update返回保存请求、本帧绘制完成后写盘；"
                "对比在拆分顶点上累计和按源位置累计法线；比较裁剪多边形前三顶点与原始三顶点"
                "UV，最终保留原始三顶点的UV均值。",
                "主循环延后保存，新增保存时序测试；法线按positions索引面积加权，测试覆盖"
                "UV接缝和硬边；Flat颜色使用裁剪前UV；新增6项回归测试并通过67项测试、"
                "fmt、Clippy、release构建与七页出图。",
                f"{problem_times['save_fix']}小时（12-08单提交开发段，三项同批修复）",
            ],
            [
                "3",
                "旧原生位图窗口采用固定1440×960位图画布与非响应式布局，扩展面板和输入控件"
                "受限；原生PrintWindow截图在125% DPI缩放下只得到左侧裁切图。",
                "旧窗口由CPU在固定物理像素画布上绘制，布局与位图字体按固定尺寸排布，"
                "难以随界面扩展重排；迁移到WebView2后，全局F1—F7还存在与浏览器/输入框"
                "快捷键冲突的风险。PrintWindow实测在125% DPI下返回1440×960且只包含左侧"
                "内容，右侧面板被裁掉；CDP截图得到完整的1800×1200画面。",
                "尝试把PrintWindow作为截图来源，结果右侧面板被裁掉；比较继续维护原生位图"
                "窗口与迁移Tauri+Vue的维护成本后，选择迁移；规划阶段将原F1—F7切页改为"
                "数字键1—7，重映射投影、光追和镜像快捷键，并在输入框聚焦时暂停全局快捷键。",
                "迁移到Tauri 2 + Vue 3，拆分graphics-lab-core，Rust通过Channel回传RGBA帧；"
                "截图改为WebView2 CDP捕获；补齐7项Vitest快捷键/旧帧/保存测试，完成七页"
                "真实界面截图。",
                f"约{problem_times['tauri_migration']}小时（12-14—12-15迁移开发段）",
            ],
            [
                "4",
                "Windows GNU CI构建在链接阶段找不到graphics_lab_icon.o，pnpm锁文件在冻结"
                "安装时无法通过。",
                "build.rs对OUT_DIR图标对象调用canonicalize后得到Windows扩展路径\\\\?\\前缀，"
                "MinGW ld误判为相对路径；pnpm锁文件仍指向旧下载源。通过Actions日志、"
                "build.rs和pnpm-lock.yaml差异定位。",
                "检查是否图标对象不存在，确认windres已生成对象；改为不调用canonicalize，"
                "直接把绝对OUT_DIR对象路径传给链接器；锁文件改为官方npm源后重新冻结安装。",
                "本地release构建与GitHub Actions CI通过，release工作流成功生成"
                "graphics-lab-tauri.exe和NSIS安装包，发布v0.2.0。",
                f"约{problem_times['windows_ci']}小时（12-19验证与发布段）",
            ],
    ]
    report.add_table(
        "表4-1 程序设计问题记录",
        ["序号", "问题记录（问题现象、原因分析与定位过程、尝试过的方案及结果、最终解决方法与验证、耗时）"],
        [
            [
                row[0],
                f"【现象】{row[1]}\n【原因】{row[2]}\n【尝试】{row[3]}\n"
                f"【解决】{row[4]}\n【耗时】{row[5]}",
            ]
            for row in problem_rows
        ],
        [0.9, 15.1],
        center_columns={0},
    )

    # =========================== 五、工作量与开发过程 ===========================

    report.heading("五、工作量与开发过程", 1)
    report.heading("5.1 时间投入与阶段成果", 2)
    report.body(
        "开发周期按Git首次提交到最后一个非文档类开发提交日期计算，为"
        f"{facts['development_period']}。累计投入按密集开发时间段求和：相邻提交间隔超过"
        "3小时视为没有开发，单提交段按1小时计；仅修改报告、文档、README或AGENTS且不改"
        "源码/资产的提交不计入累计投入。各阶段投入之和与封面累计投入一致，结果见表5-1。"
    )
    stage_rows = [
        [row["period"], row["task"], row["work"], row["evidence"], f"{row['hours_text']}小时"]
        for row in facts["stage_rows"]
    ]
    stage_rows.append(["合计", "", "", "", f"{facts['stage_sum']:.1f}小时"])
    report.add_table(
        "表5-1 开发阶段与时间投入",
        ["日期/周次", "阶段任务", "主要工作与解决的问题", "阶段成果或证据", "投入时间"],
        stage_rows,
        [2.4, 2.5, 5.3, 3.8, 2.0],
        center_columns={0, 4},
    )
    report.heading("5.2 代码与功能完成度统计", 2)
    report.body(
        "代码行数由docs/scripts/count_code.py统计，统计范围为Rust端（src/src-core/src、"
        "src/src-tauri/src及两个build.rs）和前端GUI端（src/ui/src及src/ui/index.html）"
        "中的本人运行时代码；不包含依赖库、生成缓存、构建配置与文档/资产脚本。统计口径"
        "为有效代码行，即去除空行和纯注释行后的行数；Rust内联测试与scene.test.ts位于"
        "源码目录内，随源码一并统计。统计结果如下表。"
    )
    code_rows = [
        [
            "源文件数量",
            f"Rust端 {rust['files']} 个；前端GUI端 {frontend['files']} 个；合计 {total['files']} 个",
            "按默认运行时代码范围统计；不含依赖库、生成缓存、配置和文档脚本。",
        ],
        [
            "代码总行数",
            f"{total['effective_lines']} 行（Rust端 {rust['effective_lines']} 行；前端GUI端 {frontend['effective_lines']} 行）",
            f"有效代码行；物理行合计{total['total_lines']}行（其中空行{total['blank_lines']}行、纯注释行{total['comment_lines']}行）。",
        ],
        [
            "自写核心代码",
            f"{total['effective_lines']} 行（不含第三方源码）",
            "本人在AI辅助下编写、修改并审核，AI工具使用见7.1；含Rust核心算法、Tauri后端、"
            "前端Vue/TypeScript和源码内测试。",
        ],
        [
            "第三方/开源代码",
            "0 行，约占0%",
            "第三方依赖通过Cargo/pnpm安装，不复制源码到仓库；许可证与使用文件见7.2。",
        ],
        [
            "计划功能完成度",
            "完成14项/计划14项，另含第8页与光追扩展",
            "与表1-1功能清单一致；八个页面均可切换并显示Rust渲染帧；第2、3、4、7页可调整参数，第7页另支持Whitted/路径追踪、透明折射与软阴影（半影需阴影采样数>1），第1、5、6、8页为固定展示。",
        ],
        [
            "未完成或已知缺陷",
            "任务书功能无缺项；保留扩展边界",
            "OBJ仅支持三角化或平面凸多边形；无MTL多材质；光栅页未做抗锯齿/透明排序/阴影贴图；"
            "尚未实现景深、运动模糊、BVH和完整GGX/IBL；路径追踪与多采样软阴影会增加CPU耗时。",
        ],
    ]
    report.add_table(
        "表5-2 代码与功能完成度统计",
        ["统计项", "实际数据", "口径或说明"],
        code_rows,
        [3.2, 4.2, 8.6],
        center_columns=set(),
    )
    report.heading("5.3 开发日志与版本演进", 2)
    report.body_with_link(
        "下表按Git提交历史列出关键版本和事件。前期旧黑洞渲染器尝试只作为选题探索记录，"
        "没有并入最终图形学程序；图形学主线从v0.1.0开始形成完整七页和PBR模型，"
        "随后完成边界修复、Tauri + Vue迁移和v0.2.0 CI发布，并新增第8页图形真实感"
        "串联，再扩展第7页光追的折射、软阴影与路径追踪。相关开发分支已通过PR #1合并到"
        "main并发布v0.3.0，随后补充GPL-3.0-or-later许可证。完整提交记录见GitHub提交历史（",
        "https://github.com/LHY0125/graphics-lab/commits/main/",
        "Commits · LHY0125/graphics-lab",
        "）。",
    )
    version_rows = [
        [
            "前期提交（Git初始化—d0b86f8）",
            "2026-11-25—11-29",
            "旧黑洞渲染器自选题预研（未进入最终版本）",
            "通过QQ提交演示与选题申请，教师反馈需补充内容和详细说明",
            "Git提交历史、QQ聊天记录（2026-11-29）、5.1",
        ],
        [
            "v0.1.0 / 4d107ce",
            "2026-12-06",
            "通过QQ向教师确认回归默认题目；新增软件光栅化图形实验台，补齐三维管线、光照、纹理、光线跟踪与阴影，接入Blender模型和贴图",
            "完成默认题目七页、14项要求与首版可运行程序",
            "QQ聊天记录（2026-12-06）、tag v0.1.0、图2-1—图2-7、代码1—代码8",
        ],
        [
            "6e9a794",
            "2026-12-08",
            "修复保存时序、OBJ缺失法线UV接缝与裁剪后Flat UV；新增6项回归测试",
            "保证同帧保存内容一致、模型接缝平滑和裁剪后纹理正确",
            "提交6e9a794、6项回归测试、表4-1、代码5、代码6",
        ],
        [
            "60e402c",
            "2026-12-15",
            "合并Tauri + Vue迁移：拆分graphics-lab-core，接入CoreSession、帧Channel、七页面板与快捷键",
            "替代原生位图窗口，建立前后端边界与7项前端测试",
            "图1-1、代码9、提交60e402c",
        ],
        [
            "v0.2.0 / 09983e4",
            "2026-12-19",
            "完成交互优化、GitHub Actions CI与Windows release工作流",
            "自动测试与构建，发布NSIS安装包和release可执行文件",
            "tag v0.2.0、.github/workflows、5.1",
        ],
        [
            "5c049e2",
            "2026-12-23",
            "补充核心算法实现思路注释",
            "加强几何、光栅化、光照、纹理与光追源码的可读性说明",
            "源码注释、README",
        ],
        [
            "16d4018",
            "2026-12-23",
            "引入Poly Haven CC0花瓶资产，新增第8页图形真实感串联：线框、Phong、PBR纹理与地面投影阴影四阶段",
            "将原有图元、变换、投影、消隐、光照、纹理与阴影知识点串联到同一模型展示页",
            "图2-8、8-overview.png、golden/overview.png",
        ],
        [
            "fdd4efe",
            "2026-12-23",
            "实现第7页光追扩展：Snell折射/Fresnel/吸收透明球、区域光软阴影、Whitted/路径追踪与全局光照",
            "默认Whitted硬阴影基线保持不变，扩展参数经SetRay/Snapshot/面板接入并清缓存重算",
            "代码8、SetRay/UI、86项Rust测试、真实UI与八页golden",
        ],
        [
            "v0.3.0 / 553451c",
            "2026-12-23",
            "通过PR #1合并到main，新增第8页图形真实感与第7页光追扩展；升级版本并发布GitHub Release，并补充便携版",
            "GitHub Actions自动构建NSIS安装包与release可执行文件，Release提供免安装便携版ZIP",
            "PR #1、合并提交c53e029、tag v0.3.0、Release资产Graphics.Lab_0.3.0_x64-setup.exe、graphics-lab-tauri.exe与graphics-lab-windows-x64-portable.zip",
        ],
        [
            "c8f58ff",
            "2026-12-23",
            "添加GNU GPL v3许可证全文，并在Rust与前端包元数据声明GPL-3.0-or-later",
            "明确项目开源授权范围及课程材料、第三方资源边界",
            "LICENSE、Cargo.toml、package.json、README",
        ],
    ]
    report.add_table(
        "表5-3 开发日志与版本演进",
        ["版本/提交标识", "日期", "新增或修改内容", "解决的问题", "对应截图、备份或提交记录"],
        version_rows,
        [2.4, 2.0, 4.2, 3.6, 3.8],
        center_columns={0, 1},
    )
    report.heading("5.4 工作量与质量自评", 2)
    report.body(
        "对照任务书作品分类与功能要求，在最终作品的实现工作中，投入最多的是Tauri + "
        "Vue桌面迁移，其次为核心图形管线。核心图形部分在AI辅助下由本人实现并审核，"
        "从零实现矩阵、裁剪、光栅化、"
        "透视校正、消隐、光照、纹理与光追，未使用"
        "现成数学库或图形引擎；迁移部分把原生位图窗口拆成Rust核心库、Tauri命令层和Vue"
        "界面层，并补齐前端测试和真实截图流程。"
    )
    report.body(
        "自认为最具难度或创新的部分有四点：一是把透视校正、齐次裁剪、镜像绕序与消隐"
        "统一到一套确定性光栅化管线，并用逐像素和golden测试保护；二是按源位置生成法线、"
        "裁剪后Flat采样等边界问题通过代码审查和回归测试闭环解决；三是Rust唯一状态源、"
        "帧头和frame_id过滤保证前后端边界清晰；四是在同一第7页实现Whitted与路径追踪双模式、"
        "折射/Fresnel、区域光软阴影和确定性哈希采样，同时保持默认Whitted基线不变。"
        "当前不足在于CPU渲染性能有限、几何格式和光栅管线仍为课程范围内的简化实现，"
        "后续可加入BVH、抗锯齿、MTL多材质、景深/运动模糊和完整GGX/IBL。证据位置见表1-1、"
        "表1-2、表4-1、表5-1—表5-3、图1-1、图1-2、图2-1—图2-8及第3章关键代码。"
    )

    # =========================== 六、个人独立完成情况 ===========================

    report.heading("六、个人独立完成情况", 1)
    report.body(
        "本课程考查不允许组队。本人独立完成选题确认、需求拆分、程序实现、测试、截图和"
        "报告整理，未与同学组队或共享核心代码。前期自选题改为默认题目的沟通过程已如实"
        "记录在5.1和5.3（2026-11-29教师反馈、2026-12-06教师同意回归）；"
        + (
            "AI辅助工具使用情况已如实说明。"
            if AI_DECLARATION_READY
            else "AI辅助工具使用情况见第七节。"
        )
        + "各模块具体完成情况见表6-1。"
    )
    report.body(
        "表6-1中的模块投入时间按开发段主题归类计算并保留两位小数；"
        "累计投入以封面和表5-1合计为准。"
    )
    module_rows = []
    for row in facts["module_rows"]:
        evidence = row["evidence"]
        module_rows.append(
            [
                row["name"],
                row["work"],
                row["files"],
                f"约{row['hours']}小时",
                evidence,
            ]
        )
    report.add_table(
        "表6-1 个人独立完成情况",
        ["模块/功能", "本人完成的具体工作", "对应代码文件或函数", "投入时间", "证据编号"],
        module_rows,
        [2.5, 3.8, 4.2, 2.5, 3.0],
        center_columns={3},
    )

    # =========================== 七、AI辅助工具使用与参考资料 ===========================

    report.heading("七、AI辅助工具使用与参考资料", 1)
    report.heading("7.1 AI辅助工具使用声明", 2)
    if AI_DECLARATION_READY:
        report.body(
            "☑ 使用过生成式AI工具，并已在下表完整说明。使用AI不影响本人对代码、结果和"
            "报告内容承担全部责任。"
        )
        ai_rows = [
            [
                "oh my pi 智能体（omp 19.8.10）\n模型：DeepSeek-V4.1 flash",
                "程序代码开发与重构、测试与构建脚本编写及问题排查辅助",
                "采纳代码实现修改、测试用例与构建脚本修订；所有代码改动经人工审核后提交",
                "对照源码、任务书与构建输出复核AI建议；运行cargo test（86项）、"
                "前端8项Vitest、八页golden回归与构建检查，并修正不合格改动",
            ],
        ]
    else:
        report.body(
            "请勾选：□ 未使用生成式AI工具。  □ 使用过生成式AI工具，并已在下表完整说明。"
            "使用AI不影响本人对代码、结果和报告内容承担全部责任。"
        )
        ai_rows = [["", "", "", ""], ["", "", "", ""], ["", "", "", ""]]
    report.add_table(
        "表7-1 AI辅助工具使用情况",
        ["工具名称及版本", "使用环节与主要用途", "采纳或修改的内容", "人工核验、测试与修正方法"],
        ai_rows,
        [3.0, 4.2, 4.0, 4.8],
    )

    report.heading("7.2 参考资料与第三方资源", 2)
    report.body(
        "以下列出课程资料、论文、书籍、第三方开源资源、本项目自建资源及本人仓库。程序"
        "运行与构建所用的第三方依赖通过Cargo或pnpm安装，未将第三方源码复制进仓库，也未"
        "修改其源码；本项目原创源码、构建配置与项目文档采用GPL-3.0-or-later许可证（根目录"
        "LICENSE），课程任务书、报告模板等课程提供材料及第三方资源不纳入该许可。原有第4页"
        "科技箱体模型与贴图为本项目自建资源，第8页花瓶采用Poly Haven的Antique Ceramic "
        "Vase 01开源CC0资产，来源与修改见[10]。本人仓库见[2]，程序运行与构建依赖、Blender"
        "工具与自建模型见[11]—[24]。"
    )
    references = [
        "《计算机图形学》课程考查任务书. 河南理工大学计算机学院, 2026—2027学年第一学期.",
        "刘航宇. 小型图形绘制程序（Graphics Lab）源代码仓库[EB/OL]. https://github.com/LHY0125/graphics-lab，访问日期2026-12-19. 本项目自行编写并提交的课程源码、测试、CI配置与项目文档；许可证：GPL-3.0-or-later（根目录LICENSE；课程任务书、报告模板等课程提供材料除外）；未复制第三方源码。",
        "Bresenham J E. Algorithm for computer control of a digital plotter[J]. IBM Systems Journal, 1965, 4(1): 25-30.",
        "Hughes J F, van Dam A, McGuire M, Sklar D F, Foley J D, Feiner S K, Akeley K. Computer Graphics: Principles and Practice[M]. 3rd ed. Addison-Wesley, 2013.",
        "Newman W M, Sproull R F. Principles of Interactive Computer Graphics[M]. McGraw-Hill, 1973: 124, 252.",
        "Liang Y D, Barsky B A. A new concept and method for line clipping[J]. ACM Transactions on Graphics, 1984, 3(1): 1-22.",
        "Phong B T. Illumination for computer generated pictures[J]. Communications of the ACM, 1975, 18(6): 311-317.",
        "Blinn J F. Models of light reflection for computer synthesized pictures[J]. ACM SIGGRAPH Computer Graphics, 1977, 11(2): 192-198.",
        "Whitted T. An improved illumination model for shaded display[J]. Communications of the ACM, 1980, 23(6): 343-349.",
        "James Ray Cock. Antique Ceramic Vase 01[EB/OL]. https://polyhaven.com/a/antique_ceramic_vase_01，访问日期2026-12-23. 许可证：CC0 1.0；使用文件：assets/antique_vase.obj、assets/antique_vase_*.png、assets/blender/prepare_vase.py、assets/blender/ANTIQUE_CERAMIC_VASE_01.txt、assets/blender/antique_ceramic_vase_01.blend；修改：仅保留花瓶主体、应用旋转缩放并做包围盒归一化、三角化、减面导出线框笼、贴图重命名；未复制或修改源代码。",
        "Rust Project. The Rust Programming Language[EB/OL]. https://www.rust-lang.org/，访问日期2026-12-19. 许可证：MIT OR Apache-2.0；用于Rust工具链与构建，未复制或修改源码。",
        "serde. Serialization framework for Rust[EB/OL]. https://serde.rs/，访问日期2026-12-19. 许可证：MIT OR Apache-2.0；使用文件：src/src-core/Cargo.toml、core/命令与快照序列化；未复制或修改源码。",
        "png crate 0.17.16. PNG encoder/decoder[EB/OL]. https://docs.rs/png/0.17.16/png/，访问日期2026-12-19. 许可证：MIT OR Apache-2.0；使用文件：src/src-core/src/render/texture.rs、canvas.rs；未复制或修改源码。",
        "Tauri Contributors. Tauri 2 Documentation[EB/OL]. https://tauri.app/，访问日期2026-12-19. 许可证：Apache-2.0 OR MIT；使用文件：src/src-tauri/**、src/package.json、src/ui/package.json；未复制或修改源码。",
        "Tauri Plugins Workspace. Dialog Plugin[EB/OL]. https://github.com/tauri-apps/plugins-workspace，访问日期2026-12-19. 许可证：Apache-2.0 OR MIT；使用文件：src/src-tauri/src/lib.rs、src/src-tauri/Cargo.toml、src/ui/src/App.vue、src/ui/package.json；系统打开/保存对话框；未复制或修改源码。",
        "Tauri JavaScript API/CLI[EB/OL]. https://tauri.app/，访问日期2026-12-19. 版本：@tauri-apps/api 2.13.0、@tauri-apps/plugin-dialog 2.9.0、@tauri-apps/cli 2.13.1；许可证：Apache-2.0 OR MIT；使用文件：src/ui/src/lib/backend.ts、src/ui/src/App.vue、src/package.json、src/ui/package.json；未复制或修改源码。",
        "Vue.js. Vue 3 Documentation[EB/OL]. https://vuejs.org/，访问日期2026-12-19. 许可证：MIT；版本3.5.47；使用文件：src/ui/src/**；未复制或修改源码。",
        "Vite. Vite Documentation[EB/OL]. https://vite.dev/，访问日期2026-12-19. 许可证：MIT；版本8.4.3；使用文件：src/ui/vite.config.ts与前端构建脚本；未复制或修改源码。",
        "@vitejs/plugin-vue 6.1.1. Vue plugin for Vite[EB/OL]. https://github.com/vitejs/vite-plugin-vue，访问日期2026-12-19. 作者：Evan You；许可证：MIT；使用文件：src/ui/vite.config.ts；未复制或修改源码。",
        "TypeScript. TypeScript Documentation[EB/OL]. https://www.typescriptlang.org/，访问日期2026-12-19. 许可证：Apache-2.0；版本5.9.3，配合vue-tsc 3.4.1（MIT）进行类型检查；使用文件：src/ui/tsconfig.json；未复制或修改源码。",
        "Vitest. Vitest Documentation[EB/OL]. https://vitest.dev/，访问日期2026-12-19. 许可证：MIT；版本5.1.2；使用文件：src/ui/src/stores/scene.test.ts；jsdom 31.3.0（MIT）提供测试DOM环境；未复制或修改源码。",
        "pnpm. Fast, disk space efficient package manager[EB/OL]. https://pnpm.io/，访问日期2026-12-19. 许可证：MIT；用于安装前端依赖和管理pnpm-lock.yaml；未复制或修改源码。",
        "Blender Foundation. Blender Documentation[EB/OL]. https://docs.blender.org/，访问日期2026-12-19. Blender 5.3（GPL-3.0-or-later）仅作为离线建模与贴图烘焙工具，调用本人编写的assets/blender/make_model.py与prepare_vase.py生成/处理资源；程序运行时不链接Blender源码，未复制或修改Blender源码。",
        "原有第4页自制模型与贴图资源：assets/blender_model.obj及assets/blender_model_*.png由assets/blender/make_model.py在Blender 5.3中生成；未从网络下载第三方模型或纹理，不涉及第三方模型/纹理许可。",
    ]
    for index, reference in enumerate(references, start=1):
        report.reference(index, reference)

    # =========================== 八、课程学习总结 ===========================

    report.heading("八、课程学习总结", 1)
    summary_paragraphs = [
        "这次课程设计把课堂上分散的图形学知识串成了一条可运行、可验证的管线。以前理解"
        "投影只是乘一个矩阵，实际实现后才意识到模型变换、观察变换、投影、齐次裁剪、透视"
        "除法、背面剔除、深度测试和属性插值必须按严格顺序配合；坐标系、绕序、裁剪或深度"
        "处理上的错误，可能导致图元消失、翻转、纹理/光照异常或遮挡错误；本程序为静态"
        "确定性渲染，不涉及时间意义上的闪烁。尤其是齐次裁剪，"
        "不仅裁剪坐标，还必须同步插值世界坐标、法线和UV，否则被近平面切开的三角形即使"
        "还在屏幕上，也会丢失正确的光照和纹理。",
        "印象最深的一次集中修复涉及保存时序、OBJ法线接缝和裁剪后Flat纹理采样。前一个"
        "问题让我认识到“输入处理、渲染、保存”也是状态一致性的一部分，最终把保存请求"
        "延后到当前帧绘制完成；后两个问题让我理解了渲染顶点的拆分键和平面颜色取样位置"
        "会如何影响边界结果。把它们写成回归测试后，问题从“看起来不对”变成了可复现的"
        "数值或像素断言；后来自动化测试和golden基线帮我守住了修复结果。",
        "在工程实现上，我体会最深的是确定性和职责边界。程序不使用系统时间或不可复现的"
        "随机数决定画面，路径追踪按像素与子采样坐标初始化固定splitmix64流并在路径内顺序推进；在当前目标"
        "平台、构建和分辨率下同参数输出逐字节一致（由确定性单元测试与golden基线验证），"
        "所以可以直接对像素缓冲区做断言；Rust保存唯一状态"
        "并完成所有图形算法，Vue只发送命令、显示RGBA帧并调用系统文件对话框，Tauri只做窗口、IPC、插件注册与Rust侧保存写盘，"
        "边界清晰后，无论换界面还是写测试都更容易定位问题。把旧的本地窗口迁移到Tauri + "
        "Vue虽然增加了工具链复杂度，但也让我熟悉了现代桌面应用的命令协议、Channel通信、"
        "前端测试和CI构建流程。",
        "当前作品仍有清楚的边界：OBJ只支持三角化或平面凸多边形，没有MTL多材质；光栅页"
        "没有抗锯齿、透明排序和阴影贴图；光线跟踪已加入透明折射、软阴影与路径追踪，但还没有"
        "景深、运动模糊、BVH、完整GGX/IBL和更完整的材质模型；CPU渲染在更高分辨率或更多"
        "物体时可能成为性能瓶颈，后续可以考虑BVH、空间划分、多线程或SIMD优化。若继续改进，"
        "我希望先完善模型材质和抗锯齿，再用基准数据评估优化效果。",
        "对课程和实践安排的建议是：可以在课堂中增加一次“从顶点到像素”的中间结果演示，"
        "展示一个三角形在裁剪、透视除法和深度测试前后的状态，帮助理解属性为什么要在"
        "齐次空间插值；实验和报告环节可以鼓励用不变量与自动化测试保护结果，而不仅依赖"
        "肉眼观察截图。另外，选题应尽早评估难度和时间预算；我曾尝试更复杂的自选题，"
        "发现实现难度和效果不理想后通过QQ向教师说明，教师回复“好的”同意回归默认题目，"
        "这让我学会了在兴趣、难度和可交付性之间做取舍。",
    ]
    for paragraph in summary_paragraphs:
        report.body(paragraph)
    chinese_count = len(re.findall(r"[\u4e00-\u9fff]", "".join(summary_paragraphs)))
    if chinese_count < 500:
        raise ValueError(f"课程学习总结汉字数为{chinese_count}，少于500")

    # =========================== 九、诚信声明 ===========================

    report.heading("九、诚信声明", 1)
    ai_clause = (
        "AI辅助工具使用情况已如实说明"
        if AI_DECLARATION_READY
        else "AI辅助工具使用情况见第七节"
    )
    report.body(
        "本人郑重声明：本报告及所提交程序均为本人独立完成，所有运行结果、代码统计和"
        "过程记录真实；引用的第三方代码、资料和资源均已注明来源，"
        + ai_clause
        + "。本人能够解释并演示全部核心实现，愿意接受代码走查。如有组队分工、"
        "抄袭、代做、伪造或隐瞒，愿按课程考核规定承担责任。"
    )
    report.right_body(
        "学生签名：________________        日期：________年____月____日"
    )

    # =========================== 附：提交前自查清单 ===========================

    report.heading("附：提交前自查清单", 1)
    checklist = [
        ["☑", "程序在干净环境中可按说明编译、运行，资源和依赖齐全。"],
        ["☑", "功能清单、运行截图、核心算法说明和代码能够逐项对应。"],
        ["☑", "至少3个真实问题记录完整，包含尝试方案、最终验证和耗时。"],
        ["☑", "封面与正文的时间、代码统计一致，开发日志和版本证据真实。"],
        ["☑", "全部程序、报告和过程材料均由本人独立完成，未组队、分工开发或共享核心代码。"],
        ["☑", "第三方代码、参考资料和AI工具使用情况均已如实声明。"],
        ["☑", "已删除填写提示和无关空行，图表编号连续，表格未越界或断行混乱。"],
        ["☑", "诚信声明已手写签名，PDF和RAR命名、提交位置符合任务书要求。"],
    ]
    report.add_table(
        "表A-1 提交前自查清单",
        ["确认", "自查事项"],
        checklist,
        [1.3, 14.7],
        center_columns={0},
    )
