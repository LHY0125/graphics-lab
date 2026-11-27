# 引力透镜黑洞动画（自写渲染管线）

用 Rust 从零实现一条完整的渲染管线，生成一段 25 秒的《星际穿越》式黑洞短片：
光线沿弯曲时空的零测地线传播，吸积盘背面发出的光绕过黑洞顶部与底部到达相机，
在阴影外侧堆出光子环。**不使用任何图形 API、游戏引擎或第三方 crate**，
每一帧的每个像素都由本仓库的代码算出。

![成片分镜](docs/assets/report/fig1_storyboard.png)

## 成果

| 项 | 值 |
|---|---|
| 规格 | 1920×1080、30 fps、750 帧、25.0 秒 |
| 结构 | 座舱段 5 s（150 帧）+ 贴地飞行段 20 s（600 帧） |
| 成片 | `renders/blackhole_1080p30_final.mp4`（无音轨）、`renders/blackhole_1080p30_scored.mp4`（含配乐） |
| 编码 | H.264 CRF 16、AAC 192k，约 15 MB |
| 与参考片的色调对齐 | 平均亮度 79（参考 82–86）、近黑像素 10.5%（9.9–11.2%）、亮部饱和中位 48（调色前 22） |

画面里可验证的物理量：光子球 `1.5 r_s`、临界碰撞参数 `2.598 r_s`、
最内稳定圆轨道 `3 r_s`、ISCO 轨道速度 `0.5c`。

## 技术要点

1. **测地线积分**：史瓦西时空的零测地线在笛卡尔形式下等价于中心力场
   `a = −1.5·h²·x/r⁵`，`h = |x×v|` 沿光线守恒，用 RK4 积分，`dt = clamp(0.12 r, 0.02, 0.7)`。
2. **体积吸积盘**：云顶高度场由两个尺度的分形噪声决定（含脊状项 `1−|2h−1|`），
   密度取峰状噪声的 1.8 次幂；发光 = 密度 × 朝内缘光源的光深 × 顶面浮雕，
   沿视线按 0.07 r_s 的子步前向合成。
3. **大气与天空**：包裹黑洞的稀薄辉光柔化阴影边缘，逃逸光线叠加贴近地平线的暖色天空辉光。
4. **薄透镜景深**：光圈内抖动着色器原点并交于焦平面，近景自然化开。
5. **光栅段**：`Mat4` 平移/旋转/缩放/透视/look_at、近平面裁剪、三角形重心坐标光栅化、
   Z-buffer、Phong 着色与视线切向的轮廓光；飞船按 2×2 超采样后与背景合成，
   HUD 用 Bresenham 直线、中点圆与 Cohen–Sutherland 裁剪。
6. **双实现**：`blackhole/`（Rust，f64，权威）与 `gpu/`（CuPy，f32，CUDA 移植），
   同一采样序列下 4 spp 对齐 **PSNR 85.00 dB**。

## 目录结构

```
blackhole/          Rust 权威实现（14 个模块，零依赖）
  src/trace.rs        测地线积分与终止条件
  src/volume.rs       体积盘、大气辉光
  src/disk.rs         薄盘、黑体色温
  src/sky.rs          立方体贴图星场
  src/camera.rs       相机与薄透镜
  src/post.rs         ACES、泛光、去饱和
  src/xform.rs        Mat4 / 透视 / look_at / Mat3
  src/raster.rs       光栅化、Z-buffer、Phong、轮廓光
  src/hud.rs          Bresenham、中点圆、裁剪
  src/obj.rs          OBJ 解析
gpu/                Python + CuPy 的 f32 移植与流水线脚本
assets/             环状飞船 OBJ（3296 三角形）与 Blender 生成脚本
docs/               任务书、模板、调研、选题申请、课程报告与配图
refs/               论文、剧照、参考基线（只读素材，不入库）
tools/              第三方参考实现 gr_raytracer（MIT，只读，不入库）
renders/            成片与帧序列（不入库）
```

## 构建与运行

Rust 侧（Windows，`x86_64-pc-windows-gnu`，无需 MSVC）：

