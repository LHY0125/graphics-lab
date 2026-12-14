# Tauri + Vue 迁移计划

> 状态：**已完成，已合并到 `main`（PR #1，合并提交 `60e402c`）**
> **历史迁移记录：**下文保留 Phase 0–6 当时的计划与结果；当前运行、构建和验收以
> `README.md` 与 `AGENTS.md` 为准。
> 基线分支：`old/blender-model-pipeline@dcde75f`
> 开发分支：`feature/tauri-vue-ui`（已合入 `main` 并删除）
> 原则：**Rust 继续完成全部图形算法；Vue 只负责界面、控件与像素显示。**

---

## 1. 目标

把当前 `minifb` 原生窗口 + Rust 自绘像素 UI，替换为：

- **Tauri 2** 原生桌面外壳；
- **Vue 3 + TypeScript + Vite** 的现代界面；
- **Rust CPU 核心**继续负责全部图形学计算；
- 前端只通过 `<canvas>` 的 `putImageData` 显示 Rust 传来的 RGBA 像素，不用 Canvas 2D 图元、WebGL、Three.js 画任何必做内容。

完成后应达到：

1. 七个页面（1–7）和现有全部交互能力保留；
2. 迁移前 67 项 Rust 测试继续通过；
3. 图形算法输出与迁移前一致（同尺寸视口逐像素对比）；
4. UI 具备现代桌面应用观感：页签、分区面板、滑杆、开关、状态徽标、快捷键提示；
5. 可打包为 Windows 安装包/可执行文件，仍在离线环境运行。

---

## 2. 非目标

本次迁移**不做**：

- 不把光栅化、裁剪、变换、光照、纹理、光追改写到 JavaScript/WASM；
- 不使用 WebGL/WebGPU/Three.js/Babylon.js 完成必做图形算法；
- 不用 Canvas 2D 的 `lineTo`、`arc`、`fill`、`stroke` 画直线、圆、三角形或模型；
- 不改变课程任务书要求的算法内容与演示项目；
- 不引入后端服务、云同步或网络依赖；
- 不在本阶段重做模型资产或渲染算法（SciFiHelmet 属于另一条探索分支，不并入本分支）。

---

## 3. 迁移前基线

| 项 | 现状 |
|---|---|
| 窗口 | `graphics-lab-legacy`（`minifb 0.29`，仅 `legacy-minifb` feature），1440×960 物理像素 |
| 入口 | `src/src-core/src/bin/legacy.rs` 与 `src/src-core/src/bin/shot.rs` |
| UI | `src/src-core/src/ui/pages.rs` 直接在像素画布上画七个页面、面板、文字、网格 |
| 字体 | `src/src-core/src/ui/font.rs` + `font_data.rs`，Noto Sans SC 离线位图 |
| 状态/输入 | `src/src-core/src/ui/app.rs` 的 `App::update(&Window)` 由 legacy feature 提供 |
| 算法 | `src/src-core/src/geometry/`、`model/`、`render/` 全部 CPU 实现 |
| 依赖 | 核心默认 `png`；`minifb` 为可选 `legacy-minifb` 依赖 |
| 测试 | 迁移前 67 项 Rust 单测 |
| 无窗口模式 | `graphics-lab-shot --shot` 输出七张 PPM |
| 回归基线 | `docs/qa/golden/` + `docs/qa/compare_shot.py` |
| 分支状态 | `feature/tauri-vue-ui` 已完成、合入 `main` 并删除 |

Phase 1 已保留 `old/blender-model-pipeline` 上已经修复的：

- 保存时序；
- OBJ 缺失法线的 UV 接缝；
- Flat 着色裁剪后的 UV 取样。

---

## 4. 目标架构

```mermaid
flowchart LR
    subgraph Vue["Vue 3 + TypeScript"]
        UI["页签 / 控件 / 状态面板"]
        Store["Scene Store<br/>只镜像快照"]
        View["Viewport.vue<br/>canvas.putImageData"]
        Adapter["Backend Adapter<br/>Tauri invoke / mock"]
        UI --> Store
        Store --> Adapter
        Adapter -->|命令| Rust
        Rust -->|RGBA 帧| Adapter
        Adapter --> View
    end

    subgraph Rust["Rust Core（全部算法）"]
        Core["Core Session<br/>页面状态 + 变换"]
        Scene["Scene Renderer<br/>七页视口"]
        Canvas["CPU Canvas"]
        Raster["Rasterizer / Raytracer"]
        Core --> Scene --> Canvas
        Scene --> Raster
    end

    subgraph Tauri["Tauri 2 Shell"]
        Cmd["Commands<br/>dispatch / render"]
        Chan["IPC Channel<br/>raw bytes"]
        Cmd --> Core
        Scene --> Chan
    end

    Adapter --> Cmd
    Chan --> Adapter
```

### 关键边界

- **Rust 是唯一状态源**：页面、投影、变换、开关、材质模式都在 Rust 中；
- Vue 只保存用于渲染控件的 `Snapshot`，不重新实现变换或渲染逻辑；
- 前端不直接读写 OBJ、PNG 或像素算法；
- 所有图形像素都由 Rust 生成，Vue 只负责把字节放进 `ImageData`。

---

## 5. 目标目录结构

