# Repository Guidelines

## Project Overview

河南理工大学《计算机图形学》课程考查的「小型图形绘制程序」（任务书第 (1) 类，自编实现，目标 IV 类）。
Rust 2021，纯 CPU 软件光栅化；`minifb` 只负责窗口、键盘事件与像素缓冲显示，**不参与任何绘制算法**。
仓库根即 Cargo 项目；`docs/` 只放课程下发的 DOCX。

## Architecture & Data Flow

```
main           窗口循环 / --shot 出图
 └─ app        App 状态、页面分派、键位映射、二维矩阵组合
     └─ pages  四页画面（图元 / 二维变换 / 直线裁剪 / 三维模型）
         ├─ canvas     帧缓冲、Bresenham 直线、中点圆、三角形与矩形填充、PPM
         ├─ geom2d     矩形 + Cohen–Sutherland / Liang–Barsky + 3×3 仿射
         ├─ geom3d     4×4 变换、LookAt、正交/透视投影
         ├─ pipeline   齐次视锥裁剪 → NDC → 背面剔除 → Z 缓冲 → 三角形填充
         ├─ mesh       OBJ 解析（v/f、负索引、扇三角化）与包围盒归一化
         └─ font       5×7 位图字体
```

- 坐标：画布左上角为原点、y 向下；颜色 `0x00RRGGBB`；深度在 NDC 内 `[-1,1]`，越小越近。
- 二维矩阵按列向量约定复合；`about(pivot)` 表示绕任意点应用当前变换。
- 三维管线顺序固定：模型 → LookAt → 投影 → 齐次裁剪 → 透视除法 → 剔除/深度 → 填充。
- 渲染无随机性：同参数、同窗口尺寸的输出必须逐字节一致。

## Commands

```bash
cargo run --release                 # 交互窗口
cargo run --release -- --shot       # 输出四页 PPM（当前目录）
cargo test                          # 39 项单测
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

## Conventions

- 注释用中文，解释「为什么」；公开项与模块写文档注释。
- 模块职责单一：`canvas` 只管像素与图元，`geom2d/geom3d` 只管数学，`pipeline` 只管三维光栅化，
  `app` 只管状态与输入，`pages` 只管画面，`font` 只管字形。
- 依赖克制：新增 crate 前先证明标准库做不到；目前仅 `minifb`。
- CLI 非法输入可 `panic!`（单机离线工具）；文件写出返回 `io::Result`。
- 提交信息用中文 conventional style（`feat:`、`fix:`、`refactor:`、`chore:`）。

## Verification

- 改渲染逻辑：`cargo test` + `clippy`，再 `--shot` 出四页，与改动前 PPM 用 `cmp` 比对；
  画面变化必须是有意为之并在回复中说明。
- 改窗口/输入：实际启动窗口并操作对应按键，不能只看编译通过。
- 报告公式必须使用 Word 公式对象（OMML），不要用纯文本上下标。
- 提交材料命名：报告 PDF 为「图形学考核报告-序号-姓名-题目」，代码压缩包为「图形学程序-序号-姓名-题目」。

## Boundaries

- 不使用图形 API、游戏引擎或 GPU 渲染管线。
- `docs/` 下两份 DOCX 为课程下发文件，保持原样，不要改写。
- `*.ppm` 与 `target/` 为生成物，已被 `.gitignore` 忽略，不要入库。
