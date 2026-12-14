# Repository Guidelines

> **Scope:** `graphics-lab-tauri` worktree, branch `feature/tauri-vue-ui`.
> **Current state:** Rust 2021 + `minifb` CPU renderer, **67 inline Rust tests**.
> **Planned, not implemented:** Tauri 2 + Vue 3 migration in `docs/Tauri-Vue迁移计划.md`.
> Do not assume `src/src-core/`, `src/src-tauri/`, `src/ui/`, `package.json`, or any Tauri dependency exists yet. Current `src/` is the source of truth.

## Project Overview

河南理工大学《计算机图形学》课程考查的「小型图形绘制程序」（任务书第 1 类，自编实现）。
覆盖任务书 14 项：基本图元、二维/三维变换、直线裁剪、模型读取、观察与投影、消隐、光照、纹理、光线跟踪与阴影。

当前实现要点：

- Rust 2021，纯 CPU 软件光栅化 + 光线跟踪；**没有 GPU、OpenGL、DirectX、WebGL 或游戏引擎**。
- `minifb 0.29` 只负责窗口、键盘事件和 `update_with_buffer`；不参与任何绘制算法。
- 七个中文页面，逻辑布局 960×640，按 `UI_SCALE = 1.5` 绘制到 1440×960 物理像素；启动时声明 DPI 感知。
- 模型与贴图在编译期嵌入可执行文件，运行时不依赖 `assets/` 目录。
- `--shot` 不创建窗口，直接输出七页 PPM，供报告和回归使用。
- 报告、任务书和迁移计划都在 `docs/`；课程下发的 DOCX 是只读输入。

**迁移状态：** `docs/Tauri-Vue迁移计划.md` 是已确认方向的计划，但 Phase 0 尚未开始。迁移目标是 Tauri 2 + Vue 3 + TypeScript + Vite + pnpm：Vue 只做界面/控件/像素显示，Rust 继续做全部图形算法与唯一状态源。当前代码仍按 minifb 架构维护；不要提前把文件搬到计划中的 `src/src-core/`、`src/src-tauri/`、`src/ui/` 结构。

## Architecture & Data Flow

### Current (minifb)

```text
main.rs (window / --shot)
  → ui::app::App::update(&Window)       # 键位 → 状态
  → ui::app::App::render()              # F7 光追缓存 + 页面绘制
  → ui::pages::draw(&mut App)           # 七个页面、面板、文字
  → render::{canvas,pipeline,shade,texture,raytrace}
  → geometry::{geom2d,geom3d} / model::mesh
  → Canvas.pixels (Vec<u32>, 0x00RRGGBB)
  → Window::update_with_buffer(...)     # 或 Canvas::save_ppm(...)
```

- `src/main.rs`：入口、窗口循环、`--shot`、保存时序、Win32 DPI/图标 FFI。
- `src/ui/app.rs`：`App` 持有画布、光栅化器、模型/球体、页面、投影、二维/三维变换、开关和光追缓存；是唯一运行时状态源。
- `src/ui/pages.rs`：按 `App::mode` 画七页画面、右侧面板、页眉页脚、网格与文字。
- `src/ui/font.rs` + `font_data.rs`：Noto Sans SC 离线位图字体；正文 16px、标题 24px，缺字退化为空白。
- `src/render/canvas.rs`：逻辑坐标缩放、像素缓冲、基本图元、alpha 混合、PPM。
- `src/render/pipeline.rs`：齐次裁剪 → NDC → 背面剔除 → Z 缓冲 → 着色/纹理填充。
- `src/render/shade.rs`：Blinn–Phong / PBR、法线贴图、AO、粗糙度、金属度、自发光。
- `src/render/texture.rs`：PNG 解码、UV 环绕、双线性采样。
- `src/render/raytrace.rs`：球体/平面求交、硬阴影、递归反射、超采样。
- `src/geometry/geom2d.rs`：矩形、Cohen–Sutherland、Liang–Barsky、3×3 仿射。
- `src/geometry/geom3d.rs`：4×4 变换、法线逆转置、LookAt、正交/透视投影。
- `src/model/mesh.rs`：OBJ（`v/vt/vn`、负索引）、属性补全、程序化球体。