```text
graphics-lab-tauri/
├─ Cargo.toml                 # workspace：members = src/src-core, src/src-tauri
├─ Cargo.lock
├─ assets/                    # 原资产，保持在仓库根
├─ docs/                      # 现有报告与说明
└─ src/
   ├─ package.json            # Tauri CLI 命令入口（cwd=src）
   ├─ pnpm-workspace.yaml     # packages: ["ui"]
   ├─ pnpm-lock.yaml
   ├─ src-core/               # 原 src/ 内容迁移到这里
   │  ├─ Cargo.toml           # 包名 graphics-lab-core + shot bin
   │  ├─ build.rs             # Windows 图标资源
   │  └─ src/
   │     ├─ lib.rs            # 导出 geometry/model/render/core/scene
   │     ├─ main.rs           # 仅保留无窗口 --shot CLI
   │     ├─ geometry/         # 原样保留
   │     ├─ model/            # 原样保留
   │     ├─ render/           # 原样保留
   │     ├─ core/
   │     │  ├─ mod.rs         # CoreSession
   │     │  ├─ state.rs       # 页面、投影、变换、开关
   │     │  ├─ command.rs     # Command / Snapshot / RenderStats
   │     │  └─ frame.rs       # Frame + 二进制头
   │     └─ scene/
   │        ├─ mod.rs         # render_viewport(page, state, w, h)
   │        ├─ primitives.rs
   │        ├─ transforms.rs
   │        ├─ clipping.rs
   │        ├─ model_page.rs
   │        ├─ lighting.rs
   │        ├─ textures.rs
   │        └─ raytrace_page.rs
   ├─ src-tauri/
   │  ├─ Cargo.toml           # 依赖 ../src-core
   │  ├─ build.rs
   │  ├─ tauri.conf.json      # frontendDist = ../ui/dist
   │  ├─ capabilities/default.json
   │  ├─ icons/
   │  └─ src/
   │     ├─ main.rs
   │     └─ lib.rs            # commands + Channel
   └─ ui/
      ├─ package.json         # Vue/Vite/@tauri-apps/api/Vitest
      ├─ vite.config.ts
      ├─ vitest.config.ts
      ├─ index.html
      └─ src/
         ├─ main.ts
         ├─ App.vue
         ├─ styles/
         ├─ stores/scene.ts
         ├─ lib/backend.ts    # Tauri / mock 两套实现
         ├─ components/
         │  ├─ AppShell.vue
         │  ├─ PageTabs.vue
         │  ├─ Viewport.vue
         │  ├─ ControlPanel.vue
         │  ├─ ToggleRow.vue
         │  ├─ SliderRow.vue
         │  └─ StatusBar.vue
         └─ pages/
            ├─ PrimitivesPanel.vue
            ├─ TransformPanel.vue
            ├─ ClipPanel.vue
            ├─ ModelPanel.vue
            ├─ LightingPanel.vue
            ├─ TexturePanel.vue
            └─ RaytracePanel.vue
```

**Tauri 命令入口约定：**

- 所有 `pnpm` 命令从 `src/` 执行；`cargo` 命令从仓库根执行；
- 从 `src/` 运行 `pnpm tauri dev`，让 CLI 在当前目录找到 `src-tauri` 和 `ui`；
- `src/package.json` 持有 `@tauri-apps/cli`，`ui/package.json` 持有 Vue/Vite；
- `tauri.conf.json` 的 `frontendDist` 为 `../ui/dist`；
- `beforeDevCommand`/`beforeBuildCommand` 的工作目录在 Phase 0 用最小工程验证；
  若 Tauri 从 `src-tauri` 执行 hook，则改为 `pnpm --dir ../ui dev` / `build`。
- 该布局不完全符合 Tauri 默认“项目根下 src-tauri”约定，Phase 0 必须验证
  `pnpm tauri dev` 能正确定位 `src/src-tauri` 与 `src/src-core`；失败时优先调整
  `src/package.json` 脚本，不使用根目录 `src-tauri` 副本或符号链接。

---

## 6. Rust 核心改造

### 6.1 抽出库

当前根包只有二进制。改为：

- `src/src-core/src/lib.rs` 导出 `geometry`、`model`、`render`、`core`、`scene`；
- `src/src-core` 保留 `graphics-lab-shot` 二进制，只用于 `--shot`；
- `src/src-tauri` 通过路径依赖引用核心包：
  ```toml
  graphics-lab-core = { path = "../src-core" }
  ```
- `minifb` 从核心依赖中移除，只存在于迁移前的旧实现；Tauri 阶段最终删除。

### 6.2 状态与输入解耦

原 `src/ui/app.rs` 移入 `src/src-core/src/ui/app.rs`，再拆成：

- `src/src-core/core/state.rs`：页面、投影、二维/三维变换、开关、光追参数；
- `src/src-core/core/command.rs`：前端命令与快照；
- `src/src-core/core/mod.rs`：`CoreSession` 持有模型、球体、光栅化器和状态。

输入不再依赖 `minifb::Window`：

```rust
pub enum Command {
    SetPage { page: Page },
    SetProjection { projection: Projection },
    SetFlag { name: Flag, value: bool },
    Nudge2d { field: Field2d, delta: f64 },
    Transform3d { field: Field3d, delta: [f64; 3] },
    SetRay { shadows: Option<bool>, reflections: Option<bool>, samples: Option<u8> },
    ResetView,
}
```

Rust 侧提供：

```rust
pub fn dispatch(&mut self, command: Command) -> Snapshot;
pub fn render_viewport(&mut self, page: Page, width: usize, height: usize) -> Frame;
```

### 6.3 页面拆分

原 `src/ui/pages.rs` 目前同时负责“场景 + 面板 + 文字”。拆为：

