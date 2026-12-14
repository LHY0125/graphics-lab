# Tauri + Vue 迁移计划

> 状态：**待审核，未开工**
> 基线分支：`feature/blender-model-pipeline@dcde75f`
> 目标分支：`feature/tauri-vue-ui`
> 原则：**Rust 继续完成全部图形算法；Vue 只负责界面、控件与像素显示。**

---

## 1. 目标

把当前 `minifb` 原生窗口 + Rust 自绘像素 UI，替换为：

- **Tauri 2** 原生桌面外壳；
- **Vue 3 + TypeScript + Vite** 的现代界面；
- **Rust CPU 核心**继续负责全部图形学计算；
- 前端只通过 `<canvas>` 的 `putImageData` 显示 Rust 传来的 RGBA 像素，不用 Canvas 2D 图元、WebGL、Three.js 画任何必做内容。

完成后应达到：

1. 七个页面（F1–F7）和现有全部交互能力保留；
2. 原有 67 项 Rust 测试继续通过；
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

## 3. 当前基线

| 项 | 现状 |
|---|---|
| 窗口 | `minifb 0.29`，1440×960 物理像素 |
| 入口 | `src/main.rs`：`Window::new` + `update_with_buffer` |
| UI | `src/ui/pages.rs` 直接在像素画布上画七个页面、面板、文字、网格 |
| 字体 | `ui/font.rs` + `font_data.rs`，Noto Sans SC 离线位图 |
| 状态/输入 | `ui/app.rs` 的 `App::update(&Window)` 直接轮询 minifb 按键 |
| 算法 | `geometry/`、`model/`、`render/` 全部 CPU 实现 |
| 依赖 | `minifb`、`png` |
| 测试 | 67 项 Rust 单测 |
| 无窗口模式 | `--shot` 输出七张 PPM |
| 分支状态 | `feature/blender-model-pipeline` 干净，HEAD `dcde75f` |

迁移时必须保留 `feature/blender-model-pipeline` 上已经修复的：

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
├─ Cargo.toml                 # workspace + core 包（lib + shot bin）
├─ src/
│  ├─ lib.rs                  # 导出 core / scene / render 公共 API
│  ├─ main.rs                 # 仅保留无窗口 --shot CLI
│  ├─ geometry/               # 原样保留
│  ├─ model/                  # 原样保留
│  ├─ render/                 # 原样保留
│  ├─ core/
│  │  ├─ mod.rs               # CoreSession
│  │  ├─ state.rs             # 页面、投影、变换、开关
│  │  ├─ command.rs           # Command / Snapshot / RenderStats
│  │  └─ frame.rs             # Frame + 二进制头
│  └─ scene/
│     ├─ mod.rs               # render_viewport(page, state, w, h)
│     ├─ primitives.rs
│     ├─ transforms.rs
│     ├─ clipping.rs
│     ├─ model_page.rs
│     ├─ lighting.rs
│     ├─ textures.rs
│     └─ raytrace_page.rs
├─ src-tauri/
│  ├─ Cargo.toml
│  ├─ build.rs
│  ├─ tauri.conf.json
│  ├─ capabilities/default.json
│  ├─ icons/
│  └─ src/
│     ├─ main.rs
│     └─ lib.rs               # commands + Channel
├─ ui/
│  ├─ package.json
│  ├─ pnpm-lock.yaml
│  ├─ vite.config.ts
│  ├─ index.html
│  └─ src/
│     ├─ main.ts
│     ├─ App.vue
│     ├─ styles/
│     ├─ stores/scene.ts
│     ├─ lib/backend.ts       # Tauri / mock 两套实现
│     ├─ components/
│     │  ├─ AppShell.vue
│     │  ├─ PageTabs.vue
│     │  ├─ Viewport.vue
│     │  ├─ ControlPanel.vue
│     │  ├─ ToggleRow.vue
│     │  ├─ SliderRow.vue
│     │  └─ StatusBar.vue
│     └─ pages/
│        ├─ PrimitivesPanel.vue
│        ├─ TransformPanel.vue
│        ├─ ClipPanel.vue
│        ├─ ModelPanel.vue
│        ├─ LightingPanel.vue
│        ├─ TexturePanel.vue
│        └─ RaytracePanel.vue
└─ docs/
   ├─ Tauri-Vue迁移计划.md    # 本文件
   └─ ...                     # 现有报告与说明
