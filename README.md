# 图形学绘制实验台（自编 CPU 光栅化）

课程《计算机图形学》任务书第 (1) 类「小型图形绘制程序」的自编实现，目标 IV 类（前 10 项）。
Rust 2021，纯 CPU 光栅化：窗口只负责显示本项目计算出的像素，直线、圆、三角形填充、
二维/三维变换、直线裁剪、OBJ 读取、观察与投影、背面剔除和 Z 缓冲全部手写，
不使用图形 API 或游戏引擎。

## 运行

```powershell
cargo run --release
```

离线输出四页 PPM（供报告插图）：

```powershell
cargo run --release -- --shot
```

默认窗口 960×640。`F1` 图元、`F2` 二维变换、`F3` 直线裁剪、`F4` 立方体；
`S` 保存当前页 PPM，`Esc` 退出。

- 3D 页：`1/2/3/4` 切换一点／两点／三点透视与正交投影；`C` 背面剔除，`Z` Z 缓冲，
  `R` 颠倒三角形遍历顺序；方向键与 `J/L` 旋转，`Shift+方向键/JL` 移动任意变换中心，
  `H/;`、`I/K`、`N/B` 沿 XYZ 平移，`Q/E` 缩放，`M` 镜像，`PageUp/PageDown` 错切。
- 2D 页：`I/J/K/L` 平移，`A/D` 移动变换中心，`Q/E`、`U/O` 缩放，左右键旋转，
  `M` 镜像，`PageUp/PageDown` 错切。
- 裁剪页：`T` 切换 Cohen–Sutherland 与 Liang–Barsky。

## 代码结构

| 文件 | 职责 |
|---|---|
| `src/main.rs` | 平台入口：窗口事件循环与 `--shot` 出图 |
| `src/app.rs` | 应用状态、页面分派、键盘映射与二维变换组合 |
| `src/pages.rs` | 四页绘制，以及页眉、页脚、网格与面板文字 |
| `src/font.rs` | 5×7 位图字体 |
| `src/canvas.rs` | 帧缓冲与基本图元（Bresenham、中点圆、三角形、矩形、PPM） |
| `src/geom2d.rs` | 矩形、两种直线裁剪、3×3 仿射矩阵 |
| `src/geom3d.rs` | 4×4 变换、LookAt、正交与透视投影 |
| `src/mesh.rs` | OBJ 读取、面三角化与归一化 |
| `src/pipeline.rs` | 齐次视锥裁剪、背面剔除与 Z 缓冲光栅化 |

## 覆盖的课程要求

- 基本图元光栅化：各卦限 Bresenham 直线、中点圆、边函数填充三角形。
- 二维基本/复合变换：平移、缩放、旋转、反射、错切；绕任意中心的旋转与缩放。
- 三维基本/复合变换：4×4 齐次矩阵组合及绕任意点的共轭变换。
- 直线裁剪：Cohen–Sutherland 区域码裁剪、Liang–Barsky 参数裁剪。
- 3D 模型读取与显示：OBJ 顶点/面解析、扇形三角化、包围盒归一化。
- 观察变换与投影：LookAt、正交、一点／两点／三点透视。
- 消隐：齐次视锥裁剪、背面剔除、Z 缓冲（均可现场开关对照）。

## 未覆盖

V、VI 类的光照（Flat/Gouraud/Phong）、纹理映射（颜色/几何/环境）与选做光追、阴影未实现。
任务书的成绩上限按完成档位认定，不代表完成即得该档。

## 文档

- `docs/《计算机图形学》课程考查任务书.docx`：题目与分档要求。
- `docs/计算机图形学考查报告模板.docx`：报告版式模板。

## 构建

```powershell
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```
