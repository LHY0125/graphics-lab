# 图形学绘制实验台（自编 CPU 光栅化 + 光线跟踪）

课程《计算机图形学》任务书第 (1) 类「小型图形绘制程序」的自编实现，
覆盖 14 项要求：基本图元、二维/三维变换、直线裁剪、模型读取、观察与投影、
消隐、光照、纹理、光线跟踪与阴影。

窗口只负责显示本项目计算出的像素：Tauri 提供桌面外壳，Vue 负责面板与文字，
Canvas 只调用 `putImageData` 上传 Rust 生成的 RGBA 帧。光栅化、裁剪、着色、
纹理采样和光线跟踪全部为手写 Rust CPU 代码，不使用 WebGL/WebGPU、图形 API、
游戏引擎或 GPU 管线。Tauri 和 Vue 只负责窗口、控件，以及把 Rust 算出的 RGBA 像素帧用 `putImageData` 显示到 Canvas 上。

## 运行截图

Tauri + Vue 八页真实界面（1800×1200 物理像素，对应 1440×960 逻辑窗口）：

| 图元 | 二维变换 | 直线裁剪 |
| :---: | :---: | :---: |
| <img src="docs/assets/tauri/1-primitives.png" width="300" alt="图元"> | <img src="docs/assets/tauri/2-transforms.png" width="300" alt="二维变换"> | <img src="docs/assets/tauri/3-clipping.png" width="300" alt="直线裁剪"> |

| 三维模型 | 光照 | 纹理 |
| :---: | :---: | :---: |
| <img src="docs/assets/tauri/4-model.png" width="300" alt="三维模型"> | <img src="docs/assets/tauri/5-lighting.png" width="300" alt="光照"> | <img src="docs/assets/tauri/6-textures.png" width="300" alt="纹理"> |

| 光线跟踪 | 图形真实感 |
| :---: | :---: |
| <img src="docs/assets/tauri/7-raytrace.png" width="300" alt="光线跟踪"> | <img src="docs/assets/tauri/8-overview.png" width="300" alt="图形真实感"> |

截图由 `docs/qa/capture_ui.mjs` 通过 WebView2 CDP 从真实 Tauri 窗口捕获。
原生 `PrintWindow` 在 125% DPI 下只得到左侧裁切图，因此不作为报告截图来源。

## 运行

```powershell
cd src
$env:CARGO_TARGET_DIR = Join-Path $env:LOCALAPPDATA "graphics-lab-target"
pnpm install
pnpm tauri dev            # 开发
pnpm tauri build          # Windows 安装包/可执行文件
```

中文仓库路径会让 MinGW `dlltool` 失败；构建和运行必须使用 ASCII
`CARGO_TARGET_DIR`。Tauri 需要 WebView2 运行时（Windows 10/11 通常自带）。

八页对应数字键 `1`–`8`；右侧面板提供全部可调参数（第8页为固定四阶段展示）：

- 二维：旋转、中心 X/Y、平移 X/Y、缩放 X/Y、双向错切（X←Y、Y←X）、
  X/Y 轴镜像、本页重置。
- 三维：一点/两点/三点透视/正交、观察相机（偏航/俯仰/距离/FOV）、背面剔除、
  Z 缓冲、反向绘制、旋转 XYZ、平移 XYZ、变换中心 XYZ、非均匀缩放 XYZ、错切、
  三轴镜像、打开 OBJ、对齐投影轴、本页重置；切换投影会加载对应相机并对齐模型旋转。
- 直线裁剪：Cohen–Sutherland / Liang–Barsky。
- 光照：Flat / Gouraud / Phong 三种固定对照。
- 纹理：颜色棋盘、正弦凹凸、环境反射三种固定对照。
- 光追：Whitted/路径追踪双模式、硬/软阴影（软阴影需阴影采样数>1）、透明折射与递归反射、每轴 1—4 超采样、重新渲染。
- 图形真实感：同一花瓶、同一相机，依次展示 Model 线框、Model+Shading、
  Model+Shading+Textures、Model+Shading+Textures+Shadow 四阶段。