```

---

## 6. Rust 核心改造

### 6.1 抽出库

当前根包只有二进制。改为：

- `src/lib.rs` 导出 `geometry`、`model`、`render`、`core`、`scene`；
- 根包保留 `graphics-lab-shot` 二进制，只用于 `--shot`；
- `src-tauri` 通过路径依赖引用根包：
  ```toml
  graphics-lab-core = { path = ".." }
  ```
- `minifb` 从核心依赖中移除，只存在于迁移前的旧实现；Tauri 阶段最终删除。

### 6.2 状态与输入解耦

`ui/app.rs` 拆成：

- `core/state.rs`：页面、投影、二维/三维变换、开关、光追参数；
- `core/command.rs`：前端命令与快照；
- `core/mod.rs`：`CoreSession` 持有模型、球体、光栅化器和状态。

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

`ui/pages.rs` 目前同时负责“场景 + 面板 + 文字”。拆为：

- **Rust `scene/`**：只画视口内的场景、网格、坐标轴、模型、球体、光追结果；
- **Vue**：画页签、标题、说明、参数、状态、快捷键提示；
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
    pub stats: RenderStats,
}
```

### 6.4 尺寸与 DPI

- 当前逻辑画布 960×640，`UI_SCALE = 1.5`，物理 1440×960；
- 新 UI 的视口尺寸由 Vue 布局决定，通过 `ResizeObserver` 传给 Rust；
- 初次实现沿用当前视口比例 **670:484**，渲染分辨率沿用 **1005×726**，保证与旧画面可对比；
- 后续可提高到 1440×960，但必须先做性能测量；不在第一阶段改变算法输出尺寸。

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
- 若 Channel 达不到 30 FPS：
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
| `SetPage` | F1–F7 切换 |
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
│ 标题 / 课程名 / 页面页签 F1–F7 / 状态徽标                  │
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
| F1 图元 | 说明、图例、算法信息 |
| F2 变换 | 旋转、中心 X/Y、平移、缩放、错切、镜像、重置 |
| F3 裁剪 | Cohen–Sutherland / Liang–Barsky 切换、测试线开关 |
| F4 模型 | 投影方式、剔除、深度、反向、三维变换、重置 |
| F5 光照 | Flat/Gouraud/Phong 切换、材质说明、耗时 |
| F6 纹理 | 颜色/凹凸/环境切换、UV/凹凸强度说明 |
| F7 光追 | 阴影、反射、采样数、重新渲染、光线数/耗时 |

### 9.3 键盘

保留现有键位：

- `F1`–`F7` 切页；
- 方向键、`Shift`、`H/J/K/L`、`Q/E/U/O`、`5/6/7`、`PgUp/PgDn`；
- `S` 保存当前视口；
- `Esc` 退出（由 Tauri 窗口处理）。

Vue 只负责把按键映射成 `Command`，不实现变换数学。

### 9.4 保存图片

- 首选：Rust 生成 PNG 字节，Tauri `dialog.save` 选路径，`fs.writeFile` 写入；
- 备选：前端 `canvas.toBlob()` 下载；
- 保留 `--shot` 的 PPM 输出用于算法回归。

---

## 10. 迁移阶段与验收

> 每个阶段单独提交；前一阶段不通过不进入下一阶段。

### Phase 0：技术验证（Spike）

- 在 `src-tauri` 建最小 Tauri 2 + Vue 工程；
- Tauri CLI 作为 `ui/package.json` 的 devDependency（`@tauri-apps/cli`）安装；
  当前机器没有全局 `cargo tauri`，不依赖全局命令；
- 用固定测试图验证 `Channel<ArrayBuffer>` 能收到 Rust 原始字节；
- 用 1005×726 RGBA 做 30/60 FPS 基准；
- 不迁移七页，不改算法。

**通过条件：**

- 前端能显示 Rust 帧；
- 无 Canvas 2D 图元绘制；
- 性能数据记录到 `docs/tauri-spike.md`；
- 若 30 FPS 不达标，先确定降分辨率/WebSocket 备选，不继续盲目开发。

### Phase 1：核心库抽取