依赖方向：`ui → render → geometry/model`；`geometry` 与 `model` 不反向依赖。`ui::app` 与 `ui::pages` 是界面层内的双向引用。

### Planned (Tauri + Vue)

```text
Vue panels/controls → Tauri command → Rust CoreSession
Rust CoreSession → scene/viewport renderer → RGBA Frame
Rust → IPC Channel<ArrayBuffer> (raw bytes) → Vue Viewport
Vue Viewport → canvas.putImageData only
```

关键边界：

- Rust 是唯一状态源；Vue 只保存用于控件的 `Snapshot`，不重算矩阵/光照/裁剪。
- 所有图形像素由 Rust 生成；Vue 不得用 Canvas 2D 图元、WebGL、Three.js 画必做内容。
- 帧传输计划使用 Tauri 2 `Channel<ArrayBuffer>` 与 `tauri::ipc::Response::new(bytes)`；Phase 0 先做带宽基准。
- 计划移位键：`1`–`7` 切页，`P` 循环投影，`Shift+1/2` 光追开关，`Shift+5/6/7` 三轴镜像；输入框聚焦时禁用全局快捷键。
- 计划目录：`src/src-core/`（Rust 核心）、`src/src-tauri/`（Tauri）、`src/ui/`（Vue）。当前均不存在。

## Key Directories

| Path | Purpose |
|---|---|
| `src/` | 当前 Rust crate；`main.rs` 入口，`ui/` 界面，`render/` 管线，`geometry/`/`model/` 数学与网格 |
| `src/ui/` | `App` 状态与键位、七页像素 UI、字体图集 |
| `src/render/` | 画布、光栅化、着色、纹理、光追；不依赖 `ui` |
| `src/geometry/` | 二维/三维数学；不依赖 `render`/`ui` |
| `src/model/` | OBJ 解析、法线补全、程序化球体 |
| `assets/` | 嵌入的 OBJ/PNG、字体图集、Windows 图标、Blender/图标/字体生成脚本 |
| `docs/` | 任务书、报告生成脚本、报告资产、迁移计划、历史审查记录 |
| `docs/report/` | 报告构建拆分：`builder.py`、`content.py`、`code_blocks.py`、`omml.py`、`export.py` |
| `docs/assets/report/` | 报告插图与 `.drawio`/`.drawio.svg` 流程图 |
| `target/` | Cargo 生成物；`*.ppm` 也是生成物，均被 `.gitignore` 忽略 |

## Development Commands

### Current Rust app

```bash
cargo run --release                 # 1440×960 交互窗口，F1–F7 切页
cargo run --release -- --shot       # 输出七页 PPM 到当前目录
cargo test                          # 67 项内联单测
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

### Asset/report scripts

使用项目 `uv_env` Python（Pillow、python-docx、PyMuPDF、pywin32 已安装）；裸 `python` 可能没有这些包。

```powershell
# 以本机路径为例；换机器时改为自己的 uv_env Python
$PY = "D:/settings/Language/Python/venvs/uv_env/Scripts/python.exe"

& $PY assets/make_font.py          # 改 UI 文案后重新生成字体
& $PY assets/make_icon.py          # 重新生成 Windows 图标
& $PY docs/build_report.py         # 重建报告 DOCX/PDF（Word COM）

