# Repository Guidelines

## Project Overview

河南理工大学《计算机图形学》课程考查（2026—2027 学年第一学期）的自选题目工作区：**用 Rust 从零实现渲染管线，生成《星际穿越》式的引力透镜黑洞动画**。

仓库由四条线组成，职责严格分离：


| 线           | 内容                                                                           | 状态      |
| -------------- | -------------------------------------------------------------------------------- | ----------- |
| `blackhole/` | 自研渲染器（Rust，零外部依赖），当前为第一周骨架：单帧引力透镜 + 吸积盘 + 星空 | 可运行    |
| `docs/`      | 任务书、报告模板、调研、选题申请                                               | 只读/写作 |
| `refs/`      | 只读参考：`paper/` 论文与官方图、`stills/` 剧照与参考视频、`baseline/` 对照基线、`notes/` 调研初稿 | 只读素材  |
| `renders/`   | 渲染产出（PNG 入库，PPM 忽略） | 生成物 |
| `tools/`     | 第三方参考实现 `mdreem/gr_raytracer`（MIT）的源码与预编译包                    | 只读      |

硬约束：**不使用图形 API、不使用游戏引擎、不使用 GPU**；全部像素由 CPU 计算写出。

## Architecture & Data Flow

```
main (parse_args)
 ├─ Camera::look_at(pos=(0,2.2,26), target=0, fov_y=34°)
 ├─ Disk { inner: 3.0, outer: 14.0, temperature: 4500 K }
 ├─ std::thread::scope + chunks_mut(行带)         // 每线程一段不重叠的 &mut [Vec3]
 │   └─ trace::render_pixel(x, y, samples)
 │       ├─ hash01 分层抖动 → Camera::ray → trace()
 │       │   ├─ r < R_S(=1)          → 视界，结束
 │       │   ├─ r > escape_radius    → sky::sample(v)（用弯曲后的方向）
 │       │   ├─ rk4_step             → 加速度 a = −1.5·h²·x/r⁵
 │       │   └─ prev.y * p.y < 0     → 线性插值求交点 → disk::sample(hit)
 │       │        emission/alpha 按 transmittance 前向合成
 │       └─ 返回 HDR Vec3
 ├─ post::tone_map(ACES) → post::gamma → image::write_ppm
 └─ 打印尺寸 / spp / 耗时
```

**单位**：长度以史瓦西半径 `r_s = 1` 计，几何单位 `G = c = 1`，故 `M = 0.5`；温度用 K；FOV 用度；时间同几何单位，盘动画额外乘 8 做视觉放慢。

**三条必须守住的不变量**

1. `h² = |x × v|²` 沿光线守恒，只在起点算一次；RK4 若改系数或符号，光子环会消失。
2. 薄盘是解析曲面：用 `y` 符号翻转 + 线性插值求交。**不要**在盘面附近加密步长——曾因此在地平线处留下一条硬边。
3. 所有随机性由 `hash01(...)` 派生，禁止用系统时间或线程号做种子，否则换线程数图像就会变。
4. 盘的噪声必须在**共转坐标**里采样（把采样点绕 y 轴旋转 `-Ω(r)t`），不能直接用 `atan2(z, x)` 得到的 `φ`：它在 ±π 处跳变，画面上会出现一条贯通上下的竖直接缝（已在 1080p 实测复现并修复）。

**双实现**：`blackhole/`（Rust，f64，CPU）是权威实现；`gpu/`（CuPy，f32，GPU）是逐函数移植，命令行参数与 PPM 输出格式完全一致。改算法时必须两边同步，并用逐像素 PSNR 校验（1080p 实测 79.9 dB）。

## Key Directories


| 路径                      | 用途                                                                            | 可写            |
| --------------------------- | --------------------------------------------------------------------------------- | ----------------- |
| `blackhole/src/`          | 13 个模块：`main` `camera` `math` `noise` `sky` `disk` `trace` `volume` `post` `image` `xform` `obj` `raster` | 是 |
| `blackhole/target/` | 构建产物（约 2 MB），可随时删除重建 | 生成物 |
| `gpu/` | CuPy 内核（`tracer.py`）与 GPU 渲染入口（`render.py`），f32 移植 | 是 |
| `assets/` | 环状飞船 `ring.obj`（1684 顶点 / 3296 三角形）与 Blender 生成脚本 `make_ring_ship_blender.py` | 是 |
| `docs/`                   | `选题申请.md`、`黑洞渲染调研.md`、两份官方 DOCX、`assets/` 报告插图 | 是（DOCX 除外） |
| `refs/`                   | `paper/` 论文 PDF 与官方图、`stills/` 剧照与参考视频、`baseline/` `gr_raytracer_interstellar_a06.png`、`notes/` 调研初稿 | **否** |
| `renders/`                | 渲染输出（`frame_960.png` 等），PPM 不入库 | 是 |
| `tools/gr_raytracer_src/` | 参考实现源码与场景（`scene-definitions/kerr-bl-interstellar-a06.toml`）         | **否**          |
| `tools/gr_raytracer_bin/` | 参考实现 Windows 预编译 exe                                                     | 只读            |