- **Rust `src/src-core/src/scene/`**：只画视口内的场景、网格、坐标轴、模型、球体、光追结果；
- **Vue `src/ui/`**：画页签、标题、说明、参数、状态、快捷键提示；
- **删除** `font.rs`/`font_data.rs` 的运行时文字绘制（等 Vue 文字全部接管后再删，避免中途破坏 `--shot` 对照）。

七个页面的场景函数统一签名：

```rust
pub fn render(page: Page, core: &mut CoreSession, width: usize, height: usize) -> Frame
```

`Frame`：

```rust
pub struct Frame {
    pub width: u16,
    pub height: u16,
    pub page: u8,
    pub frame_id: u32,
    pub rgba: Vec<u8>, // RGBA8，行优先
}
```

`RenderStats` 不放进 `Frame` 的原始字节；它随 `RenderResult` 返回，见 §7.2。

### 6.4 尺寸与 DPI

- 当前逻辑画布 960×640，`UI_SCALE = 1.5`，物理 1440×960；
- 新 UI 的视口尺寸由 Vue 布局决定，通过 `ResizeObserver` 传给 Rust；
- 初次实现沿用当前视口比例 **670:484**，普通页渲染分辨率沿用 **1005×726**；
- F7 光追源图保持 **1005×717**（`RT_PIXEL_HEIGHT`），容器仍为 670:484，底部 9 px 用页面背景填充；
- 后续可提高到 1440×960，但必须先做性能测量；不在第一阶段改变算法输出尺寸。

### 6.5 像素回归基线

- 在 Phase 1 动手前，从 `old/blender-model-pipeline@dcde75f` 的 `--shot` 生成七页 1440×960 PPM；
- 按页面裁出旧视口并保存为 PNG，提交到 `docs/qa/golden/`：
  - P1–P3、P5–P6：物理矩形 `(48,126,1005,726)`；
  - P4 模型页：物理矩形 `(48,120,1005,726)`；
  - P7 光追页：物理矩形 `(48,126,1005,717)`；
- 同时生成 `docs/qa/golden.sha256`，每张基线图一个 SHA-256；
- `--shot` 过渡契约：
  - Phase 1 仍输出七页完整 PPM，保证旧基线可重建；
  - Phase 2 起默认只输出视口 PPM，新增 `--full` 保留完整页用于诊断；
  - 最终交付只保证视口 PPM；报告截图不再依赖 `--shot`。
- 比较脚本固定为 `docs/qa/compare_shot.py`：读取当前视口 PPM，与对应 golden PNG 解码后的 RGBA 逐字节比较；不一致时报告第一处差异坐标、差异像素数和相对路径，不设容差。

---

## 7. 帧传输

### 7.1 首选：Tauri 2 原始字节 Channel

Tauri 2 支持：

- Rust：`tauri::ipc::Response::new(Vec<u8>)`，返回 `Raw` 字节；
- 前端：`new Channel<ArrayBuffer>()`，`onmessage` 收到 `ArrayBuffer`；
- 通过命令参数传入 Channel，Rust 可连续发送帧。

示意：

```rust
#[tauri::command]
async fn dispatch_and_render(
    core: tauri::State<'_, Mutex<CoreSession>>,
    command: Command,
    on_frame: tauri::ipc::Channel<tauri::ipc::Response>,
) -> Result<RenderResult, String> {
    // 1. dispatch(command) 得到 Snapshot
    // 2. spawn_blocking 渲染 Frame
    // 3. on_frame.send(Response::new(frame.into_bytes()))?
}
```

```ts
const onFrame = new Channel<ArrayBuffer>();
onFrame.onmessage = (buffer) => viewport.draw(buffer);
await invoke("dispatch_and_render", { command, onFrame });
```

### 7.2 帧格式

固定 16 字节头 + RGBA8：

| 偏移 | 类型 | 含义 |
|---:|---|---|
| 0 | `u32` | magic `GLF2` |
| 4 | `u16` | width |
| 6 | `u16` | height |
| 8 | `u8` | format：0 = RGBA8 |
| 9 | `u8` | page |
| 10 | `u16` | flags/reserved |
| 12 | `u32` | frame_id |
| 16 | `[u8]` | RGBA 像素 |

`stats` 不进入 Channel：`dispatch_and_render` 返回
`RenderResult { frame_id, width, height, stats }`，前端用返回值更新状态栏；
Channel 只传 `16 字节头 + RGBA`。头部用于尺寸/frame_id 校验和调试，不重复承载统计字段。

前端解析后用：

```ts
const image = new ImageData(new Uint8ClampedArray(rgba), width, height);
ctx.putImageData(image, 0, 0);
```

**不使用** `ctx.lineTo`、`ctx.arc`、`ctx.fill` 等绘制接口。

### 7.3 性能闸门

第一阶段必须做基准，不通过就调整方案：

- 测试 1005×726 RGBA（约 2.9 MB/帧）；
- 目标：普通页面交互 ≥ 30 FPS；能稳定 60 FPS 更好；
- 测量 `invoke` 往返、`onmessage`、`putImageData`、总帧时间；
- 渲染按需触发，不无条件 60 FPS 空转；
- 同一时刻只允许一个渲染请求，旧请求结果用 `frame_id` 丢弃；
- Phase 0 实测：每帧一次 `invoke` 约 14.6 FPS；同一 Channel 流式 60 帧约 40.2 FPS。
  因此 Phase 3 必须用持久 Channel/单次流式命令发送连续帧，不允许每帧新建 Channel；
  静态交互仍可只请求一帧。
- 只有流式 Channel 也达不到 30 FPS 时，才按以下顺序降级：
  1. 先降渲染分辨率并按 CSS 放大；
  2. 再考虑本地 WebSocket 二进制帧；
  3. 最后才考虑仅用于“显示”的 WebGL 纹理上传（需在报告中说明不参与算法）。