```bash
cd blackhole
cargo build --release            # 清洁构建约 10 秒，零警告
cargo test --release             # 4 条内联测试

# 单帧：贴地飞行第 300 帧，参数与成片一致
./target/release/blackhole-film.exe --frame 300 --width 1920 --height 1080 --samples 4 --out frame.ppm

# 冒烟测试（写 NUL，不落盘）
./target/release/blackhole-film.exe --width 64 --height 36 --samples 1 --out NUL
```

GPU 侧（CuPy + CUDA，环境须在纯 ASCII 路径下，否则 NVRTC 找不到头文件）：

```bash
PY="D:/Code/.venvs/bh-gpu/Scripts/python.exe"
$PY gpu/render.py --width 1920 --height 1080 --samples 4 --frame 300 --out frame.ppm
```

常用参数：`--width --height --samples`（每轴采样数，`4` 即 16 spp）`--frame --frames`
`--exposure --bloom --desat --contrast --aperture --focus --camera`。

## 成片流水线

每一环都要按顺序跑，参数见各脚本默认值：

```bash
"$PY" gpu/render_film.py --frames 600 --out-dir renders/film4 --ext ppm               # 背景（GPU，58 min）
./blackhole/target/release/blackhole-film.exe \
  --ship-dir renders/film4 --ship-out renders/film4_ship --ship-frames 600            # 叠加环状飞船
"$PY" gpu/grade_pass.py --dir renders/film4_ship --desat 0.45 --gain 1.4 --warm 1.0,0.90,0.76

"$PY" gpu/render_cockpit_bg.py --samples 6 --exposure 1.15 --out-dir renders/cockpit_bg4   # 座舱背景
"$PY" gpu/blur_pass.py --in-dir renders/cockpit_bg4 --out-dir renders/cockpit_bg4_blur      # 背景去噪
./blackhole/target/release/blackhole-film.exe \
  --cockpit-dir renders/cockpit_bg4_blur --cockpit-out renders/cockpit_film4 --cockpit-frames 150
"$PY" gpu/grade_pass.py --dir renders/cockpit_film4 --desat 0.45 --gain 1.4 --warm 1.0,0.90,0.76

"$PY" gpu/assemble.py --cockpit-dir renders/cockpit_film4 --film-dir renders/film4_ship \
  --film-ext ppm --out renders/blackhole_v4.mp4
ffmpeg -i renders/blackhole_v4.mp4 -i renders/score_cc.wav \
  -c:v copy -c:a aac -b:a 192k -shortest renders/blackhole_1080p30_scored.mp4
```

## 性能

| 场景 | CPU（f64，Rust） | GPU（f32，CuPy） |
|---|---|---|
| 1080p、体积盘、1 spp | 48 s | 0.28 s（约 172×） |
| 1080p、16 spp（成片参数） | 约 13 分钟（外推） | 5.8 s |

全片 600 帧在 GPU 上约 58 分钟；同样的参数在 CPU 上需要约 130 小时，
因此 CPU 侧只用于小分辨率校核与双实现一致性验证。

## 已知限制

- 体积盘是近似单次散射 + 朝内缘的 8 步光深，没有真正的多次散射与方向光。
- 光子环在 1080p 下只有 1–2 px，靠 36 spp 与合成前的轻高斯压噪。
- 云在近景仍然偏“流动”而不是积云的絮状边缘。

## 素材与许可

- 配乐：`Impact Lento` — Kevin MacLeod (incompetech.com)，
  Licensed under Creative Commons: By Attribution 4.0，
  <http://creativecommons.org/licenses/by/4.0/>。成片截取第 5–30 秒并做淡入淡出与响度归一。
- `tools/gr_raytracer` 为第三方 MIT 实现，仅作对照，不随仓库分发。
- `refs/` 中的论文、剧照与基线图仅用于研究与对照，版权归原作者。

## 课程信息

河南理工大学《计算机图形学》课程考查（2026—2027 学年第一学期，教师 谷亚楠）。
报告见 `docs/计算机图形学考核报告-刘航宇-引力透镜黑洞动画.docx`，
选题与调研见 `docs/选题申请.md`、`docs/黑洞渲染调研.md`。
