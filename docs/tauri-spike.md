# Tauri + Vue Phase 0 Spike

状态：**通过**（2026-12-14）
范围：只验证 Tauri 2 外壳、Vue 显示、原始字节 Channel、性能与 Windows 捕获；没有迁移七页，也没有改动 Rust 图形算法。

> **历史 Spike 记录：**Phase 0–6 已完成并合入 `main`；下文“下一步”“Phase 6
> 再决定”等为当时的记录。当前运行、构建与验收以 `README.md` 和 `AGENTS.md` 为准。

## 环境

| 项 | 值 |
|---|---|
| 系统 | Windows，WebView2 |
| Rust | `rustc 1.99.1` |
| Tauri | `tauri 2.13.1` / `tauri-build 2.8.1` |
| Tauri CLI | `@tauri-apps/cli 2.13.1` |
| Vue / Vite | `vue 3.5.47` / `vite 8.4.3` |
| Node / pnpm | `v24.24.0` / `12.29.0` |

目录：

```text
src/
├─ package.json              # pnpm + @tauri-apps/cli
├─ pnpm-workspace.yaml
├─ src-tauri/                # 最小 Tauri 2 工程
│  ├─ capabilities/default.json
│  ├─ icons/icon.ico
│  ├─ src/lib.rs             # send_test_frame / stream_test_frames
│  └─ tauri.conf.json
└─ ui/                       # Vue 3 + Vite
   └─ src/App.vue
```

## 验证结果

### 1. 原始字节 Channel

Rust 生成 16 字节头 + RGBA8，每帧：

- 宽度 `1005`
- 高度 `726`
- 总字节 `2,918,536`
- magic `GLF2`

前端用 `Channel<ArrayBuffer>` 接收，只调用：

```ts
ctx.putImageData(new ImageData(rgba, width, height), 0, 0);
```

实测首帧像素为 `[0, 0, 7, 255]`，与 Rust 测试帧公式一致；页面显示帧号、分辨率、字节数，没有走 JSON 数字数组。

Rust 命令：

- `send_test_frame`：每帧一次 `invoke`，每次新建 Channel；
- `stream_test_frames`：单次 `invoke`，同一 Channel 连续发送 60 帧。

### 2. 性能

测试分辨率固定 `1005×726`、RGBA8、60 帧：

| 模式 | 收到 | 总耗时 | FPS | 结论 |
|---|---:|---:|---:|---|
| 每帧一次 `invoke` | 60/60 | ≈4.1 s | **14.6** | IPC/Channel 建立开销明显，不满足 30 FPS |
| 单 Channel 流式 60 帧 | 60/60 | ≈1.49 s | **40.2** | 达到 30 FPS 门槛 |

流式模式 Rust 构造 60 帧约 `1432 ms`，`invoke` 返回约 `1468 ms`；前端 `putImageData` 包含在总耗时内。

**决定：** Phase 3 不采用“每帧一次 invoke”。使用持久 Channel/单次流式命令发送连续帧；静态交互仍可按需渲染一帧。当前数据表明瓶颈是每帧 IPC 建立，不是 2.9 MB 原始字节带宽，因此暂不降分辨率、不启用 WebSocket 备选。

### 3. Windows 窗口捕获

对运行中的 Tauri 窗口调用 `PrintWindow`：

| flags | 结果 |
|---:|---|
| `1`（`PW_CLIENTONLY`） | 返回成功，但客户区为空白白色，不能作为截图 |
| `2`（`PW_RENDERFULLCONTENT`） | 捕获到标题栏、Vue 界面和 Rust 帧 |
| `3`（`PW_CLIENTONLY \| PW_RENDERFULLCONTENT`） | 捕获到客户区内容 |

捕获尺寸 `1440×960`。证据：[tauri-spike-window.png](tauri-spike-window.png)。

结论：WebView2 不是必然黑屏；使用 `PrintWindow` flags `2`/`3` 可获得完整界面。
Phase 5 后续改用 CDP 抓取完整界面（见下节），手工截图仍作为兜底。

### 4. 工具链问题

1. **中文仓库路径导致 `dlltool` 失败。** Tauri 依赖（`windows-sys`、`getrandom` 等）在含中文的 `target` 路径下调用 MinGW `dlltool`，def 文件路径被错误编码。
   解决：构建/运行时设置 ASCII 目标目录，例如：

   ```powershell
   $env:CARGO_TARGET_DIR = "D:/Code/doing_exercises/programs/target/graphics-lab-tauri"
   cd src
   pnpm tauri dev
   ```

   这是环境约束，不是最终交付路径；当前构建命令统一使用 ASCII
   `CARGO_TARGET_DIR`，见 `README.md`。