`Channel<ArrayBuffer>` 的原始字节能力以 Tauri 2 文档为准；开工第一步先做最小验证，不直接押注。

---

## 8. 前后端协议

### 8.1 Snapshot

```ts
type Snapshot = {
  page: 0 | 1 | 2 | 3 | 4 | 5 | 6;
  projection: "one" | "two" | "three" | "orthographic";
  flags: {
    cull: boolean;
    depth: boolean;
    reverse: boolean;
    clipTest: boolean;
    shadows: boolean;
    reflections: boolean;
  };
  transform2d: { angle: number; pivot: [number, number]; shift: [number, number]; scale: [number, number]; shear: number; mirror: boolean };
  transform3d: { rotation: [number, number, number]; translation: [number, number, number]; pivot: [number, number, number]; scale: [number, number, number]; mirror: [boolean, boolean, boolean]; shear: number };
  stats: { triangles: number; culled: number; rays: number; milliseconds: number };
};
```

### 8.2 命令

| 命令 | 用途 |
|---|---|
| `SetPage` | 1–7 切换 |
| `SetProjection` | 一点/两点/三点/正交 |
| `SetFlag` | 剔除、深度、反向、阴影、反射 |
| `SetTransform2d` | 旋转、中心、平移、缩放、错切、镜像 |
| `SetTransform3d` | 三维旋转、平移、中心、缩放、镜像、错切 |
| `ResetView` | 恢复当前模型预设 |
| `SetRayOptions` | 采样数、阴影、反射 |
| `Render` | 请求一帧（带尺寸） |

命令用 `serde` tagged enum；非法值返回 `Result::Err`，前端显示错误，不 panic。

### 8.3 渲染请求合并

Vue 侧实现：

- `requestRender()` 只置脏标记；
- `requestAnimationFrame` 中最多发一次 `dispatch_and_render`；
- 有新输入时，若旧请求在飞，记录最新状态，旧结果回来只更新统计、不贴图；
- `frame_id` 单调递增，前端只接受比当前新的帧；
- `ResizeObserver` 触发重绘，尺寸做上下限钳制。

---

## 9. Vue 界面设计

### 9.1 布局

```text
┌────────────────────────────────────────────────────────────┐
│ 标题 / 课程名 / 页面页签 1–7 / 状态徽标                  │
├───────────────────────────────────────┬────────────────────┤
│                                       │                    │
│   Viewport                            │   Control Panel    │
│   Rust RGBA → canvas.putImageData     │   当前页参数        │
│                                       │   统计 / 图例       │
│                                       │                    │
├───────────────────────────────────────┴────────────────────┤
│ 快捷键提示 / 渲染耗时 / 三角形数 / 状态消息                │
└────────────────────────────────────────────────────────────┘
```

- 深色主题，CSS 变量统一颜色、圆角、阴影；
- 右侧面板 320–380 px，窄窗口折叠为抽屉；
- 视口保持 670:484 比例，`object-fit` 式居中；
- 所有文字用系统 UI 字体或 CSS 字体，不再依赖 Rust 位图字体；
- 图标使用内联 SVG，避免额外图标库。

### 9.2 每页控件

| 页面 | Vue 控件 |
|---|---|
| 1 图元 | 说明、图例、算法信息 |
| 2 变换 | 旋转、中心 X/Y、平移、缩放、错切、镜像、重置 |
| 3 裁剪 | Cohen–Sutherland / Liang–Barsky 切换、测试线开关 |
| 4 模型 | 投影方式、剔除、深度、反向、三维变换、重置 |
| 5 光照 | Flat/Gouraud/Phong 切换、材质说明、耗时 |
| 6 纹理 | 颜色/凹凸/环境切换、UV/凹凸强度说明 |
| 7 光追 | 阴影、反射、采样数、重新渲染、光线数/耗时 |

### 9.3 键盘（数字键切页）

页面切换改为 `1`–`7`。这组键会占用原来的投影、光追和镜像快捷键，因此需要同步重映射：

| 功能 | 旧键 | 新键 |
|---|---|---|
| 切页 | `F1`–`F7` | `1`–`7` |
| 模型页投影 | `1`–`4` | `P` 循环切换，或仅用 Vue 按钮 |
| 光追阴影/反射 | `1` / `2` | `Shift+1` / `Shift+2` |
| 三轴镜像 | `5` / `6` / `7` | `Shift+5` / `Shift+6` / `Shift+7` |
| 方向键、`Shift`、`H/J/K/L`、`Q/E/U/O`、`PgUp/PgDn` | 不变 | 不变 |
| 保存 / 退出 | `S` / `Esc` | 不变 |

按此映射实现；Vue 只负责把按键映射成 `Command`，不实现变换数学。若后续觉得 `P` 循环不直观，可只保留 Vue 按钮，不改变算法层。

数字键切页还必须处理输入框冲突：当焦点位于 `input`、`textarea`、`select` 或
`contenteditable` 时，不触发全局切页/保存快捷键，否则输入参数里的数字会误切页面。

### 9.4 保存图片

- 首选：Rust 生成 PNG 字节，Tauri `dialog.save` 选路径，`fs.writeFile` 写入；
- 备选：前端 `canvas.toBlob()` 下载；
- 保留 `--shot` 的 PPM 输出用于算法回归。

---

## 10. 迁移阶段与验收

> 每个阶段单独提交；前一阶段不通过不进入下一阶段。

### Phase 0：技术验证（Spike）

