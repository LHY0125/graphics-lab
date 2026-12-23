# Repository Guidelines

## Project Overview

河南理工大学《计算机图形学》课程考查的「小型图形绘制程序」（任务书第 (1) 类，
自编实现），覆盖基本图元、二维/三维变换、直线裁剪、模型读取、观察与投影、消隐、
光照、纹理、光线跟踪与阴影。

**当前实现（`main`）：**

- Rust 2021 核心库 `graphics-lab-core` 负责全部几何、裁剪、光栅化、光照、纹理与光追。
- Tauri 2 + Vue 3 + TypeScript + Vite 负责窗口、面板、文字、快捷键和像素显示。
- Vue 只用 Canvas `putImageData` 显示 Rust 的 RGBA 帧；不使用 WebGL、Canvas 2D 图元
  绘制、Three.js 或游戏引擎。
- **`feature/tauri-vue-ui` 是本次迁移的开发分支，其内容已合并到 `main` 并删除。**
  旧 `minifb` 位图窗口只存在于历史提交，不是当前实现；不要恢复 `minifb`、旧 `ui::pages`
  或字体图集。
- 八页报告截图和最终报告已按新版九章模板生成；报告构建使用 `docs/assets/tauri/` 的真实界面截图。

## Architecture & Data Flow

```text
Vue PageTabs / Panel / keyboard
  → invoke("snapshot" | "dispatch" | "dispatch_and_render")
  → src/src-tauri/src/lib.rs（Tauri commands，渲染用 spawn_blocking）
  → CoreSession（src/src-core/src/core/）
  → App 状态 + scene::render_viewport（app.rs + scene/）
  → Canvas（render/canvas.rs）
  → Frame：16 字节头 + RGBA8
  → tauri Channel<Response>/<ArrayBuffer>
  → Viewport.vue 的 putImageData
```

关键契约：

- **Rust 是唯一状态源**：页面、投影、二维/三维变换、裁剪算法、消隐开关和光追缓存都在
  `App`/`CoreSession`；Vue 只保存用于控件的 `Snapshot`，不复制矩阵或算法参数。
- 页面 ID 为 `0..=7`，界面标签为 `1..=8`；`App::mode` 与 `Snapshot.page` 使用 0 基。
- 第8页为固定的图形真实感四阶段展示：同一 Poly Haven CC0 花瓶模型、同一相机，
  依次展示线框、Phong 着色、PBR 纹理与地面投影阴影。
- `Command` 是 `kind` 标记的 camelCase JSON；当前有 SetPage、SetFlag、Set2d/3d、
  SetMirror2d/3d、SetRay、SetCamera、LoadObj、ResetPage、AlignProjection 等变体；
  SetRay 除 shadows/reflections/samples 外还支持 mode/refraction/ior/transmission/
  lightRadius/shadowSamples/pathDepth；ResetPage 只重置当前页。
- `Frame` 头为 `GLF2` + `u16 width` + `u16 height` + `u8 format` + `u8 page` +
  `u16 reserved` + `u32 frame_id`（小端，共 16 字节），后接 RGBA8。
- `dispatch_and_render` 在 `spawn_blocking` 中执行；前端用 `frame_id` 丢弃过期帧，
  旧帧不得覆盖新帧。
- 保存 PNG：Vue 只打开系统保存对话框，`save_png(path)` 在 Rust 中重新渲染当前页并由
  `Canvas::save_png` 写 8 位 RGB PNG；普通页 1005×726，光追页 1005×717。
- 视口尺寸、逻辑画布、面板和 `--shot` 页面清单集中在
  `src/src-core/src/config.rs`；不要在场景模块散落新的尺寸字面量。

依赖方向：

```text
src/ui (Vue) → src-tauri → core → scene → render/geometry/model
```

`render`、`geometry`、`model` 不反向依赖 Tauri 或 Vue。

## Key Directories