## Development Commands

```bash
cd blackhole                     # 仓库根没有 Cargo.toml，必须在子目录内构建
cargo build --release            # 清洁构建约 9 s，增量约 3 s
cargo run --release -- --width 960 --height 540 --samples 3 --out frame.ppm

# 冒烟测试（写 NUL，不落盘）
./target/release/blackhole-film.exe --width 64 --height 36 --samples 1 --out NUL

# 完全离线构建（零依赖，锁定 Cargo.lock）
cargo build --release --offline --frozen

# 测试（crate 是 bin-only，测试必须内联）
cargo test --release
```

GPU 版（环境独立，不在仓库内，见 Runtime 一节）：

```bash
PY="D:/Code/.venvs/bh-gpu/Scripts/python.exe"
"$PY" gpu/render.py --width 1920 --height 1080 --samples 1 \
  --bloom 0.35 --volume 1 --graze 1 --out frame.ppm
```

参数与 Rust 版同名同义：`--samples` 是每轴采样数（`3` 即 9 spp）。

CLI 参数：`--width`(960) `--height`(540) `--samples`(1，每轴采样数) `--out`(frame.ppm) `--time`(0) `--exposure`(1.55) `--bloom`(0.5) `--doppler`(0) `--volume`(1) `--graze`(1) `--desat`(0.6) `--contrast`(1.08) `--aperture`(0.15) `--focus`(9.0)；动画用 `--frame N --frames 600 --duration 20`。
光栅段对飞船做 2×2 超采样后用盒式滤波合成到背景，法线翻向观察者、不做背面剔除，另外叠一层视线切向的轮廓光。
飞船模型由 `assets/make_ring_ship_blender.py` 在 Blender 5.x 里生成（`blender -b -P`），改模型后必须重跑叠加/合成。

光栅段另有 `--ship 1`（静态飞船）、`--cockpit`（单帧座舱）、`--cockpit-dir/--cockpit-out/--cockpit-frames`（座舱序列）、`--ship-dir/--ship-out/--ship-frames`（飞行段环状飞船叠加）。未知参数直接 panic。

**体积盘模型（v3）**：云顶高度场 `top = 0.6·(0.45 + 1.55·h1 + 0.45·(h2-0.5))`，其中 `h1` 混入脊状项 `1-|2h-1|`（系数 0.7）；密度 `pow(billow²×(0.30+0.45·clump+0.25·fine), 1.8) × vert × taper`，噪声频率 3.2、共转剪切 0.8。发光为 `密度×(0.55+2.6·rim)×(0.30+0.70·光深)×浮雕`，**不用密度²主导**（那会把云切成发光细丝）。另有包裹黑洞的大气辉光 `0.035·e^(-d/5)` 与逃逸光线的天空辉光 `bb(3000)·(0.030·e^(-5|v_y|)+0.012)`，星点压到 6%。吸收系数是运行时参数 `abs_scale`（默认 0.7）。

**成片流水线**（每一环都要按顺序跑，参数见各脚本默认值）：

```bash
"$PY" gpu/render_film.py --frames 600 --out-dir renders/film4 --ext ppm          # 背景（GPU，约 58 min）
blackhole-film.exe --ship-dir renders/film4 --ship-out renders/film4_ship --ship-frames 600   # 环状飞船叠加
"$PY" gpu/grade_pass.py --dir renders/film4_ship --desat 0.45 --gain 1.4          # 去饱和 + 线性增益
"$PY" gpu/render_cockpit_bg.py --samples 6 --exposure 1.15 --out-dir renders/cockpit_bg4      # 座舱背景
"$PY" gpu/blur_pass.py --in-dir renders/cockpit_bg4 --out-dir renders/cockpit_bg4_blur        # 背景去噪（飞船保锐）
blackhole-film.exe --cockpit-dir renders/cockpit_bg4_blur --cockpit-out renders/cockpit_film4 --cockpit-frames 150
"$PY" gpu/grade_pass.py --dir renders/cockpit_film4 --desat 0.45 --gain 1.4
"$PY" gpu/assemble.py --cockpit-dir renders/cockpit_film4 --film-dir renders/film4_ship --film-ext ppm
```