- 在 `src/src-tauri` 建最小 Tauri 2 + Vue 工程；
- Tauri CLI 作为 `src/package.json` 的 devDependency（`@tauri-apps/cli`）安装；
  当前机器没有全局 `cargo tauri`，不依赖全局命令；
- 用固定测试图验证 `Channel<ArrayBuffer>` 能收到 Rust 原始字节；
- 用 1005×726 RGBA 做 30/60 FPS 基准；
- 用 Windows 窗口捕获（`PrintWindow`/Graphics Capture）给最小 Tauri 窗口抓一张图，
  确认 WebView2 是否黑屏；失败则记录“最终手工截图”的结论；
- 不迁移七页，不改算法。

**通过条件：**

- 前端能显示 Rust 帧；
- 无 Canvas 2D 图元绘制；
- 性能数据记录到 `docs/tauri-spike.md`；
- 窗口捕获结论记录到 `docs/tauri-spike.md`（可截图或明确失败原因）；
- 若 30 FPS 不达标，先确定降分辨率/WebSocket 备选，不继续盲目开发。

### Phase 1：核心库抽取

- 新增 `src/src-core/src/lib.rs`；
- Phase 0 的 Vue 工程暂与旧 Rust `src/ui/` 同目录；Phase 1 只移动 Rust 的
  `app.rs`/`pages.rs`/`font*.rs` 与相关子模块，**禁止整目录 `mv src/ui`**，
  否则会把 `src/ui/package.json`、`src/ui/src/` 等前端文件一起搬走；
- `App` 状态与输入从 minifb 解耦；
- `--shot` 仍输出七页 PPM；
- `minifb` 只留在旧入口，不再被核心引用。
- **Phase 1 的 minifb 边界必须这样落地：**`src-core` 的 lib target 永远不依赖
  `minifb`；旧 `App::update(&Window)`、旧 `ui::pages`、字体运行时绘制放在
  `legacy-minifb` 可选 feature（`minifb` 为 optional dependency）下，
  由 legacy bin 使用。67 项测试默认 feature 运行；需要比较旧 UI 时再开 feature。
  若同一包无法隔离，则把旧窗口入口临时放到 `src-legacy/`，绝不把 `minifb`
  重新引入 core lib。Phase 5 删除 feature、legacy bin 和旧 UI。

**通过条件：**

- 67 项测试通过；
- `--shot` 七页与迁移前逐像素一致；
- `cargo clippy --all-targets -- -D warnings`、`cargo fmt --check` 通过。

**Phase 1 结果（已完成）：**

- 根 `Cargo.toml` 改为 workspace，核心包 `src/src-core` 保留 `graphics-lab-shot` 与
  feature 门控的 `graphics-lab-legacy`；
- 核心 lib 默认不依赖 `minifb`；`App::update` 与旧窗口 bin 在 `legacy-minifb` 下编译；
- OBJ/PNG/字体资产改用 `CARGO_MANIFEST_DIR + "/../../assets"`；
- 迁移前七页视口基线存于 `docs/qa/golden/`，比较脚本为 `docs/qa/compare_shot.py`；
- 67 项测试通过，`--shot` 七页逐字节 PASS，legacy 窗口启动验证通过；
- 旧 Rust UI 已移到 `src/src-core/src/ui/`，`src/ui/` 只保留 Vue 工程。

### Phase 2：视口场景拆分

- `src/src-core/src/ui/pages.rs` 拆为 `src/src-core/src/scene/`；
- 移除 Rust 绘制面板/文字的部分，只保留视口场景；
- 保留网格、坐标轴、模型、球体、光追画面；
- 旧 `src/src-core/src/ui/pages.rs` 暂留作对照，不立即删除。

**通过条件：**

- 七个视口都能渲染；
- 同尺寸下与旧画面裁剪区域逐像素一致（面板区域除外）；
- 算法测试全部通过。

**Phase 2 结果（已完成）：**

- 新增 `src/src-core/src/scene/`，拆出 primitives/transforms/clipping/model_page/
  lighting/textures/raytrace_page；`scene::render_viewport` 直接返回裁好的视口画布；
- `ui/pages.rs` 保留为旧完整页对照，`--full` 继续输出 1440×960；
- `--shot` 默认改为视口 PPM：普通页 `1005×726`，光追 `1005×717`；
- 面板、页眉、页脚不再进入 scene；光照/纹理页视口内三个标签暂时保留，
  以维持 golden 逐字节一致，Phase 4 由 Vue 接管后删除；
- 67 项测试通过；`--shot` 与 Phase 1 golden `--viewport` 比较七页全部 PASS；
  `--full` 旧完整页也七页 PASS。

### Phase 3：Tauri 命令与帧通道

- 实现 `CoreSession`、`Command`、`Snapshot`、`Frame`；
- 实现 `dispatch_and_render` 与二进制头；
- Viewport 显示真实 Rust 帧；
- 页面切换、键盘、基础变换可用。

**通过条件：**

- 七个页面都能从 Vue 切换；
- 变换、投影、开关生效；
- 连续操作无旧帧覆盖新帧；
- 30 FPS 基准达标（或已启用备选传输）。

**Phase 3 结果（已完成）：**

- 新增 `src/src-core/src/core/`：`CoreSession`、`Command`、`Snapshot`、
  `Stats`、`Frame` 和 `RenderResult`；
- Tauri 命令 `snapshot`、`dispatch`、`dispatch_and_render`；帧仍为
  16 字节头 + RGBA8，通过 `Channel<ArrayBuffer>` 接收；