快捷键：`1`–`8` 切页，`P` 切换投影（加载对应相机并对齐模型轴），`Shift+1/2` 光追阴影/反射，
`Shift+5/6/7` 三轴镜像，`C/Z/R` 剔除/深度/反向绘制，`T` 裁剪算法，
`S` 保存当前视口 PNG。输入框聚焦时全局快捷键暂停。

`S` 或右上角“保存 PNG”会由 Vue 打开系统保存对话框，Rust 重新渲染当前页并写出
PNG，不依赖前端 Canvas 导出。

## 页面与要求对应

| 页 | 内容 | 对应要求 |
| --- | --- | --- |
| 1 | Bresenham 直线、中点圆、边函数三角形 | 1 |
| 2 | 平移/缩放/旋转/镜像/错切，绕任意中心复合 | 2、3 |
| 3 | Cohen–Sutherland 与 Liang–Barsky 对照 | 6 |
| 4 | Blender 模型（OBJ + 基色/法线/AO/粗糙度/金属度/自发光）、四种投影、消隐 | 4、5、7、8、9、10 |
| 5 | 同一球体的 Flat / Gouraud / Phong 三种着色 | 11 |
| 6 | 颜色棋盘、正弦高度场凹凸、环境反射三种纹理 | 12 |
| 7 | 光线跟踪：Whitted/路径追踪、硬/软阴影、透明折射、全局光照与超采样 | 13、14（扩展） |
| 8 | 同一 Poly Haven 花瓶的四阶段图形真实感串联：线框 → Phong → PBR → 地面投影阴影 | 综合展示 |

## 无窗口回归

```powershell
cargo run -p graphics-lab-core --bin graphics-lab-shot --release -- --shot --out-dir target/phase6-shot
```

输出八页视口 PPM 到 `target/phase6-shot`：普通页 1005×726，光追页 1005×717。

与 `docs/qa/golden/` 比较：

```powershell
python docs/qa/compare_shot.py --current target/phase6-shot --viewport
```

`--shot` 只用于算法回归，不再生成带面板的完整 UI；完整界面截图由
`docs/qa/capture_ui.mjs` 捕获。

## Blender 模型资产

F4 读取 Blender 5.3 生成的模型与贴图：

```powershell
blender -b -P assets/blender/make_model.py
```

脚本完成建模、倒角、UV Smart Project、高模细分/位移、低模 OBJ 导出，以及
512×512 基色/法线/AO/粗糙度/金属度/自发光 PNG。OBJ 和 PNG 通过
`include_str!`/`include_bytes!` 编译进可执行文件，运行时不需要外部资产。

| 文件 | 用途 |
| --- | --- |
| `assets/blender/make_model.py` | 可复现的 Blender 建模脚本 |
| `assets/blender_model.blend` | Blender 源场景 |
| `assets/blender_model.obj` | 运行时三角网格（含 `vt`/`vn`） |
| `assets/blender_model_*.png` | 基色、法线、AO、粗糙度、金属度、自发光贴图 |
| `assets/antique_vase.obj` / `antique_vase_wireframe.obj` | 第8页 Poly Haven CC0 花瓶完整网格与稀疏线框笼 |
| `assets/antique_vase_*.png` | 第8页花瓶基色、法线、AO、粗糙度、金属度贴图 |
| `assets/blender/prepare_vase.py` | 从下载的 Poly Haven 花瓶 Blend 导出运行时 OBJ 与线框笼 |
| `assets/blender/ANTIQUE_CERAMIC_VASE_01.txt` | 花瓶来源、许可证与修改记录 |

## 代码结构

```text
src/
├─ src-core/                 # Rust 核心库（无窗口依赖）
│  ├─ src/app.rs             # 渲染状态、变换、光追缓存
│  ├─ src/core/              # CoreSession、Command、Snapshot、Frame
│  ├─ src/scene/             # 八页视口场景
│  ├─ src/render/            # 画布、光栅化、着色、纹理、光追
│  ├─ src/geometry/          # 二维裁剪/仿射、三维矩阵/投影
│  ├─ src/model/             # OBJ 读取、属性补全、球体
│  └─ src/bin/shot.rs        # 八页视口 PPM 回归
├─ src-tauri/                # Tauri 2 命令、Channel、dialog插件注册与PNG写盘
└─ ui/                       # Vue 3 + Vite + TypeScript 界面
```