2. **`crate-type` 不能同时保留 `staticlib`/`cdylib`/`rlib`。** Windows GNU 链接时出现
   `too many exported symbols`。桌面 Phase 0 只使用：

   ```toml
   [lib]
   crate-type = ["rlib"]
   ```

   移动端需要时再拆 target。

3. **Tauri CLI 目录布局可用。** 从 `src/` 执行 `pnpm tauri dev`，CLI 正确找到
   `src/src-tauri`；`beforeDevCommand` 为 `pnpm --dir ui dev`，Vite 监听
   `127.0.0.1:1420`。不需要根目录 `src-tauri` 副本或符号链接。

4. **前端构建通过。** `pnpm --dir ui build` 执行 `vue-tsc --noEmit && vite build` 成功。

## 复现命令

```powershell
cd src
pnpm install
$env:CARGO_TARGET_DIR = "D:/Code/doing_exercises/programs/target/graphics-lab-tauri"
pnpm --dir ui build
pnpm tauri dev
```

Tauri 外壳单测：

```powershell
cd src/src-tauri
$env:CARGO_TARGET_DIR = "D:/Code/doing_exercises/programs/target/graphics-lab-tauri"
cargo test
```

## Phase 0 结论

- [x] 最小 Tauri 2 + Vue 3 工程可启动；
- [x] `Channel<ArrayBuffer>` 收到 Rust 原始 RGBA 字节；
- [x] 前端只 `putImageData`，没有 Canvas 2D 图元绘制；
- [x] 1005×726 流式帧达到 **40.2 FPS**，通过 30 FPS 门槛；
- [x] Windows `PrintWindow` 可捕获 WebView2 内容；
- [x] 记录中文路径与 `crate-type` 两个工具链坑。

后续已完成：Phase 1 核心库抽取并建立像素 golden 基线；当前实现见
`README.md` 与 `AGENTS.md`。

## Phase 5 补充（2026-12-14）

### 保存 PNG

- Tauri 命令 `save_png(path)` 由 Rust 重新渲染当前页并调用 `Canvas::save_png`；
  Vue 只负责 `dialog.save` 选路径。
- 实测 F7 保存为 `1005×717` RGB PNG，文件 349 KiB；`Canvas` 单测检查 PNG
  签名与 IHDR 尺寸。

### release 性能

- `pnpm tauri build --no-bundle` 生成 release 可执行文件。
- F7 光追页：`9,374,130` 条光线，`429.6 ms`（当前机器，release）。
- 七页 CDP 截图总耗时约 5 秒，包含页面切换与光追缓存。

### 七页截图

- 原生 `PrintWindow` 在 125% DPI 下返回 `1440×960`，只包含 WebView2 布局的
  左侧部分，右侧面板被裁掉；不能作为完整 UI 截图。
- 改用真实 WebView2 的 CDP `Page.captureScreenshot`，输出 `1800×1200`
  （1440×960 逻辑窗口 × 1.25 DPI），七页完整。
- 脚本：`docs/qa/capture_ui.mjs`；输出：`docs/assets/tauri/1-*.png`…`7-*.png`。
- 不是 Playwright mock：连接的是运行中各应用的 WebView2 页面。

### NSIS 安装包

- `pnpm tauri build` 生成
  `target/graphics-lab-tauri/release/bundle/nsis/Graphics Lab_0.1.0_x64-setup.exe`
  （4.81 MiB，x64）。
- 静默安装到 `D:/graphics-lab-phase5`（NSIS `/S /D=...`）返回 0；
  从安装目录启动后 Vue 页面、Rust 核心和 1005×726 画布均正常。
- 静默卸载返回 0，安装目录已移除；未保留系统级安装。
- 安装包内含 `WebView2Loader.dll`；目标 Windows 仍需 WebView2 运行时。

### 清理

- 已删除 `minifb`、`legacy-minifb` feature、`graphics-lab-legacy`、旧
  `src/src-core/src/ui/`、字体图集与 `assets/make_font.py`。
- 七页视口 golden 已按“移除视口内旧字体标签”重新生成；其余像素不变。