- Vue 页面 1–7 页签、数字键切页、二维旋转/平移/缩放、裁剪切换、
  投影切换、三维旋转/缩放、光追开关和重置视图已接入；
- 初始图元画布像素哈希 `3426596810` 与 `primitives.png` golden 完全一致；
  页面切换后普通页 `1005×726`、光追页 `1005×717`；
- 二维旋转、三维旋转会改变画布像素；裁剪算法切换只改变状态和面板，
  两种算法的可见线段本就重合；
- F7 首次渲染在 debug 下约 25 s（on-demand；release 打包仍需 Phase 5 复测），
  页面 1–4 的离散交互正常；Phase 0 的流式 Channel 基准仍为 40.2 FPS。

### Phase 4：Vue 完整界面

- 七个 `*Panel.vue`；
- 所有现有参数有对应控件；
- 状态快照与 Rust 对齐；
- 现代样式、响应式布局、快捷键提示、错误提示；
- `src/ui/package.json` 增加 `vitest` 与 `test:unit` 脚本，
  `vitest.config.ts` 使用 jsdom；至少覆盖 `stores/scene.ts` 的命令映射、
  `frame_id` 旧帧丢弃和快捷键到 `Command` 的转换。

**通过条件：**

- 功能与旧 UI 对等；
- 无控件绕过 Rust 直接改渲染结果；
- 视觉走查通过；
- Vue 单测覆盖 store/命令映射（Vitest + jsdom）。

**Phase 4 结果（已完成）：**

- 新增 `AppShell`、`PageTabs`、`Viewport`、`ControlPanel`、`ToggleRow`、
  `SliderRow`、`StatusBar` 和七个 `*Panel.vue`；
- 二维旋转/中心/平移/缩放/错切/镜像、三维旋转/平移/中心/非均匀缩放/
  镜像/错切、投影、消隐开关、裁剪算法、光追阴影/反射/采样全部有控件；
- 光照/纹理页没有可调状态，因此只展示三种固定对照卡片，不添加假控件；
- `stores/scene.ts` 负责命令、`frame_id` 旧帧丢弃、错误和忙碌状态；
  `lib/keyboard.ts` 覆盖数字键、P 投影、Shift+1/2 光追、Shift+5/6/7 镜像、
  2D/3D 平移缩放错切与 C/Z/R/T 开关；输入框聚焦时不触发全局快捷键；
- `vitest.config.ts` 使用 jsdom；`pnpm --dir ui run test:unit` 的 7 项测试通过；
  `pnpm --dir ui build` 通过；CDP 截图确认 1440×960 布局与面板完整。

### Phase 5：保存、截图、打包（已完成）

- 保存 PNG；
- `pnpm tauri build` 生成 Windows 包；
- 更新应用图标、窗口标题、CSP、capabilities；
- 尝试用 Windows 窗口捕获抓取七页完整 UI；
- 捕获 WebView2 失败时，由你手工截图，不采用 Playwright mock 方案；
- 移除 minifb 与旧 Rust UI 代码、字体资产（确认不再使用后）。

**通过条件：**

- 安装包在干净 Windows/WebView2 环境启动；
- 七页截图已取得（窗口捕获或手工）；
- 截图文件已用于 Phase 6 报告重建；
- 代码中不再有 minifb 窗口依赖。

**Phase 5 结果（已完成）：**

- `Canvas::save_png` + Tauri `save_png`；Vue 通过 `dialog.save` 选路径，
  Rust 重新渲染当前页并写 PNG。F7 实测 1005×717、349 KiB。
- `pnpm tauri build` 生成 NSIS x64 安装包 4.81 MiB；静默安装返回 0，
  启动后 Vue、Rust 核心与 1005×726 画布正常；静默卸载返回 0 且目录移除。
- 七页真实界面截图在 `docs/assets/tauri/`，由 `docs/qa/capture_ui.mjs`
  通过 WebView2 CDP 捕获；原生 `PrintWindow` 在 125% DPI 下裁掉右侧面板。
- 删除 `minifb`、`legacy-minifb`、`graphics-lab-legacy`、旧
  `src/src-core/src/ui/`、字体图集与 `assets/make_font.py`；旧 UI 测试随代码删除。
- 68 项旧测试缩减为 66 项 Rust 测试（删除旧 UI 保存测试，新增 PNG 写盘），Vitest 7 项；
  `--shot` 七页与重新生成的 golden 逐字节 PASS。
- release 光追：9,374,130 条光线、429.6 ms。

### Phase 6：硬编码治理、文档与报告收尾（已完成）

**先完成迁移，再统一清理；不在 Phase 0–5 做旧 UI 的全量常量重构。**

- 只治理迁移后仍保留的值：
  - Rust 核心的窗口/视口尺寸、相机、投影、默认变换、材质、光追参数；
  - 资产 include 路径、`--shot` 输出目录/文件名；
  - Vue 的颜色、间距、圆角、面板宽度、页面元数据。
- 不治理 Phase 5 已删除的旧 UI 常量。
- 文档范围：
  - 只修改 Python 脚本生成的报告正文、表格、图注和 PDF；
  - **报告封面与模板 docx 不动**；
  - README/AGENTS 同步更新架构、命令、依赖与目录结构；
  - 不修改课程任务书。
- 性能与内存复查；
- 错误处理、窗口关闭、渲染取消；
- 最终提交与分支清理。

**通过条件：**

- 新增 Rust/Vue 配置没有散落的重复字面量；
- `rg` 检查无本机绝对路径、无过期“61 项测试”说明；
- 报告由 `docs/build_report.py` 重新生成，封面/模板未改；
- 最终测试、构建、打包通过。

---

