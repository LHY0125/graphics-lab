# Repository Guidelines

## Project Overview

河南理工大学《计算机图形学》课程考查的「小型图形绘制程序」（任务书第 (1) 类，
自编实现），覆盖任务书 14 项：基本图元、二维/三维变换、直线裁剪、模型读取、
观察与投影、消隐、光照、纹理、光线跟踪与阴影。

当前为 **Phase 5 完成态**：

- Rust 2021 核心库 `graphics-lab-core` 负责全部几何、裁剪、光栅化、光照、
  纹理与光追；**没有 `minifb`、没有旧 Rust 位图 UI、没有字体图集**。
- Tauri 2 桌面外壳 + Vue 3 + TypeScript + Vite 负责窗口、页签、面板、参数与状态。
- Vue 只用 Canvas `putImageData` 上传 Rust 发来的 RGBA 帧；不使用 WebGL、
  WebGPU、Three.js 或 Canvas 2D 图元绘制。
- 七页真实界面截图在 `docs/assets/tauri/`；报告正文与截图迁移属于 Phase 6。

## Architecture & Data Flow

```text
Vue 控件 / 数字键
  → invoke("snapshot" | "dispatch" | "dispatch_and_render")
  → Tauri 命令（src/src-tauri/src/lib.rs）
  → CoreSession（src/src-core/src/core/）
  → App 状态 + scene::render_viewport（src/src-core/src/app.rs + src/scene/）
  → Canvas RGBA / PNG
  → Channel<ArrayBuffer> 16 字节头 + RGBA8
  → Vue Viewport putImageData
```

关键约定：

- **Rust 是唯一状态源**：投影、变换、裁剪算法、消隐、光追参数和缓存都在
  `App`/`CoreSession`；Vue 只保存 `Snapshot` 用于显示控件。
- `dispatch_and_render` 在 `spawn_blocking` 中执行；`frame_id` 用于丢弃旧帧，
  旧帧不得覆盖新帧。
- `Frame`：`GLF2` + `u16 width` + `u16 height` + `u8 format` + `u8 page` +
  `u16 reserved` + `u32 frame_id`（16 字节小端头）+ RGBA8。
- 普通页视口 `1005×726`；光追页 `1005×717`（容器逻辑高度略小）。
- `--shot` 只输出七页视口 PPM，用于算法回归；不再生成完整 UI。
- 保存 PNG 由 Rust 重新渲染当前页并写文件，路径来自 Tauri 保存对话框。
- 七页截图由 `docs/qa/capture_ui.mjs` 通过真实 WebView2 CDP 捕获；原生
  `PrintWindow` 在 125% DPI 下会裁掉右侧面板，不作为报告截图来源。

依赖方向：`ui(Vue) → src-tauri → core → scene → render/geometry/model`。
`render`、`geometry`、`model` 不反向依赖 Tauri 或 Vue。

## Key Directories


| 路径                           | 作用                                                                |
| -------------------------------- | --------------------------------------------------------------------- |
| `src/src-core/src/app.rs`      | `App` 渲染状态、投影、二维/三维变换、光追缓存                       |
| `src/src-core/src/core/`       | `CoreSession`、`Command`、`Snapshot`、`Frame`、`RenderResult`、统计 |
| `src/src-core/src/scene/`      | 七页视口场景：图元、变换、裁剪、模型、光照、纹理、光追              |
| `src/src-core/src/render/`     | `canvas`、`pipeline`、`shade`、`texture`、`raytrace`                |
| `src/src-core/src/geometry/`   | `geom2d`（裁剪/仿射）、`geom3d`（矩阵/LookAt/投影）                 |
| `src/src-core/src/model/`      | OBJ 解析、属性补全、程序化球体                                      |
| `src/src-core/src/bin/shot.rs` | `--shot` 七页视口 PPM                                               |
| `src/src-tauri/`               | Tauri 2 命令、Channel、保存对话框、窗口配置                         |
| `src/ui/`                      | Vue 3 界面、store、组件、七个页面面板、Vitest                       |
| `assets/`                      | Blender 模型/贴图、程序图标、建模脚本                               |
| `docs/qa/`                     | golden 视口基线、比较脚本、生成脚本、UI 捕获脚本                    |
| `docs/assets/tauri/`           | 七页真实 Tauri + Vue 截图                                           |
| `docs/report/`                 | 报告生成模块；Phase 6 更新正文与截图                                |