| 路径 | 作用 |
|---|---|
| `src/src-core/src/app.rs` | `App` 渲染状态、投影、二维/三维变换、光追缓存 |
| `src/src-core/src/config.rs` | 逻辑画布、视口、面板、光追尺寸、`SHOT_PAGES` |
| `src/src-core/src/core/` | `CoreSession`、`Command`、`Snapshot`、`Frame`、`RenderResult`、统计 |
| `src/src-core/src/scene/` | 八页视口：图元、变换、裁剪、模型、光照、纹理、光追、真实感 |
| `src/src-core/src/render/` | `canvas`、`pipeline`、`shade`、`texture`、`raytrace` |
| `src/src-core/src/geometry/` | `geom2d`（裁剪/仿射）、`geom3d`（矩阵/LookAt/投影） |
| `src/src-core/src/model/` | OBJ 解析、属性补全、程序化球体 |
| `src/src-core/src/bin/shot.rs` | `graphics-lab-shot --shot` 八页视口 PPM 回归 |
| `src/src-tauri/` | Tauri 2 命令、Channel、dialog插件注册、PNG写盘、窗口配置与 NSIS 打包 |
| `src/ui/` | Vue 3 界面、store、组件、八个页面面板、Vitest |
| `assets/` | Blender OBJ/贴图、图标、资产生成脚本 |
| `docs/qa/` | golden 基线、shot 比较/生成脚本、真实 UI 截图脚本 |
| `docs/assets/tauri/` | 八页真实 Tauri + Vue 截图；报告与 README 的唯一截图源 |
| `docs/assets/report/` | 报告流程图 `.drawio` 与用户导出的 `.drawio.svg` |
| `docs/scripts/report/` | 新版报告正文、Word 构建、代码块、OMML 公式、PDF 导出 |
| `docs/scripts/count_code.py` | Rust 端与前端 GUI 端有效代码行统计 |
| `docs/archive/report-old/` | 旧版报告模板、旧 DOCX/PDF、代码插入文档与旧生成脚本归档 |
| `docs/` | 课程任务书、报告模板、最终 DOCX/PDF、迁移记录 |

## Development Commands

所有 `pnpm` 命令从 `src/` 执行；`cargo` 命令从仓库根执行。

```powershell
# Rust 核心测试：86 项
cargo test -p graphics-lab-core

# 格式、静态检查、Tauri 编译检查
cargo fmt --all --check
cargo clippy -p graphics-lab-core --all-targets -- -D warnings
cargo check -p graphics-lab-tauri

# 前端测试（8 项）与类型检查/构建
cd src
pnpm --dir ui run test:unit
pnpm --dir ui build

# 开发窗口
$env:CARGO_TARGET_DIR = Join-Path $env:LOCALAPPDATA "graphics-lab-target"
pnpm install
pnpm tauri dev

# release 可执行文件 / NSIS 安装包
pnpm tauri build
pnpm tauri build --no-bundle

# 八页视口 PPM 回归
cd ..
cargo run -p graphics-lab-core --bin graphics-lab-shot --release -- --shot --out-dir target/phase6-shot
python docs/qa/compare_shot.py --current target/phase6-shot --viewport

# 报告 DOCX/PDF（需要 Word COM）
python docs/build_report.py
```

**Windows 约束：**

- 仓库路径含中文，MinGW `dlltool` 会失败；Tauri 构建/运行必须使用 ASCII
  `CARGO_TARGET_DIR`，例如 `Join-Path $env:LOCALAPPDATA "graphics-lab-target"`。
- 需要 `windres` 在 PATH；运行时需要 WebView2。
- 打包目标是 NSIS；生成的 setup 位于
  `target/graphics-lab-tauri/release/bundle/nsis/`（相对外部 `CARGO_TARGET_DIR`）。
- `target/`、`src/node_modules/`、`src/ui/node_modules/`、`src/ui/dist/` 和
  `src/src-tauri/gen/` 都是生成物，可重新生成。

## Code Conventions & Common Patterns

### Rust

- edition 2021；注释与文档注释用中文，公开项写文档注释；模块职责单一。
- `app.rs` 管状态/变换，`scene/` 管视口画面，`core/` 管协议和会话，
  `render/` 管像素与算法，`geometry/`/`model/` 管数学与网格。
- 渲染函数通过 `DrawOptions`、`Material`、`Light` 等参数接收依赖，不读全局可变状态。
- 同参数、同尺寸的输出必须确定；不要引入随机数、系统时间或线程顺序依赖。
- 坐标原点在左上角、y 向下；颜色 `0x00RRGGBB`；深度在 NDC `[-1,1]`，越小越近。
- 二维矩阵按列向量复合；`about(pivot)` 表示绕任意点应用当前变换。
- 三维顺序：模型 → LookAt → 投影 → 齐次裁剪 → 透视除法 → 剔除/深度 → 填充；
  属性随裁剪插值，屏幕空间按 `1/w` 透视校正。
- 奇数个镜像会翻转绕序；背面剔除必须使用 `mirror_flips_winding()` 的奇偶结果。
- `Frame`/`RenderResult` 的字段变化要同步 Rust、Vue `types.ts` 与 `Viewport.vue`。
- 错误返回 `Result<_, String>`；保存失败不得清空上一帧。

### Vue / TypeScript