## 11. 总体验收标准

### 功能

- [ ] 1–7 全部页面与任务书 1–14 项演示保留；
- [ ] 投影、剔除、深度、反向、变换、着色、纹理、光追开关全部可用；
- [ ] 数字键 `1`–`7` 切页，投影/光追/镜像按新映射工作；
- [ ] 保存图片可用；
- [ ] `--shot` 仍可用于算法回归。

### 算法边界

- [ ] Rust 负责所有几何、裁剪、光栅化、光照、纹理、光追；
- [ ] Vue 不包含任何图形算法；
- [ ] Canvas 只调用 `putImageData`，不调用绘制图元 API；
- [ ] 不使用 WebGL/WebGPU/Three.js；
- [ ] 报告中明确说明前后端职责边界。

### 质量

- [ ] `cargo test` 通过；
- [ ] `cargo clippy --all-targets -- -D warnings` 通过；
- [ ] `cargo fmt --check` 通过；
- [ ] `pnpm test:unit`、`pnpm build` 通过；
- [ ] `pnpm tauri build` 通过；
- [ ] 七个页面视觉走查通过；
- [ ] 普通页面 ≥30 FPS，光追按需渲染并有状态反馈。

### 视觉

- [ ] 现代深色界面，信息层级清晰；
- [ ] 1440×960 默认窗口完整显示，无底部遮挡；
- [ ] 窄窗口下面板不溢出；
- [ ] 文字、数值、状态不截断；
- [ ] 视口比例与模型构图正常。

---

## 12. 风险与对策

| 风险 | 影响 | 对策 |
|---|---|---|
| Tauri IPC 带宽不足 | 帧率低、拖影 | Phase 0 基准；降分辨率/按需渲染；备选本地 WebSocket |
| WebView2 运行时缺失 | 安装包无法启动 | 打包说明；检测/提示安装 WebView2 |
| 状态双份导致漂移 | 控件与画面不一致 | Rust 单一状态源；命令返回 Snapshot |
| 渲染阻塞 UI | 窗口卡顿 | `spawn_blocking`；单飞请求；frame_id 丢弃旧帧 |
| 迁移误伤算法 | 画面/评分回退 | 视口裁剪区逐像素对比；66 项 Rust + 7 项 Vitest 持续跑 |
| 报告截图管线断裂 | 报告无法更新 | Phase 5 专门处理截图；保留 `--shot` 回归 |
| 误用 Canvas/WebGL 绘制 | 被认定非自编实现 | 代码审查规则：前端只允许 `putImageData` |
| Tauri 版本/API 变动 | 构建失败 | 锁定 `pnpm-lock.yaml`/`Cargo.lock`；Spike 先验证 |
| 旧 UI 删除过早 | 无法对照 | Phase 2 保留旧 `pages.rs`，Phase 5 再删 |

---

## 13. 需要你审核确认的决策

1. **UI 范围（已确认）**：Vue 接管全部面板/文字，Rust 只渲染视口。
   备选是“Vue 只包一层，仍显示旧 Rust 全帧”，但这样视觉提升有限，不推荐。

2. **技术栈版本（已确认）**：Tauri 2 + Vue 3 + TypeScript + Vite + pnpm，Windows 优先。

3. **帧传输（已确认）**：先用 Tauri 2 `Channel<ArrayBuffer>` 原始字节，Phase 0 基准不过再降分辨率/换 WebSocket。

4. **`--shot` 的定位（已确认）**：只输出视口 PPM，作为算法回归工具；完整 UI 截图另走 Windows 捕获/手工截图。

5. **旧 UI 去留（已确认）**：Phase 2 暂时保留旧 `src/src-core/src/ui/pages.rs` 做逐像素对照，Phase 5 删除。

6. **模型资产（已确认）**：本次只迁移 `old/blender-model-pipeline`，不涉及 `old/blender-model-upgrade`，不并入 SciFiHelmet。

7. **报告（已确认）**：迁移完成后只更新 Python 脚本生成的报告正文、表格、图注和 PDF；封面与模板 docx 不动。

8. **完整 UI 截图方式（已确认）**：先尝试 Windows 窗口捕获；WebView2 捕获失败时由你手工截图，不采用 Playwright mock 方案。

9. **数字键切页（已定）**：`1`–`7` 切页；投影改 `P` 循环，光追改 `Shift+1/2`，镜像改 `Shift+5/6/7`，输入框聚焦时不触发全局快捷键。

10. **报告范围（已确认）**：封面与类别不处理；只改 `docs/report/content.py` 生成的正文/表格/图注，并用 `docs/build_report.py` 重建 PDF。

11. **硬编码时机（已确认）**：先完成 Tauri/Vue 迁移，最后在 Phase 6 统一消除硬编码；不提前重构即将删除的旧 UI 常量。

12. **README/AGENTS（已确认）**：迁移后同步更新命令、架构、依赖与目录结构。

---

## 14. 开工顺序

审核通过后按以下顺序执行，不跳阶段：

```text
Phase 0  Spike + 性能基准
   ↓
Phase 1  核心库抽取 + --shot 回归
   ↓
Phase 2  视口场景拆分 + 像素对照
   ↓
Phase 3  Tauri 命令/Channel + 真实帧显示
   ↓
Phase 4  Vue 七页面完整 UI
   ↓
Phase 5  保存/截图/打包/清理旧 UI
   ↓
Phase 6  硬编码 + 文档/报告收尾
```

**Phase 0–6 已完成；最终结果见第 15 节。Phase 0 结果见
[tauri-spike.md](./tauri-spike.md)。**

---

