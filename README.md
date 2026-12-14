# 图形学绘制实验台（自编 CPU 光栅化 + 光线跟踪）

课程《计算机图形学》任务书第 (1) 类「小型图形绘制程序」的自编实现，
覆盖表中 **14 项**要求：基本图元、二维/三维变换、直线裁剪、模型读取、
观察与投影、消隐、光照、纹理、光线跟踪与阴影。

窗口只负责显示本项目计算出的像素：`minifb` 仅提供窗口、键盘与帧缓冲上传，
不参与任何绘制。光栅化、着色、纹理采样和光线跟踪全部为手写 CPU 代码，
不使用图形 API、游戏引擎或 GPU 管线。

## 运行截图

以下截图与 Word 报告中的图1-1 至图1-7 使用同一组源 PNG，均由
`graphics-lab-shot --shot --full` 生成：

| F1 图元 | F2 二维变换 | F3 直线裁剪 |
|:---:|:---:|:---:|
| <img src="docs/assets/report/fig1_1_primitives.png" width="300" alt="F1 图元"> | <img src="docs/assets/report/fig1_2_transforms.png" width="300" alt="F2 二维变换"> | <img src="docs/assets/report/fig1_3_clipping.png" width="300" alt="F3 直线裁剪"> |

| F4 Blender 模型 | F5 光照 | F6 纹理 |
|:---:|:---:|:---:|
| <img src="docs/assets/report/fig1_4_model.png" width="300" alt="F4 Blender 模型"> | <img src="docs/assets/report/fig1_5_lighting.png" width="300" alt="F5 光照"> | <img src="docs/assets/report/fig1_6_textures.png" width="300" alt="F6 纹理"> |

| F7 光线跟踪 |
|:---:|
| <img src="docs/assets/report/fig1_7_raytrace.png" width="360" alt="F7 光线跟踪"> |

Word 文档中的图片是嵌入副本，不能直接作为 Markdown 图片引用；这里直接引用
`docs/assets/report/` 下的报告源图，避免维护第二套截图。

## 运行

```powershell
cargo run -p graphics-lab-core --features legacy-minifb --bin graphics-lab-legacy --release
```

Phase 2 默认输出七页视口 PPM：

```powershell
cargo run -p graphics-lab-core --bin graphics-lab-shot --release -- --shot
```

需要旧完整页（含面板/页眉页脚，用于对照或报告）时：

```powershell
cargo run -p graphics-lab-core --bin graphics-lab-shot --release -- --shot --full
```

窗口 1440×960（逻辑布局 960×640，按 1.5 倍物理像素绘制；启动时声明 DPI 感知，
避免系统二次放大）。页面：`F1` 图元、`F2` 二维变换、`F3` 直线裁剪、`F4` 三维模型、
 `F5` 光照、`F6` 纹理、`F7` 光线跟踪；`S` 保存当前页 PPM，`Esc` 退出。

- 3D 页：`1/2/3/4` 切换一点／两点／三点透视与正交；`C` 背面剔除，`Z` Z 缓冲，
  `R` 颠倒绘制顺序；方向键与 `J/L` 旋转，`Shift+方向键/JL` 移动任意变换中心，
  `H/;`、`I/K`、`N/B` 沿 XYZ 平移，`Q/E`、`U/O`、`[/]` 分别缩放 X/Y/Z，
  `5/6/7` 独立切换三轴镜像，`PageUp/PageDown` 错切。
- 2D 页：`I/J/K/L` 平移，`A/D` 移动变换中心，`Q/E`、`U/O` 缩放，左右键旋转，
  `M` 镜像，`PageUp/PageDown` 错切。
- 裁剪页：`T` 切换 Cohen–Sutherland 与 Liang–Barsky。
- 光追页：`1` 开关阴影，`2` 开关反射，`R` 重新渲染。

## Tauri + Vue Phase 4

`src/src-core` 提供 `CoreSession`、命令、快照和原始 RGBA 帧；`src/src-tauri`
通过 Channel 发送真实视口帧，`src/ui` 的 Vue 页面用 `putImageData` 显示：

```powershell
cd src
$env:CARGO_TARGET_DIR = "D:/Code/doing_exercises/programs/target/graphics-lab-tauri"
pnpm install
pnpm tauri dev
```

页签或数字键 `1`–`7` 切页；右侧七个面板分别提供二维/三维全部变换、
裁剪算法、投影、消隐开关、光追阴影/反射/采样。所有控件只发送 `Command`，
由 Rust 的 `CoreSession` 修改唯一状态并返回快照。Tauri 在中文路径下也需要
ASCII `CARGO_TARGET_DIR`。

## 页面与要求对应