blender -b -P assets/blender/make_model.py   # 重新生成 F4 OBJ/PNG/BLEND
```

### Planned (not yet available)

```bash
cd src && pnpm tauri dev            # 计划中的 Tauri + Vue 开发命令
cd src && pnpm tauri build          # 计划中的 Windows 打包
```

当前没有 `package.json`、`pnpm-lock.yaml`、`src-tauri/` 或 Vue 源码；不要把这些命令当成现有工作流。

## Code Conventions & Common Patterns

### General

- 注释用中文，解释「为什么」；模块与公开项写文档注释。
- 模块职责单一：`render::canvas` 只管像素/缩放/图元，`geometry` 只管数学，`pipeline` 只管光栅化，`shade` 只管光照/纹理，`raytrace` 只管求交，`ui::app` 只管状态/输入，`ui::pages` 只管画面。
- 命名：Rust 模块/函数 `snake_case`，类型/枚举 `PascalCase`；测试函数描述行为；Vue 组件计划用 `PascalCase`。
- 依赖通过参数显式传递（`DrawOptions`、`Material`、`Light` 等），渲染函数不读全局可变状态；计划中的 `Snapshot` 由 Tauri 命令层传入。
- 新增 crate 前先证明标准库做不到。当前直接依赖只有 `minifb`、`png`；不要无理由引入数学/图像/GUI 库。
- CLI 非法输入可以 `panic!`（单机离线工具）；文件写出返回 `io::Result`；交互保存失败用 `eprintln!` 后继续循环。
- 提交信息用中文 conventional style：`feat:`、`fix:`、`refactor:`、`chore:`、`docs:`。

### Geometry/render invariants

- 画布左上角为原点、y 向下；颜色 `0x00RRGGBB`；深度在 NDC 内 `[-1,1]`，越小越近。
- 二维矩阵按列向量约定复合；`about(pivot)` 表示绕任意点应用当前变换。
- 三维顺序固定：模型 → LookAt → 投影 → 齐次裁剪 → 透视除法 → 剔除/深度 → 填充。
- 世界坐标、法线、UV 随裁剪插值；屏幕空间按 `1/w` 做透视校正。
- 渲染无随机性：同参数、同尺寸输出必须逐字节一致；不要引入时间/随机噪声。
- `App` 是当前状态源；`pages` 读取状态，不复制变换逻辑。新增参数先加到 `App`，再在页面读取。

### UI/font/report

- 修改 `src/ui/pages.rs` 或 `src/main.rs` 的界面字符串后，必须运行 `assets/make_font.py`，再 `cargo fmt`；字体只覆盖扫描到的字符，缺字会显示空白。
- 不要手改 `src/ui/font_data.rs`、`assets/ui_font_*.bin`；它们是生成物。
- 报告公式必须使用 OMML，不要用纯文本上下标。
- 报告正文由 `docs/report/content.py` 生成；附录代码以 `docs/代码插入部分.docx` 为输入，由 `code_blocks.py` 校验顺序/行数并套 Rust 配色。
- 报告封面、模板 DOCX、课程任务书 DOCX 保持原样；按迁移计划，只改 Python 生成的正文/表格/图注/PDF。
- `docs/代码审查发现.md`、`docs/代码审查问题修复计划.md` 是历史记录；其中三个问题已修复，不要当成当前待办。

### Planned Tauri/Vue patterns

- Rust 负责算法与状态；Vue 只做控件、快捷键映射、状态展示和 `putImageData`。
- 禁止用 Canvas 2D 图元 API 画直线/圆/三角形/模型；禁止 WebGL/WebGPU/Three.js 参与必做算法。
- 命令/快照用 `serde` tagged enum；前端只发命令，不直接改像素/矩阵。
- 渲染用 `spawn_blocking`，单飞请求，`frame_id` 丢弃旧帧；不要阻塞 Tauri UI 线程。
- 硬编码治理在 Phase 6 统一做；迁移期间不要重构即将删除的旧 UI 面板常量。

## Important Files

| File | Why it matters |
|---|---|
| `src/main.rs` | 入口、`--shot`、窗口循环、保存时序、Win32 DPI/图标 |
| `src/ui/app.rs` | `App` 状态、七页分派、键位、二维/三维矩阵、光追缓存 |
| `src/ui/pages.rs` | 七页画面与当前像素 UI；改文案需重生成字体 |
| `src/ui/font.rs` / `font_data.rs` | 位图文字；后者生成，勿手改 |
| `src/render/pipeline.rs` | 裁剪/剔除/Z 缓冲/着色入口；渲染回归核心 |
| `src/render/shade.rs` | Blinn–Phong/PBR、法线/AO/粗糙度/金属度 |
| `src/render/raytrace.rs` | F7 光追、阴影、反射 |
| `src/model/mesh.rs` | OBJ 解析与法线补全；F4 资产入口 |
| `src/geometry/geom3d.rs` | 投影/相机/法线矩阵 |
| `Cargo.toml` / `build.rs` | 依赖、Windows 图标资源；当前只有 `minifb`/`png` |
| `assets/make_font.py` | 字体图集生成；扫描 `pages.rs` 与 `main.rs` |
| `assets/blender/make_model.py` | F4 模型/贴图/Blend 源 |
| `docs/build_report.py` | 报告入口；Word COM、PDF、目录页数检查 |
| `docs/Tauri-Vue迁移计划.md` | 迁移唯一权威计划；当前未开工 |
| `README.md` | 当前运行/构建说明；迁移后需同步更新 |

## Runtime/Tooling Preferences

- **Rust:** edition 2021；本机 `rustc 1.99.1`。Windows 构建/测试需要 `windres` 在 PATH（`build.rs` 链接图标；测试也会触发 build script）。
- **Window/UI (current):** `minifb 0.29`；Windows 原生窗口；不是 Web/Electron/Tauri。
- **Tauri/Vue (planned):** Tauri 2 + Vue 3 + TypeScript + Vite + pnpm；Windows 优先，使用系统 WebView2；CLI 计划作为 `src/package.json` 的 devDependency，当前机器没有全局 `cargo tauri`。
- **Node/pnpm:** 本机 Node 24.24、pnpm 12.29；未来前端统一 pnpm，不混用 npm/yarn。
- **Python:** 项目 `uv_env`（Python 3.14.10）已装 Pillow 13、python-docx、PyMuPDF、pywin32；裸 `python` 可能缺包。报告需要 Word COM（本机 Word 16）。
- **Blender:** 本机 5.3.1；`assets/blender/make_model.py` 与资产转换脚本需要 `blender` 在 PATH。
- **Platform:** Windows 10/11；当前 `windows_subsystem = "windows"`（非测试）且只做系统 DPI 感知。
- **Constraints:** 离线运行；不引入 GPU/图形 API；不把算法移植到 JS/WASM；不增加网络服务。

## Testing & QA

- **Framework:** Rust 内置测试；67 个 `#[test]` 全部内联在 `#[cfg(test)] mod tests`；没有 `tests/`、bench、CI 或覆盖率工具。
- **Run:** `cargo test`；提交前同时跑 `cargo clippy --all-targets -- -D warnings` 与 `cargo fmt --check`。
- **No coverage gate:** 不要编造覆盖率数字；新增逻辑补针对性的单元测试，尤其是退化输入、边界、错误路径。
- **Render changes:** `cargo test` + `--shot` 七页；同参数/同尺寸下应与改动前逐字节一致（有意改文案/布局时改为目视检查）；新页面必须目视检查。
- **Input/window changes:** 实际启动窗口并操作对应按键，不能只看编译通过；当前键位是 F1–F7，迁移计划改为 1–7。
- **Font changes:** 运行 `assets/make_font.py` 后检查缺字；字体缺字表现为空白，不是崩溃。
- **Report changes:** 运行 `docs/build_report.py`，由 Word COM 更新目录并导出 PDF；脚本要求目录 1 页；逐页检查页眉页脚、图表编号、公式；封面/模板不改。
- **Planned Tauri QA:** Phase 0 必须验证 `Channel<ArrayBuffer>` 原始字节、1005×726 帧率（30/60 FPS 基准）、Windows 窗口捕获是否黑屏；失败则记录手工截图方案。当前尚无 `pnpm test:unit`/Tauri build，不要声称已通过。