## 15. 硬编码治理与文档修正（Phase 6）

### 15.1 判定标准

只治理以下三类硬编码：

1. **会跨阶段保留的值**：窗口/视口尺寸、相机、投影、默认变换、材质、光追参数、资产路径、输出文件名；
2. **重复出现的值**：同一颜色、宽度、页面元数据在多处重复；
3. **用户可调或环境相关的值**：分辨率、输出目录、字体/Blender 路径、保存路径。

不治理：

- 即将随旧 UI 删除的 `src/src-core/src/ui/pages.rs` 面板坐标（670×484、726、各页文字位置）；
- 只在一个公式内部出现、已有命名的数学常数；
- 测试中的临时数据（但资产路径改用 `CARGO_MANIFEST_DIR`）。

### 15.2 Rust 侧

新增/收敛到：

```text
src/src-core/src/config.rs      # 视口比例、默认渲染尺寸、窗口约束
src/src-core/core/defaults.rs    # 变换/材质/光追默认值
src/src-core/core/paths.rs       # 资产清单、--shot 输出模式
src/src-core/src/scene/style.rs  # 网格/坐标轴/背景等场景颜色
```

要求：

- `assets` 的 `include_str!` / `include_bytes!` 统一通过 `CARGO_MANIFEST_DIR` 定位；
  核心包位于 `src/src-core`，资产在仓库根 `assets/`，因此相对路径为 `../../assets`；
- `--shot` 支持 `--out-dir`、`--size`，默认值只定义一次；
- `Path::new(".")`、`graphics-lab-page{}.ppm` 等输出约定移入配置/CLI；
- 页面场景函数只接收 `width/height/state`，不再读取全局布局常量；
- 测试输出到临时目录，不依赖当前工作目录；
- Tauri 窗口尺寸以 `tauri.conf.json` 为唯一来源，Rust 不再重复定义窗口尺寸。

### 15.3 Vue 侧

- 颜色、间距、圆角、阴影、面板宽度使用 `src/ui/src/styles/tokens.css` 的 CSS 变量；
- 页面标题、说明、快捷键提示集中在 `src/ui/src/config/pages.ts`；
- 不在组件模板里散落十六进制颜色和魔法间距；
- 视口比例、最小/最大渲染尺寸集中在 `src/ui/src/config/viewport.ts`；
- Rust 的页面 ID/状态是唯一事实源，Vue 只维护展示文案，不复制算法参数。

### 15.4 文档修正（Phase 6）

**只改 Python 脚本生成的报告内容：**

- `docs/report/content.py`：minifb、窗口尺寸、测试数、前后端职责；
- 七页截图改为新 Tauri + Vue 界面；
- 重新运行 `docs/build_report.py` 生成 DOCX/PDF，检查目录页数与图表编号；
- **报告封面、模板 docx、作品类别不修改**；
- 任务书 DOCX 保持原样，不改写。

**脚本清理（属于硬编码治理，Phase 6）：**

- `docs/build_report.py`：移除本机 Python 绝对路径；
- `docs/qa/capture_ui.mjs`：CDP 端口/输出目录改为参数或环境变量。

**README/AGENTS：**

- 同步更新架构、命令、依赖与目录结构；
- 与报告正文分开提交，避免文档改动混在一起。

### 15.5 检查方式

```bash
# 脚本/文档中的本机绝对路径
rg -n 'D:/|C:/' docs/build_report.py README.md AGENTS.md

# Rust 中重复的视口/窗口魔法数（应只剩配置处）
rg -n '670|484|1005|726|202|1440|960' src

# 过期说明
rg -n '61 项|61项|minifb|legacy-minifb|--full|make_font' README.md AGENTS.md docs/report

# 前端散落颜色（应使用 CSS 变量）
rg -n '#[0-9a-fA-F]{6}' src/ui/src
```

检查结果需在 Phase 6 的提交说明中记录。

### Phase 6 结果（已完成）

- Rust 尺寸、面板、视口与 shot 页面清单集中到 `src/src-core/src/config.rs`；
  `--shot` 新增 `--out-dir`，默认值只定义一次。
- Vue 颜色全部收进 `styles/tokens.css`，组件不再散落十六进制颜色；
  `style.css` 只引用 CSS 变量。
- `docs/build_report.py` 去除本机 Python 绝对路径；`docs/qa/capture_ui.mjs`
  支持 `CDP_ENDPOINT` / `CAPTURE_OUT` 环境变量。
- 七页报告图替换为 `docs/assets/tauri` 的真实 Tauri/Vue 截图；
  图2-1 更新为 Vue → Tauri → CoreSession → scene → Canvas 数据流，
  图2-2 更新为 1005×726 RGBA 帧。
- 报告重建为 28 页，目录 1 页；封面、模板 docx、作品类别未改。
- 最终验证：66 项 Rust 测试、7 项 Vitest、clippy、fmt、Tauri check、
  `--shot` 七页 PASS、NSIS 4.80 MiB 安装/启动/卸载通过。

**扫描结果：**

- `1005/726/960/670/484` 只出现在 `config.rs`（scene 仅剩注释）。
- 十六进制颜色只出现在 `tokens.css`。
- `docs/build_report.py`、`capture_ui.mjs`、README、AGENTS 无本机绝对路径。
- 未发现“61 项”、`legacy-minifb`、`--full`、`make_font` 的过期说明。

### 15.6 报告范围

报告封面、模板 docx 和“作品类型”标注**不在本次修改范围**；只修改 `docs/report/content.py` 生成的正文、表格、图注，以及由 `docs/build_report.py` 重新生成的 PDF。