**配乐**：成片使用 Kevin MacLeod 的《Impact Lento》（incompetech.com，CC BY 4.0），
截取第 5–30 秒 + 淡入淡出 + `loudnorm=I=-16:TP=-1.5`，源文件放在 `renders/_audio/`（不入库）。
署名：“Impact Lento” Kevin MacLeod (incompetech.com), Licensed under Creative Commons: By Attribution 4.0 License。
`gpu/make_score.py` 仍保留为无版权依赖的备选（D 小调持续音 + 铺底 + 噪声风 + 切点渐强/撞击）。混流用
`ffmpeg -i renders/blackhole_1080p30_final.mp4 -i renders/score.wav -c:v copy -c:a aac -b:a 192k -shortest renders/blackhole_1080p30_scored.mp4`。
换成外部曲目只改第二个输入，并用 `-af "atrim=0:25,afade=t=out:st=23:d=2,loudnorm=I=-16:TP=-1.5"` 对齐时长与响度。

**报告**：`docs/build_report.py` 从 `docs/计算机图形学考查报告模板.docx` 生成，配图在 `docs/assets/report/`。

产物：`blackhole/target/release/blackhole-film.exe`。输出为 PPM(P6)，转 PNG 用 uv_env 的 Pillow：

```bash
"D:/settings/Language/Python/venvs/uv_env/Scripts/python.exe" -c "from PIL import Image; Image.open('frame.ppm').save('frame.png')"
```

复现参考实现对照图（详见 `docs/` 调研文档，必须在 `tools/gr_raytracer_src` 内运行）：

```bash
EXE="../gr_raytracer_bin/gr_raytracer-0.11.0-x86_64-pc-windows-msvc/gr_raytracer.exe"
"$EXE" --width=1600 --height=900 --camera-position=-5.0,0,1.1 \
  --theta=-2.56159 --psi=0 --phi=0 \
  --config-file scene-definitions/kerr-bl-interstellar-a06.toml \
  render --filename=out.hdr          # 约 80–90 s
```

## Code Conventions & Common Patterns

- **Rust 2021，bin-only**：没有 `lib.rs`，外部 `tests/` 访问不到私有模块，测试一律写在模块内 `#[cfg(test)] mod tests`。
- **全 `f64`**：光线在光子球附近可绕行多圈，单精度误差会改变绕行圈数。
- **注释用中文**：模块头 `//!` 说明职责与物理含义，公开项 `///`；注释解释「为什么」（例如为什么不能加密盘面步长），不复述代码。
- **零依赖**：新增 crate 前先证明标准库做不到；并行用 `std::thread::scope`，不引入 rayon。
- **错误处理**：CLI 非法输入 `panic!`/`expect`（单机离线工具，快速失败）；文件写出返回 `std::io::Result`，调用点 `expect`。
- **命名**：模块名对应物理概念（`trace`/`disk`/`sky`）；常量 `SCREAMING_SNAKE`（`R_S`、`MAX_STEPS`、`STAR_GRID`）；物理量保留含义后缀（`h2`、`dt`、`r`）。
- **热路径**：每像素只做标量与固定大小数组运算，不在循环内分配 `Vec`。
- **参数同步**：相机位置、盘半径、温度、曝光改动后，必须同步 `docs/选题申请.md` 与本文档；历史上出现过注释写 19 r_s、代码是 26 r_s 的漂移。
- **整数哈希**：所有 `a * k + b` 形式的混入改用 `wrapping_mul` / `wrapping_add`；`sky.rs` 曾因 `cell_x = -1` 在 debug 下溢出 panic。
- **不要"修"的现象**：背景星点在爱因斯坦环附近被拉成细弧是真实引力透镜，不是采样 bug（把加速度项置零即可验证）。

## Important Files


| 文件                                                                     | 作用                                                          |
| -------------------------------------------------------------------------- | --------------------------------------------------------------- |
| `blackhole/src/main.rs`                                                  | 入口：参数、场景装配、线程调度、后处理、输出                  |
| `blackhole/src/trace.rs`                                                 | 测地线积分与终止条件，全项目物理核心                          |
| `blackhole/src/disk.rs`                                                  | 黑体色温、开普勒剪切、fBm 密度、外缘 taper                    |
| `blackhole/src/sky.rs`                                                   | 立方体贴图星场与银河带                                        |
| `blackhole/Cargo.toml`                                                   | 包定义与 release profile（lto、单 codegen unit、panic=abort） |
| `blackhole/Cargo.lock` | 生成物，保留以锁定可复现构建，不要手改 |
| `gpu/tracer.py` | CuPy 内核：与 `trace.rs` + `volume.rs` 一一对应的 f32 移植 |
| `gpu/render.py` | GPU 渲染入口：相机基、泛光、ACES、PPM，参数与 Rust 版一致 |
| `docs/选题申请.md`                                                       | 交教师的选题申请，含 14 项评分点映射与工期                    |
| `docs/黑洞渲染调研.md`                                                   | 方案依据：DNGR 参数、开源实现横评、数学与风险                 |
| `refs/baseline/gr_raytracer_interstellar_a06.png` | 像素级对照基线（第三方产物，引用须标注）                      |
| `tools/gr_raytracer_src/scene-definitions/kerr-bl-interstellar-a06.toml` | 对照场景：`a = 0.3` 即 `a/M = 0.6`，切勿"修正"成 0.6          |

