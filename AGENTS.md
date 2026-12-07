# Repository Guidelines

## Project Overview

河南理工大学《计算机图形学》课程考查的「小型图形绘制程序」（任务书第 (1) 类，自编实现），
覆盖任务书 14 项：基本图元、二维/三维变换、直线裁剪、模型读取、观察与投影、消隐、
光照、纹理、光线跟踪与阴影。
Rust 2021，纯 CPU 软件光栅化 + 光线跟踪；`minifb` 只负责窗口、键盘事件与像素缓冲显示，
**不参与任何绘制算法**。界面为中文，逻辑布局 960×640 按 1.5 倍绘制到 1440×960 物理像素；
启动时声明 DPI 感知。仓库根即 Cargo 项目；`docs/` 放课程下发的 DOCX、报告生成脚本与图表。

## Architecture & Data Flow

```
build.rs                    将 Windows 图标资源链接进 exe（windres）
src/
├─ main.rs                  窗口循环 / --shot 出图；GUI 子系统，加载窗口图标
├─ ui/
│  ├─ app.rs                App 状态、七页分派、键位映射、二维矩阵组合、光追缓存
│  ├─ pages.rs              七页画面（图元/二维变换/直线裁剪/Blender 模型/光照/纹理/光线跟踪）
│  ├─ font.rs               中文字形图集（正文 16px / 标题 24px，Noto Sans SC OFL）
│  └─ font_data.rs          生成的字形索引、步进与位图
├─ render/
│  ├─ canvas.rs             逻辑坐标缩放、帧缓冲、基本图元、blit、alpha 混合、PPM
│  ├─ pipeline.rs           齐次裁剪 → NDC → 背面剔除 → Z 缓冲 → 着色/纹理填充
│  ├─ shade.rs              Blinn–Phong/PBR、法线/AO/粗糙度/金属度/自发光
│  ├─ texture.rs            PNG 解码、UV 环绕、双线性采样
│  └─ raytrace.rs           球体/平面求交、硬阴影、递归反射、超采样
├─ geometry/
│  ├─ geom2d.rs             矩形 + Cohen–Sutherland / Liang–Barsky + 3×3 仿射
│  └─ geom3d.rs             4×4 变换、法线逆转置、LookAt、正交/透视投影
└─ model/
   └─ mesh.rs               OBJ（v/vt/vn、负索引）、属性补全、程序化球体
assets/
├─ blender/make_model.py       Blender 建模/UV/贴图/导出脚本
├─ blender_model.obj           F4 运行时网格（嵌入二进制）
├─ blender_model_texture.png   F4 基色纹理（嵌入二进制）
├─ blender_model_normal.png    F4 高模烘低模法线纹理（嵌入二进制）
├─ blender_model_ao.png       F4 环境光遮蔽纹理（嵌入二进制）
├─ blender_model_roughness.png F4 粗糙度纹理（嵌入二进制）
├─ blender_model_metallic.png F4 金属度纹理（嵌入二进制）
├─ blender_model_emissive.png F4 自发光纹理（嵌入二进制）
├─ graphics_lab.ico          Windows 程序图标（多尺寸）
├─ graphics_lab.rc           图标资源脚本
├─ make_icon.py              可复现的图标生成脚本
└─ blender_model.blend         Blender 源场景
```

依赖方向：`ui → render → geometry/model`，`geometry` 与 `model` 不反向依赖；
`ui::app` 与 `ui::pages` 是界面层内的双向引用。

- 坐标：画布左上角为原点、y 向下；颜色 `0x00RRGGBB`；深度在 NDC 内 `[-1,1]`，越小越近。
- 二维矩阵按列向量约定复合；`about(pivot)` 表示绕任意点应用当前变换。
- 三维管线顺序固定：模型 → LookAt → 投影 → 齐次裁剪 → 透视除法 → 剔除/深度 → 填充。
- 着色属性（世界坐标、法线、UV）随裁剪一起插值，屏幕空间按 `1/w` 做透视校正。
- 渲染无随机性：同参数、同窗口尺寸的输出必须逐字节一致。

## Commands

```bash
cargo run --release                 # 1440×960 交互窗口（F1–F7 切页）
cargo run --release -- --shot       # 输出七页 PPM（当前目录）
cargo test                          # 61 项单测
cargo clippy --all-targets -- -D warnings
cargo fmt --check
blender -b -P assets/blender/make_model.py  # 重新生成 F4 的 OBJ/PNG/BLEND
"D:/settings/Language/Python/venvs/uv_env/Scripts/python.exe" docs/build_report.py  # 重建报告并导出 PDF
```

## Conventions

- 注释用中文，解释「为什么」；公开项与模块写文档注释。
- 模块职责单一：`render::canvas` 只管像素、缩放与图元，`geometry::geom2d/geom3d` 只管数学，
  `render::pipeline` 只管光栅化，`render::shade` 只管光照/纹理，`render::raytrace` 只管光线求交，
  `ui::app` 只管状态与输入，`ui::pages` 只管画面。
- 依赖克制：新增 crate 前先证明标准库做不到；目前为窗口 `minifb` 与 PNG 解码 `png`。
- 修改界面文字后必须运行 `assets/make_font.py` 重新生成字形，再 `cargo fmt`；
  字体只覆盖脚本扫描到的字符，缺字会退化为空白。
- CLI 非法输入可 `panic!`（单机离线工具）；文件写出返回 `io::Result`。
- 提交信息用中文 conventional style（`feat:`、`fix:`、`refactor:`、`chore:`）。

## Verification

- 改渲染逻辑：`cargo test` + `clippy`，再 `--shot` 出七页；同分辨率下视口与面板应与
  改动前逐像素一致（文案与布局有意更新时改为目视检查），新页面必须目视检查。
- 改窗口/输入：实际启动窗口并操作对应按键，不能只看编译通过。
- 报告公式必须使用 Word 公式对象（OMML），不要用纯文本上下标。
- 改报告后重新运行 `docs/build_report.py`，用 Word COM 更新目录页码并导出 PDF；脚本会检查目录是否为 1 页，超过则报错。随后逐页检查目录、页眉页脚、图表编号与公式渲染。
- 附录代码以 `docs/代码插入部分.docx` 为输入；`docs/report/code_blocks.py` 按顺序读取，并统一套用 Rust 语法配色（关键字、类型、函数、变量、数字、常量），行数或内容不一致时直接报错。
- 报告脚本拆分在 `docs/report/`：`builder.py` 负责文档与排版，`code_blocks.py` 负责代码，`omml.py` 负责公式，`content.py` 负责正文，`export.py` 负责 Word COM 与 PDF；入口仍为 `docs/build_report.py`。
- 流程图源文件是 `docs/assets/report/*.drawio`，编辑后导出同名 `.drawio.svg`；报告构建时由 Word 嵌入 SVG，不直接改 PNG。
- 提交材料命名：报告 PDF 为「图形学考核报告-序号-姓名-题目」，代码压缩包为「图形学程序-序号-姓名-题目」。

## Boundaries

- 不使用图形 API、游戏引擎或 GPU 渲染管线。
- `docs/` 下课程下发的 DOCX 保持原样，不要改写；报告、生成脚本与图表放在 `docs/` 和
  `docs/assets/report/`。
- `*.ppm` 与 `target/` 为生成物，已被 `.gitignore` 忽略；PNG 截图若入库需放 `docs/assets/`。