- 新增 `src/lib.rs`；
- `App` 状态与输入从 minifb 解耦；
- `--shot` 仍输出七页 PPM；
- `minifb` 只留在旧入口，不再被核心引用。

**通过条件：**

- 67 项测试通过；
- `--shot` 七页与迁移前逐像素一致；
- `cargo clippy --all-targets -- -D warnings`、`cargo fmt --check` 通过。

### Phase 2：视口场景拆分

- `ui/pages.rs` 拆为 `scene/`；
- 移除 Rust 绘制面板/文字的部分，只保留视口场景；
- 保留网格、坐标轴、模型、球体、光追画面；
- 旧 `ui/pages.rs` 暂留作对照，不立即删除。

**通过条件：**

- 七个视口都能渲染；
- 同尺寸下与旧画面裁剪区域逐像素一致（面板区域除外）；
- 算法测试全部通过。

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

### Phase 4：Vue 完整界面

- 七个 `*Panel.vue`；
- 所有现有参数有对应控件；
- 状态快照与 Rust 对齐；
- 现代样式、响应式布局、快捷键提示、错误提示。

**通过条件：**

- 功能与旧 UI 对等；
- 无控件绕过 Rust 直接改渲染结果；
- 视觉走查通过；
- Vue 单测覆盖 store/命令映射。

### Phase 5：保存、截图、打包

- 保存 PNG；
- `pnpm tauri build` 生成 Windows 包；
- 更新应用图标、窗口标题、CSP、capabilities；
- 更新报告截图与报告正文（如需要）；
- 移除 minifb 与旧 Rust UI 代码、字体资产（确认不再使用后）。

**通过条件：**

- 安装包在干净 Windows/WebView2 环境启动；
- 七个页面截图可用于报告；
- 报告 PDF 可重建；
- 代码中不再有 minifb 窗口依赖。

### Phase 6：收尾

- 性能与内存复查；
- 错误处理、窗口关闭、渲染取消；
- README/AGENTS 更新；
- 最终提交与分支清理。

---

## 11. 总体验收标准

### 功能

- [ ] F1–F7 全部页面与任务书 1–14 项演示保留；
- [ ] 投影、剔除、深度、反向、变换、着色、纹理、光追开关全部可用；
- [ ] 键盘快捷键与旧版一致；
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
| 迁移误伤算法 | 画面/评分回退 | 视口裁剪区逐像素对比；67 项测试持续跑 |
| 报告截图管线断裂 | 报告无法更新 | Phase 5 专门处理截图；保留 `--shot` 回归 |
| 误用 Canvas/WebGL 绘制 | 被认定非自编实现 | 代码审查规则：前端只允许 `putImageData` |
| Tauri 版本/API 变动 | 构建失败 | 锁定 `pnpm-lock.yaml`/`Cargo.lock`；Spike 先验证 |
| 旧 UI 删除过早 | 无法对照 | Phase 2 保留旧 `pages.rs`，Phase 5 再删 |

---

## 13. 需要你审核确认的决策

1. **UI 范围**：是否同意“Vue 接管全部面板/文字，Rust 只渲染视口”？  
   备选是“Vue 只包一层，仍显示旧 Rust 全帧”，但这样视觉提升有限，不推荐。

2. **技术栈版本**：Tauri 2 + Vue 3 + TypeScript + Vite + pnpm，Windows 优先，是否同意？

3. **帧传输**：先用 Tauri 2 `Channel<ArrayBuffer>` 原始字节，Phase 0 基准不过再降分辨率/换 WebSocket，是否同意？

4. **`--shot` 的定位**：保留为“只输出视口 PPM”的算法回归工具；完整 UI 截图另走 Playwright/Windows 窗口截图，是否同意？

5. **旧 UI 去留**：Phase 2 暂时保留旧 `ui/pages.rs` 做逐像素对照，Phase 5 删除，是否同意？

6. **模型资产**：当前基线只包含机箱模型；SciFiHelmet 位于独立探索分支，本计划**不并入**。是否同意先只迁移 UI，不换模型？

7. **报告**：迁移完成后是否同步更新 `docs/` 报告截图与正文？本计划默认在 Phase 5 做，但可以拆出单独任务。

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
Phase 6  收尾
```

**当前只创建了分支和本计划，没有安装 Tauri/Vue 依赖，也没有修改任何 Rust 代码。**