- 组件只发 `Command`、显示 `Snapshot`/帧；不实现矩阵、裁剪、光照或光追逻辑。
- Canvas 只调用 `putImageData`，禁止 `lineTo`/`arc`/`fill`/`stroke` 画必做内容。
- 颜色、间距、圆角集中在 `src/ui/src/styles/tokens.css`；页面元数据和快捷键提示在
  `src/ui/src/config/pages.ts`。
- 组件在 `src/ui/src/components/`，八页面板在 `src/ui/src/pages/`；store 在
  `src/ui/src/stores/scene.ts`。
- 键盘映射集中在 `src/ui/src/lib/keyboard.ts`；输入框/textarea/select/
  contenteditable 聚焦时禁用全局快捷键。
- 数字键 `1`–`8` 切页；`P` 切投影；`Shift+1/2` 光追开关；
  `Shift+5/6/7` 三轴镜像；`S` 保存 PNG。
- 不在组件模板里写十六进制颜色或魔法间距；用 CSS 变量。

## Important Files

| 文件 | 职责 |
|---|---|
| `src/src-core/src/core/mod.rs` | `CoreSession`、命令分发、快照、帧生成、PNG 保存 |
| `src/src-core/src/core/command.rs` | 前端命令与字段枚举 |
| `src/src-core/src/core/state.rs` | `Snapshot`/变换/统计的 camelCase 序列化 |
| `src/src-core/src/core/frame.rs` | 16 字节帧协议与 `RenderResult` |
| `src/src-core/src/scene/mod.rs` | `render`/`render_viewport`、视口裁切、网格/相机辅助 |
| `src/src-core/src/render/pipeline.rs` | 齐次裁剪、透视校正、剔除、Z 缓冲、着色 |
| `src/src-core/src/render/raytrace.rs` | 球体/平面求交、硬/软阴影、递归反射、折射/透明、路径追踪、确定性采样 |
| `src/src-tauri/src/lib.rs` | `snapshot`、`dispatch`、`save_png`、`dispatch_and_render` |
| `src/src-tauri/tauri.conf.json` | 窗口、`frontendDist`、NSIS 与能力配置 |
| `src/ui/src/App.vue` | 页签、视口、面板、键盘、保存入口 |
| `src/ui/src/components/Viewport.vue` | 帧头解析与 `putImageData` |
| `src/ui/src/stores/scene.ts` | 命令、快照、忙碌/错误、旧帧丢弃、保存状态 |
| `src/ui/src/lib/backend.ts` | Tauri Channel 与 PNG 保存封装 |
| `src/ui/src/lib/keyboard.ts` | 数字键、P、Shift 组合、2D/3D 变换键映射 |
| `docs/qa/compare_shot.py` | 视口 golden 逐字节比较 |
| `docs/qa/capture_ui.mjs` | 真实 WebView2 八页截图 |
| `docs/scripts/report/export.py` | Word COM、SVG 替换、页码更新、PDF 导出与结构校验 |
| `docs/scripts/report/code_blocks.py` | 第三章关键代码的 Rust 语法着色 |
| `docs/scripts/report/omml.py` | Word OMML 公式片段 |
| `docs/scripts/report/content.py` | 新版九章正文/表格/图注 |
| `docs/scripts/report/builder.py` | 新版模板封面、样式、图、表、代码与 SVG 占位符 |
| `docs/scripts/report/facts.py` | Git 密集开发段、阶段/模块工时与代码统计 |
| `docs/scripts/count_code.py` | Rust/前端有效代码行统计（去空行和纯注释行） |
| `docs/assets/report/*.drawio` | 架构/管线图源文件；SVG 由用户用 draw.io 导出 |
| `assets/blender/make_model.py` | Blender 5.3 建模、UV、烘焙与 OBJ/PNG 导出 |
| `assets/make_icon.py` | Pillow 生成多尺寸 Windows 图标 |
| `src/src-core/build.rs` | 用 `windres` 链接程序图标资源 |

## Runtime/Tooling Preferences

- **系统**：Windows 10/11；需要 WebView2 运行时。
- **Rust**：`rustc 1.100.1`（本机记录）；`graphics-lab-core` 依赖 `serde`、`png`；Tauri 外壳依赖
  `tauri 2.13.1`、`tauri-plugin-dialog 2`；`tauri-build 2.8.1`。
- **Node/前端**：Node 24、pnpm 12；Vue 3.5、Vite 8、TypeScript 5.9、Vitest 5 + jsdom；
  锁文件 `src/pnpm-lock.yaml`。
- **Python/报告**：项目 uv 环境，含 python-docx、Pillow、PyMuPDF、pywin32；报告构建
  需要本机 Word COM。
- **Blender**：5.3，仅重建 `assets/` 模型/贴图时需要。
- **Git 远端**：项目已迁移到个人 Gitea `Serendipity/graphics-lab`；不要再向协会仓库推送。