Rust 是唯一状态源：Vue 只发送 `Command`、显示 `Snapshot` 和 RGBA 帧，不复制
矩阵、裁剪、光照或光追逻辑。

## 构建与测试

```powershell
cargo test -p graphics-lab-core          # 86 项 Rust 单元测试
cargo clippy -p graphics-lab-core --all-targets -- -D warnings
cargo fmt --all --check
cargo check -p graphics-lab-tauri

cd src
pnpm --dir ui run test:unit              # 8 项 Vitest
pnpm --dir ui build
pnpm tauri build                         # release 安装包
```

GitHub Actions 工作流位于 `.github/workflows/ci.yml`，在 `windows-latest` 上运行
前端单测/构建、Rust 核心测试、库 Clippy、Tauri 编译检查与八页 golden 对比。
推送 `v*` tag（或手动触发）会运行 `.github/workflows/release.yml`，编译 Tauri
release 并创建 GitHub Release，附带 NSIS 安装包与 release 可执行文件。当前最新发布为
[`v0.3.0`](https://github.com/LHY0125/graphics-lab/releases/tag/v0.3.0)，包含
`Graphics.Lab_0.3.0_x64-setup.exe`、`graphics-lab-tauri.exe` 与便携版
`graphics-lab-windows-x64-portable.zip`（解压后包含可执行文件和 `WebView2Loader.dll`）。

## 文档与报告

- `docs/《计算机图形学》课程考查任务书.docx`：题目与分档要求。
- `docs/计算机图形学考查报告模板（最终）.docx`：新版九章报告模板。
- `docs/计算机图形学考核报告-刘航宇-小型图形绘制程序.docx` / `.pdf`：按新版模板生成的课程报告。
- `docs/build_report.py`：报告生成入口，调用 `docs/scripts/report/`，通过 Word COM
  嵌入 SVG 流程图、更新页码并导出 PDF；依赖 python-docx、Pillow、PyMuPDF、pywin32 与本机 Word。
- `docs/scripts/count_code.py`：分开统计 Rust 端与前端 GUI 端有效代码行数。
- `docs/archive/report-old/`：旧版报告模板、旧报告 DOCX/PDF、代码插入文档与旧生成脚本归档。
- `docs/光追扩展实现报告.md`：折射/透明、软阴影、全局光照/路径追踪的实现方案与落地记录。
- `docs/assets/tauri/`：八页 Tauri + Vue 真实界面截图，是报告 UI 图的唯一来源。
- `docs/assets/report/`：报告流程图源文件（`.drawio`）与导出的
  `.drawio.svg`；旧报告截图已删除，UI 截图统一使用 `docs/assets/tauri/`。

注：任务书的「成绩上限」指该类最好成绩，完成质量不足仍会降级。本实现在第7页
扩展了透明/折射、软阴影与路径追踪/全局光照（默认仍为 Whitted + 硬阴影基线）；
光栅化页面尚未加入抗锯齿，模型管线仍未支持 MTL 多材质，也尚未实现景深、运动模糊与 BVH。

## 许可证

本项目原创源代码、构建配置与项目文档采用 [GPL-3.0-or-later](LICENSE) 许可证。

- `docs/《计算机图形学》课程考查任务书.docx`、`docs/计算机图形学考查报告模板（最终）.docx`
  等课程提供材料不在本项目许可证覆盖范围内。
- `assets/blender/antique_ceramic_vase_01.blend` 等 Poly Haven Antique Ceramic Vase 01
  资源遵循 CC0 1.0，来源与修改记录见 `assets/blender/ANTIQUE_CERAMIC_VASE_01.txt`。
- Cargo/pnpm 第三方依赖继续遵循各自许可证，详见依赖包与课程报告 7.2。