| 页 | 内容                                               | 对应要求          |
| ---- | ---------------------------------------------------- | ------------------- |
| F1 | Bresenham 直线、中点圆、边函数三角形               | 1                 |
| F2 | 平移/缩放/旋转/镜像/错切，绕任意中心复合           | 2、3              |
| F3 | Cohen–Sutherland 与 Liang–Barsky 对照            | 6                 |
| F4 | Blender 模型（OBJ + 基色/法线/AO/粗糙度/金属度/自发光）、四种投影、消隐 | 4、5、7、8、9、10 |
| F5 | 同一球体的 Flat / Gouraud / Phong 三种着色         | 11                |
| F6 | 颜色棋盘、正弦高度场凹凸、环境反射三种纹理         | 12                |
| F7 | Whitted 光线跟踪、硬阴影、三次递归反射、4× 超采样 | 13、14            |

## Blender 模型资产

F4 读取 Blender 5.3 生成的模型与贴图：

```powershell
# 在仓库根目录执行；本机 Blender 由 Scoop 提供
blender -b -P assets/blender/make_model.py
```

脚本完成建模、倒角、UV Smart Project、高模细分/位移、低模 OBJ 导出，以及 512×512 基色/法线/AO/粗糙度/金属度/自发光 PNG：


| 文件                               | 用途                                 |
| ------------------------------------ | -------------------------------------- |
| `assets/blender/make_model.py`     | 可复现的 Blender 建模脚本            |
| `assets/blender_model.blend`       | Blender 源场景，便于继续编辑         |
| `assets/blender_model.obj`         | 运行时读取的三角网格（含 `vt`/`vn`） |
| `assets/blender_model_texture.png` | 运行时嵌入的基色纹理                 |
| `assets/blender_model_normal.png`  | 运行时嵌入的切线空间法线贴图         |
| `assets/blender_model_ao.png`      | 运行时嵌入的环境光遮蔽贴图           |
| `assets/blender_model_roughness.png` | 运行时嵌入的粗糙度贴图             |
| `assets/blender_model_metallic.png` | 运行时嵌入的金属度贴图               |
| `assets/blender_model_emissive.png` | 运行时嵌入的自发光 RGB 贴图          |

OBJ 和 PNG 都通过 `include_str!`/`include_bytes!` 编译进可执行文件，运行时不需要
外部资产文件。模型在 Blender 中按 Z-up 建模，导出时转换为程序的 Y-up；带徽标的
正面朝向程序的 +Z 相机。

## 程序图标

`assets/make_icon.py` 生成 `assets/graphics_lab.ico`（16–256 px 多尺寸，线框立方体 +
橙色光球）。`assets/graphics_lab.rc` 声明图标资源，`src/src-core/build.rs` 用 MinGW 的 `windres`
把它链接进可执行文件，不增加运行时依赖。窗口创建后
`src/src-core/src/bin/legacy.rs` 通过 `LoadIconW` 和 `WM_SETICON` 使用同一资源，
标题栏与任务栏也显示该图标；可执行文件使用 Windows GUI 子系统，双击启动不会额外弹出控制台窗口。

```powershell
python assets/make_icon.py
cargo build -p graphics-lab-core --features legacy-minifb --bin graphics-lab-legacy --release
```

## 代码结构

Rust 核心在 `src/src-core/`，模块按职责分为四组：`ui/` 负责应用状态、页面与字体，`render/` 负责画布、光栅化、着色与光追，`geometry/` 负责二维/三维数学，`model/` 负责网格模型。根 `Cargo.toml` 是 workspace；`src/src-tauri/` 与 `src/ui/` 是 Phase 0 Tauri/Vue 外壳。


| 文件                     | 职责                                             |
| -------------------------- | -------------------------------------------------- |
| `src/src-core/build.rs`  | 用 `windres` 把程序图标链接进 Windows 可执行文件 |
| `src/src-core/src/bin/legacy.rs` | 交互窗口与旧 `minifb` 键位入口 |
| `src/src-core/src/bin/shot.rs` | `--shot` 视口 PPM；`--shot --full` 旧完整页 |
| `src/src-core/src/ui/app.rs` | 应用状态、七页分派、键盘映射、二维变换与光追缓存 |
| `src/src-core/src/ui/pages.rs` | 七页绘制，以及页眉、页脚、网格与面板文字 |
| `src/src-core/src/ui/font.rs` | 中文位图字体绘制（正文 16px、标题 24px） |
| `src/src-core/src/ui/font_data.rs` | 由脚本生成的字形索引、步进与二进制图集引用 |
| `src/src-core/src/render/canvas.rs` | 帧缓冲、逻辑坐标缩放、基本图元、混合与 PPM |
| `src/src-core/src/geometry/geom2d.rs` | 矩形、两种直线裁剪、3×3 仿射矩阵 |
| `src/src-core/src/geometry/geom3d.rs` | 4×4 变换、法线矩阵、LookAt、正交与透视投影 |
| `src/src-core/src/model/mesh.rs` | OBJ 读取（v/vt/vn）、属性补全、程序化球体 |
| `src/src-core/src/render/pipeline.rs` | 齐次裁剪、透视校正、背面剔除、Z 缓冲与三种着色 |
| `src/src-core/src/render/shade.rs` | Blinn–Phong/PBR、法线/AO/粗糙度/金属度/自发光 |
| `src/src-core/src/render/texture.rs` | PNG 解码、UV 环绕与双线性采样 |
| `src/src-core/src/render/raytrace.rs` | 球体/平面求交、硬阴影、递归反射与色调编码 |