## Runtime/Tooling Preferences

- **平台**：Windows；Rust host triple 为 `x86_64-pc-windows-gnu`，链接器 `rust-lld`，**没有 MSVC 工具链**，不要写 MSVC 专用指令。
- **工具链实测**：cargo/rustc 1.99.1、git 2.56.1、uv 0.13.9、24 逻辑核。线程数由 `available_parallelism()` 决定，不要写死。
- **Python**：一律显式使用 `D:/settings/Language/Python/venvs/uv_env/Scripts/python.exe`（numpy 2.5.4、pillow 13.0.0）；默认 `python` 没有 numpy。
- **crates.io**：全局 `CARGO_HOME/config.toml` 已配置南京大学镜像；本项目零依赖，可完全离线构建。参考实现有 270 个包，首次构建需联网。
- **GitHub 直连不可用**：拉取上游用 `api.github.com` 的 tarball 或 release asset，不要用 `git clone`。
- **只读边界**：`tools/` 与 `refs/` 不修改；`tools/gr_raytracer_src/resources/interstellar-disc.png` 是场景所需的生成贴图，属已知例外。
- **GPU 环境**：`D:/Code/.venvs/bh-gpu`（Python 3.14 + CuPy 14.2 + pip 版 `nvidia-cuda-runtime` / `nvidia-cuda-nvrtc` / `nvidia-cublas`，CUDA 13）。**必须放在纯 ASCII 路径**：NVRTC 打不开中文路径下的 `cupy/complex.cuh`，报 `catastrophic error: cannot open source file`，而 `import cupy` 与设备枚举完全正常，极易误判成装坏了。
- **不要装进 `uv_env` 或系统 Python**：CUDA 运行库约 2 GB，且会与系统里的 CUDA 11.6 混用。实测 f32 5.56 TFLOPS、f64 0.19 TFLOPS——消费级 Ada 的 FP64 只有 1/64，所以 GPU 侧只用 f32。

## Testing & QA

**现状**：`cargo test --release` 有 4 条内联测试（相机中心射线、RK4 角动量守恒、视界捕获/逃逸、天球采样有限性），全绿；其余验证靠像素级对照与解析自检。

已验证的验收方式（可复现）：


| 检查     | 方法                                                               | 结果                                  |
| ---------- | -------------------------------------------------------------------- | --------------------------------------- |
| 阴影半径 | 相机 r=26.09、fov 34° → 理论 `b_c/r` 角半径 5.71°，换算 88.4 px | 实测首个非黑像素 dy=90，误差 ≤1.6 px |
| 光子环   | 图中阴影边缘的细亮环，由算法自发产生                               | 目视确认                              |
| 盘外缘   | 无硬边（taper 收敛）                                               | 目视确认                              |
| 构建质量 | `cargo build --release` | 零警告 |
| CPU/GPU 一致性 | 同参数渲染后逐像素比对 | 480×270 **82.5 dB**；1080p **79.9 dB** |
| CPU/GPU 速度 | 1080p、体积盘、1 spp | CPU 48.3 s → GPU 0.28 s（≈172×） |

已实现的内联测试（`cd blackhole && cargo test --release`）：

1. `camera::tests::center_ray_points_at_target` —— 中心射线指向目标、单位长度、原点正确。
2. `trace::tests::rk4_conserves_angular_momentum` —— 200 步后 `|p×v|` 相对误差 < 1e-9。
3. `trace::tests::axial_ray_is_captured_and_outward_ray_escapes` —— 两个终止分支各一条断言。
4. `sky::tests::sample_is_finite_over_the_sphere` —— 天球 169 个方向采样有限且非负。

待补：`shadow_edge_matches_critical_impact_parameter`（960×540 下 dy ∈ 88..=92，较慢，可标 `#[ignore]`）。

质量门槛（报告与答辩都用它）：光子球 `1.5 r_s`、临界碰撞参数 `2.598 r_s`、ISCO `3 r_s`、ISCO 轨道速度 `0.5c`。

提交前检查：构建零警告；相机/盘参数与 `docs/` 一致；生成的图放 `renders/` 或 `docs/assets/`，不要混入 `refs/`（那是只读基线）。