## Testing & QA

- **Rust**：`cargo test -p graphics-lab-core`，当前 **86 项**内联单元测试。
  覆盖矩阵/裁剪/光栅化/OBJ/着色/纹理/光追/场景/PNG 写盘。
- **Vue**：`pnpm --dir ui run test:unit`，当前 **8 项**；覆盖命令映射、旧帧丢弃、
  快捷键、输入框保护和 PNG 保存调用。
- **静态检查**：`cargo fmt --all --check`、`cargo clippy -p graphics-lab-core --all-targets -- -D warnings`、
  `cargo check -p graphics-lab-tauri`、`pnpm --dir ui build`。
- **算法回归**：`--shot` 八页与 `docs/qa/golden/` 逐字节比较，无容差。
  `compare_shot.py` 读取 PNG RGB 原始字节，不读取 `golden.sha256`；有意改画面时用
  `make_golden.py --viewport` 更新基线并提交。
- **真实 UI**：启动 Tauri 窗口，检查八页、面板、保存对话框；CDP 截图需要
  `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--remote-debugging-port=9222`，
  输出到 `docs/assets/tauri/`（可用 `CDP_ENDPOINT`、`CAPTURE_OUT`）。
- **报告**：`python docs/build_report.py`；读取新版模板，通过 Word COM 替换 SVG、更新页码、
  导出 PDF，并校验九章标题、封面均为第 1 页且第一章从第 2 页开始；失败直接报错。
- **报告流水线**：`build_report.py` → `ReportBuilder(facts.build_facts())` 读取新版模板 →
  `content.py` 写九章正文/表格/图注 → `export.py` 通过 Word COM 替换 SVG、更新页码并导出 PDF；
  `facts.py` 按 Git 密集开发段（间隔>3h 断开、单提交段按 1h）计算工时，`count_code.py`
  统计有效代码行，`omml.py` 生成 Word 公式对象；旧版报告材料已归档。
- **报告图片**：八页 UI 图来自 `docs/assets/tauri/`；流程图只用
  `docs/assets/report/*.drawio.svg`，不要手改导出 SVG，`.drawio` 源文件由用户用
  draw.io 重新导出。
- **CI**：`.github/workflows/ci.yml` 在 GitHub Actions 的 `windows-latest` 上使用
  GNU Rust 工具链和 MSYS2 MinGW，执行前端单测/构建、核心测试、库 Clippy、Tauri
  编译检查和八页 golden 对比。
- **发布**：当前最新版本为 `v0.3.0`（`553451c`）；推送 `v*` tag（或手动触发）运行
  `.github/workflows/release.yml`，使用 GNU Rust + NSIS 编译 release，上传 NSIS 安装包
  和可执行文件到 GitHub Release，并补充便携版 `graphics-lab-windows-x64-portable.zip`
  （内含 `graphics-lab-tauri.exe` 与 `WebView2Loader.dll`）。
- **无覆盖率门禁**：不要编造覆盖率或“已自动测试”的结论；Tauri IPC、保存对话框和
  部分 `scene`/`core` 路径仍是手工验证。

## Boundaries & Cautions

- 不修改课程任务书、报告模板和封面；只改 Python 生成的报告正文/表格/图注/PDF。
- 报告图必须来自 `docs/assets/tauri/`；不要恢复 `docs/assets/report/fig1_*.png` 副本。
- 旧版报告模板、旧 DOCX/PDF、代码插入文档与旧脚本已归档到 `docs/archive/report-old/`；
  新版报告脚本位于 `docs/scripts/report/`，代码统计位于 `docs/scripts/count_code.py`。
- `.drawio` 是流程图源文件；导出 `.drawio.svg` 由用户用 draw.io 完成，不要手改已导出的
  大体积 SVG。
- 报告公式使用 Word OMML 对象，不用纯文本上下标。
- 不把 `minifb`、旧 Rust 位图 UI、字体图集或旧 `ui::pages` 重新带回当前分支。
- 不在 Vue 中实现图形算法，不用 WebGL/Canvas 2D 绕过 Rust。
- 当前开发/审查以 `main` 的 Tauri + Vue 实现为准；`feature/tauri-vue-ui` 是已合并并
  删除的迁移开发分支，不再作为代码来源。
- 提交信息用中文 Conventional Commits（`feat:`、`fix:`、`refactor:`、`chore:`）。
- 项目原创代码、构建配置与文档采用 `GPL-3.0-or-later`（根目录 `LICENSE`）；
  课程任务书/报告模板等课程提供材料、Poly Haven CC0 资源及第三方依赖不纳入该项许可，
  保持各自原有授权与来源声明。