## Development Commands

```powershell
# 全部 Rust 测试（66 项）
cargo test -p graphics-lab-core

# 前端单测（7 项）与构建
cd src
pnpm --dir ui run test:unit
pnpm --dir ui build

# 开发运行
$env:CARGO_TARGET_DIR = Join-Path $env:LOCALAPPDATA "graphics-lab-target"
pnpm tauri dev

# release 安装包 / 可执行文件
pnpm tauri build

# 七页视口 PPM 回归
cargo run -p graphics-lab-core --bin graphics-lab-shot --release -- --shot --out-dir target/phase6-shot
python docs/qa/compare_shot.py --current target/phase6-shot --viewport
```

中文仓库路径会让 MinGW `dlltool` 失败；Tauri 构建/运行必须设置 ASCII
`CARGO_TARGET_DIR`。默认产物在
`target/graphics-lab-tauri/release/graphics-lab-tauri.exe`（相对 CARGO_TARGET_DIR）。

## Code Conventions & Common Patterns

- **Rust**：edition 2021；注释用中文，公开项写文档注释；模块职责单一。
  - `app.rs` 只管状态与变换，`scene/` 只管视口画面，`core/` 只管协议/会话，
    `render/` 只管像素与算法，`geometry/`/`model/` 只管数学与网格。
  - 渲染函数通过参数接收 `DrawOptions`、`Material`、`Light` 等，不读全局可变状态。
  - 无随机性：同参数、同尺寸输出应逐字节一致。
  - 坐标：左上角原点、y 向下；颜色 `0x00RRGGBB`；深度在 NDC `[-1,1]`，越小越近。
  - 二维按列向量复合；`about(pivot)` 表示绕任意点应用当前变换。
  - 三维顺序固定：模型 → LookAt → 投影 → 齐次裁剪 → 透视除法 → 剔除/深度 → 填充。
  - 属性随裁剪插值，屏幕空间按 `1/w` 透视校正。
- **Vue/TS**：
  - 组件只发 `Command`，不改矩阵/像素；页面状态来自 `Snapshot`。
  - 颜色、间距、圆角集中在 `styles/tokens.css`；页面元数据在 `config/pages.ts`。
  - 全局快捷键在 `lib/keyboard.ts`；输入框 `input/textarea/select/contenteditable`
    聚焦时禁用。
  - 不在 Vue 里实现任何图形算法，不调用 Canvas 2D 绘制图元。
- **错误处理**：Tauri 命令返回 `Result<_, String>`；前端显示 `errorText`；
  保存失败不得清空上一帧。

## Important Files


| 文件                                  | 职责                                                      |
| --------------------------------------- | ----------------------------------------------------------- |
| `src/src-core/src/core/mod.rs`        | `CoreSession`、命令分发、快照、帧生成、PNG 保存           |
| `src/src-core/src/core/frame.rs`      | 16 字节头 + RGBA 帧协议与 `RenderResult`                  |
| `src/src-core/src/app.rs`             | 唯一渲染状态、变换矩阵、光追缓存                          |
| `src/src-core/src/scene/mod.rs`       | `render`/`render_viewport`、视口裁切、网格/相机辅助       |
| `src/src-core/src/render/pipeline.rs` | 齐次裁剪、透视校正、背面剔除、Z 缓冲、着色                |
| `src/src-core/src/render/raytrace.rs` | 球体/平面求交、硬阴影、递归反射、超采样                   |
| `src/src-tauri/src/lib.rs`            | `snapshot`、`dispatch`、`dispatch_and_render`、`save_png` |
| `src/src-tauri/tauri.conf.json`       | 窗口、`frontendDist`、标识符                              |
| `src/ui/src/App.vue`                  | 页签、视口、面板、键盘、保存入口                          |
| `src/ui/src/stores/scene.ts`          | 命令、快照、旧帧丢弃、忙碌/错误状态                       |
| `src/ui/src/lib/backend.ts`           | Tauri Channel 与 PNG 保存封装                             |
| `src/ui/src/lib/keyboard.ts`          | 数字键、P、Shift 组合、2D/3D 变换键映射                   |
| `docs/qa/compare_shot.py`             | 视口 golden 比较                                          |
| `docs/qa/capture_ui.mjs`              | 七页真实 WebView2 截图                                    |
| `docs/qa/golden/`                     | `primitives`…`raytrace` PNG 与 `golden.sha256`           |

