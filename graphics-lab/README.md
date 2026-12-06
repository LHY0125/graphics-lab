# 图形学绘制实验台（IV 类保底项目）

纯 CPU 自编光栅化：窗口仅用于显示自行生成的 `0x00RRGGBB` 像素缓冲；直线、圆、三角形覆盖、裁剪、齐次裁剪、投影和深度测试都由本项目计算。

## 运行

```powershell
cd graphics-lab
cargo run --release
```

离线输出四个演示页到当前目录（各一张 PPM，供报告插图）：

```powershell
cargo run --release -- --shot
```

默认窗口 960×640。按 `F1` 图元、`F2` 二维变换、`F3` 直线裁剪、`F4` 立方体。`S` 保存当前页 PPM；3D 页 `1/2/3/4` 切换一点／两点／三点透视和正交投影，`C` 背面剔除，`Z` Z 缓冲，`R` 颠倒三角形遍历顺序。3D 页方向键和 `J/L` 旋转，`H/;`、`I/K`、`N/B` 沿 XYZ 平移，`Shift+方向键/JL` 调整任意变换中心，`Q/E` 缩放，`M` 镜像，`PageUp/PageDown` 错切。2D 页 `I/J/K/L` 平移，`A/D` 移变换中心，`Q/E`、`U/O` 缩放，左右键旋转，`M` 镜像，`PageUp/PageDown` 错切；`T` 切换两种直线裁剪算法。

## 代码结构

| 文件 | 职责 |
|---|---|
| `src/main.rs` | 平台入口：窗口事件循环与 `--shot` 出图 |
| `src/app.rs` | 应用状态、页面分派、键盘映射与二维变换组合 |
| `src/pages.rs` | 四页绘制，以及页眉、页脚、网格与面板文字 |
| `src/font.rs` | 5×7 位图字体 |
| `src/canvas.rs` | 帧缓冲与基本图元（Bresenham、中点圆、三角形、矩形、PPM） |
| `src/geom2d.rs` | 矩形、Cohen–Sutherland / Liang–Barsky 裁剪、3×3 仿射矩阵 |
| `src/geom3d.rs` | 4×4 变换、LookAt、正交与透视投影 |
| `src/mesh.rs` | OBJ 读取、面三角化与归一化 |
| `src/pipeline.rs` | 齐次视锥裁剪、背面剔除与 Z 缓冲光栅化 |

## IV 类覆盖

- 基本图元：各八分区 Bresenham 直线、中点圆、边函数填充三角形。
- 二维基本/复合变换：齐次矩阵的平移、缩放、旋转、反射、错切；绕任意中心缩放与旋转。
- 三维基本/复合变换：4×4 齐次矩阵组合以及绕任意点的共轭变换。
- 直线裁剪：Cohen–Sutherland 区域码裁剪、Liang–Barsky 参数裁剪。
- OBJ 模型、LookAt 观察变换、正交和一点/两点/三点透视投影。
- 齐次视锥裁剪、可切换背面剔除、可切换 Z 缓冲。

## IV 类未覆盖的更高档项目

Flat/Gouraud/Phong 光照、颜色/几何/环境纹理及选做光追阴影不属于当前 IV 类保底范围。评分上限由任务书分档规定，不代表质量保证。