## 实现要点

- **光栅化**：三角形先在齐次空间用六个平面裁剪，世界坐标、法线与 UV 随裁剪
  一起插值；屏幕空间用边函数求重心坐标，属性按 `1/w` 做透视校正。
- **光照**：单方向光 + 环境项的 Blinn–Phong；Flat 用面法线，Gouraud 在顶点
  着色后插值，Phong 逐像素插值并归一化法线。法线用模型矩阵的逆转置变换。
- **纹理**：OBJ 的 `vt` 或球体经纬 UV；颜色纹理为 8×8 棋盘，几何纹理用正弦
  高度场梯度扰动法线，环境纹理按反射方向采样程序化天空与太阳；F4 另外读取
  Blender 导出的 512×512 基色 PNG；法线 PNG 由低模复制出高模（Simple Subdivision + Displace）
  后经 Cycles selected-to-active 烘焙，运行时按切线空间采样并扰动 Phong 法线；
  AO PNG 只乘到环境项和漫反射项，不压暗高光；粗糙度与金属度 PNG 驱动
  近似的 metallic-roughness BRDF，金属材质用基色作为 F0；自发光 PNG 直接加到
  最终颜色。
- **光线跟踪**：解析球体与棋盘平面求交；阴影射线按光源距离截断；反射递归
  三次，主光线 2×2 超采样，最后做 gamma 编码。
- **界面与字体**：界面文案全部为中文；正文 16px、标题 24px，字形由
  Noto Sans SC（SIL OFL 1.1）离屏栅格化后以 alpha 图集嵌入，运行时不需要
  系统字体。`assets/make_font.py` 扫描界面字符串重新生成
  `src/src-core/src/ui/font_data.rs` 与 `assets/ui_font_*.bin`。
- **高清布局**：画布保持 960×640 逻辑坐标，所有图元、文字和面板按 1.5 倍
  换算到 1440×960 物理像素；光栅化器与光追图也按物理分辨率工作。

## 构建与测试

```powershell
cargo test -p graphics-lab-core  # 67 项单元测试
cargo clippy -p graphics-lab-core --all-targets -- -D warnings
cargo fmt --all --check
```

前端测试与构建：

```powershell
cd src
pnpm --dir ui run test:unit
pnpm --dir ui build
```

`graphics-lab-shot --shot` 生成七个视口 PPM（普通页 1005×726，光追 1005×717）；
加上 `--full` 则生成旧 1440×960 完整页。PPM 已在 `.gitignore` 中忽略。

## 文档与报告

- `docs/《计算机图形学》课程考查任务书.docx`：题目与分档要求。
- `docs/计算机图形学考查报告模板.docx`：报告版式模板。
- `docs/计算机图形学考核报告-刘航宇-小型图形绘制程序.docx` / `.pdf`：课程报告，
  按“格式要求.docx”排版（正文小四宋体 1.3 倍行距、数字英文 Times New Roman、
  三级标题、三线表、图/表/公式按章编号、目录与页眉页脚规范）。封面保持模板原样，
  序号、姓名、班级、学号、题目、作品类型与日期由使用者自行填写。
- `docs/build_report.py`：重新生成报告并调用 Word COM 更新目录、导出 PDF。
  依赖 python-docx、Pillow、PyMuPDF、pywin32 与本机 Word；完整界面截图由
  `--shot --full` 生成，Phase 2 视口用 `--shot`。
  附录代码按顺序从 `docs/代码插入部分.docx` 读取，行数或内容不一致会直接报错；
  构建结束会检查目录是否为 1 页，不是则直接报错。
  排版、代码着色、公式、正文和导出拆分在 `docs/report/`，`build_report.py` 只保留入口。
- `docs/assets/report/`：七页界面截图，以及 `fig2_1_architecture.drawio`、
  `fig2_2_pipeline.drawio` 两份流程图源文件和对应的 `.drawio.svg` 矢量导出。
  修改流程图后用 draw.io 重新导出 SVG；`docs/build_report.py` 由 Word 把 SVG 嵌入
  DOCX，并保存 PNG 回退副本。

注：任务书的「成绩上限」指该类最好成绩，完成质量不足仍会降级；本实现未包含
折射、软阴影等扩展。