## Runtime/Tooling Preferences

- **OS**：Windows 10/11；需要 WebView2 运行时。
- **Rust**：`rustc 1.99.1`；核心默认不依赖窗口库；Windows 资源构建需要
  `windres` 在 PATH。
- **Tauri**：2.13.1；`@tauri-apps/cli` 由 `src/package.json` 锁定；
  `src/src-tauri` 依赖 `graphics-lab-core`。
- **Node/前端**：Node 24 + pnpm 12；Vue 3.5、Vite 8、TypeScript 5.9、
  Vitest 5 + jsdom；锁文件为 `src/pnpm-lock.yaml`。
- **Python**：项目使用的 uv 虚拟环境（Pillow、python-docx、PyMuPDF、pywin32）用于 golden 与报告；用 `uv run python` 或该环境的 `python` 调用。
- **Blender**：5.3，Scoop 提供；仅重建模型资产时需要。

## Testing & QA

- **Rust**：`cargo test -p graphics-lab-core`，当前 **66 项**。
  覆盖矩阵、裁剪、光栅化、OBJ 解析、着色、纹理、光追、场景、PNG 写盘。
- **前端**：`pnpm --dir ui run test:unit`，当前 **7 项**；覆盖页/命令映射、
  旧帧丢弃、快捷键、输入框保护和 PNG 保存调用。
- **静态检查**：`cargo clippy -p graphics-lab-core --all-targets -- -D warnings`、
  `cargo fmt --all --check`、`cargo check -p graphics-lab-tauri`、
  `pnpm --dir ui build`。
- **算法回归**：`--shot` 七页与 `docs/qa/golden/` 逐字节比较；无容差。
  修改场景算法时先跑测试，再跑比较；有意改画面时用
  `python docs/qa/make_golden.py --source <dir> --viewport` 更新基线并提交。
- **UI 验证**：启动真实 Tauri 窗口，检查七页、面板、保存对话框；截图用
  `docs/qa/capture_ui.mjs`（需 `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS= --remote-debugging-port=9222`）。
- **性能基线**：Phase 0 流式 Channel 40.2 FPS；release 光追页约 429.6 ms /
  9,374,130 条光线（当前机器）。
- **无覆盖率门禁**：不要编造覆盖率数字；新逻辑补针对性测试。

## Boundaries

- `docs/` 下课程下发的任务书 DOCX 保持原样；报告正文、模板、封面修改需按
  用户要求进行，Phase 6 才更新报告截图与正文。
- 报告公式必须使用 Word OMML 公式对象，不用纯文本上下标。
- 修改报告后运行 `python docs/build_report.py`，用 Word COM 更新目录并导出 PDF；
  脚本检查目录是否为 1 页。
- `*.ppm`、`target/`、`node_modules/`、`dist/` 为生成物；截图入库放
  `docs/assets/tauri/`。
- 不把 `minifb`、旧 `ui` 或字体图集重新引入；不得用 WebGL/Canvas 2D
  绕过 Rust 算法。
- 提交信息用中文 conventional style（`feat:`、`fix:`、`refactor:`、`chore:`）。

## Phase Status

- Phase 0：Tauri/Vue + Channel + 窗口捕获验证完成。
- Phase 1：核心包抽取、golden 基线完成。
- Phase 2：视口场景拆分完成。
- Phase 3：CoreSession/命令/真实帧完成。
- Phase 4：七个 Vue 面板、store、完整快捷键、Vitest 完成。
- Phase 5：保存 PNG、七页 UI 截图、release 构建、删除旧 UI/minifb 完成。
- Phase 6：硬编码治理、README/AGENTS 与报告正文/截图收尾。
