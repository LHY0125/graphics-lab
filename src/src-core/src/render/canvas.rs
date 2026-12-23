//! CPU 软件光栅化画布：像素、直线、圆、三角形、矩形与 PPM/PNG 输出。
//!
//! 画布持有物理像素缓冲；绘制接口接收逻辑坐标，内部乘 `scale` 再取整。
//! 颜色统一为 `0x00RRGGBB`，坐标原点在左上角，y 轴向下。
//! 所有绘制接口都允许坐标越界：内部按需裁剪或忽略，不会索引越界。

use std::fs::File;
use std::io::{self, BufWriter, Write};
use std::path::Path;

use crate::geometry::geom2d::{clip_liang_barsky, Rect};

/// 行优先存放的 RGB 画布。
#[derive(Clone, Debug, PartialEq)]
pub struct Canvas {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<u32>,
    /// 逻辑坐标到物理像素的统一倍率；1.0 表示一一对应。
    scale: f64,
}

impl Canvas {
    /// 创建全黑画布（测试用，倍率 1）。
    #[cfg(test)]
    pub fn new(width: usize, height: usize) -> Self {
        Self::new_scaled(width, height, 1.0)
    }

    /// 按逻辑尺寸与倍率创建画布；绘制接口接收逻辑坐标，内部换算为物理像素。
    pub fn new_scaled(width: usize, height: usize, scale: f64) -> Self {
        assert!(scale.is_finite() && scale > 0.0, "画布倍率必须为正");
        let pixel_width = ((width as f64) * scale).round().max(1.0) as usize;
        let pixel_height = ((height as f64) * scale).round().max(1.0) as usize;
        let len = pixel_width
            .checked_mul(pixel_height)
            .unwrap_or_else(|| panic!("画布尺寸溢出: {pixel_width}x{pixel_height}"));
        Self {
            width: pixel_width,
            height: pixel_height,
            pixels: vec![0; len],
            scale,
        }
    }

    /// 从物理像素缓冲裁出一个独立画布，倍率为 1，供视口 PPM 输出。
    pub fn crop(&self, left: usize, top: usize, width: usize, height: usize) -> Self {
        assert!(left + width <= self.width && top + height <= self.height);
        let mut pixels = Vec::with_capacity(width * height);
        for y in top..top + height {
            let start = y * self.width + left;
            pixels.extend_from_slice(&self.pixels[start..start + width]);
        }
        Self {
            width,
            height,
            pixels,
            scale: 1.0,
        }
    }

    /// 逻辑坐标 → 物理像素坐标，供光栅化器等绕过统一缩放的模块使用。
    pub fn physical_point(&self, x: i32, y: i32) -> (i32, i32) {
        (
            ((x as f64) * self.scale).round() as i32,
            ((y as f64) * self.scale).round() as i32,
        )
    }

    fn scaled_point(&self, point: [i32; 2]) -> [i32; 2] {
        let (x, y) = self.physical_point(point[0], point[1]);
        [x, y]
    }

    /// 用同一颜色填满整个物理像素缓冲，作为每帧绘制的起点。
    pub fn clear(&mut self, color: u32) {
        self.pixels.fill(color);
    }

    #[inline]
    fn put(&mut self, x: i64, y: i64, color: u32) {
        if x >= 0 && y >= 0 && (x as u64) < self.width as u64 && (y as u64) < self.height as u64 {
            let idx = y as usize * self.width + x as usize;
            self.pixels[idx] = color;
        }
    }

    /// 用 `alpha`（0–255）把颜色混到已有像素上；文字与半透明元素使用。
    pub fn blend(&mut self, x: i32, y: i32, color: u32, alpha: u8) {
        if alpha == 0 {
            return;
        }
        if alpha == 255 {
            self.put(x as i64, y as i64, color);
            return;
        }
        if x < 0 || y < 0 || x as usize >= self.width || y as usize >= self.height {
            return;
        }
        let index = y as usize * self.width + x as usize;
        let background = self.pixels[index];
        let weight = alpha as u32;
        let inverse = 255 - weight;
        // 逐通道做 `(前景*a + 背景*(255-a) + 127) / 255`；
        // 加 127 是为了四舍五入而不是截断。
        let channel = |shift: u32| {
            (((color >> shift) & 0xFF) * weight + ((background >> shift) & 0xFF) * inverse + 127)
                / 255
        };
        self.pixels[index] = (channel(16) << 16) | (channel(8) << 8) | channel(0);
    }

    /// Bresenham 直线，覆盖全部八个卦限。
    ///
    /// 先把线段裁剪到画布内部，避免大坐标线段产生巨量无效迭代；
    /// 两端点原本就在画布内时裁剪不会改动坐标，因此保留原始 Bresenham 走样。
    /// 实现思路：Rust 端 CoreSession 持有 App 作为唯一状态源；Vue 只发送 Command，Tauri 的 dispatch_and_render 把命令交给 Rust，在 spawn_blocking 中渲染，再由 render_frame 返回 Frame（16 字节头 + RGBA8 像素）；Vue 用 DataView 解析帧头，用 new ImageData(...) 和 putImageData 显示到 Canvas。前端用 frame_id 判断旧帧，防止旧结果覆盖新结果。
    pub fn line(&mut self, a: [i32; 2], b: [i32; 2], color: u32) {
        if self.width == 0 || self.height == 0 {
            return;
        }
        let a = self.scaled_point(a);
        let b = self.scaled_point(b);
        let max_x = (self.width - 1) as f64;
        let max_y = (self.height - 1) as f64;
        let rect = Rect::new(0.0, 0.0, max_x, max_y);
        let Some(clipped) =
            clip_liang_barsky(rect, [a[0] as f64, a[1] as f64], [b[0] as f64, b[1] as f64])
        else {
            return;
        };

        // 裁剪后的连续坐标四舍五入回整数像素；夹紧可消除浮点误差带来的半像素越界。
        // 直线用的是 Bresenham 算法。Canvas::line 先做 Liang-Barsky 裁剪，把线段限制在画布内，再进入 Bresenham 的整数循环。核心是误差项 err = dx + dy，其中 dx 是横向差，dy 取负的纵向差。每一步先把当前像素写进 pixels[y * width + x]，再计算 e2 = 2 * err：如果 e2 >= dy 就更新误差并让 x 走一步，如果 e2 <= dx 就让 y 走一步；两个条件同时满足时走对角线。整个过程只用整数加减和比较，不调用浮点三角函数，靠 abs 和 sx/sy 符号支持全部八个象限。
        let mut x0 = clipped[0][0].round().clamp(0.0, max_x) as i64;
        let mut y0 = clipped[0][1].round().clamp(0.0, max_y) as i64;
        let x1 = clipped[1][0].round().clamp(0.0, max_x) as i64;
        let y1 = clipped[1][1].round().clamp(0.0, max_y) as i64;

        // 初始化整数误差项：dx = abs(x1 - x0)，sx = ±1；dy = -abs(y1 - y0)，sy = ±1；err = dx + dy
        let dx = (x1 - x0).abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let dy = -(y1 - y0).abs();
        let sy = if y0 < y1 { 1 } else { -1 };
        // Bresenham 的误差项等价于“当前像素中心到理想直线的距离”的两倍：
        // 每走一步更新 err；e2 越过 dy 时走 x，越过 dx 时走 y。
        // e2 >= dy 时，err += dy，x0 += sx
        // e2 <= dx 时，err += dx，y0 += sy
        // 两个条件都成立时同时走 x、y，形成斜线。
        let mut err = dx + dy;

        loop {
            self.put(x0, y0, color);
            if x0 == x1 && y0 == y1 {
                break;
            }
            let e2 = 2 * err;
            if e2 >= dy {
                err += dy;
                x0 += sx;
            }
            if e2 <= dx {
                err += dx;
                y0 += sy;
            }
        }
    }

    /// 中点圆算法，利用八向对称绘制整圆。
    /// Canvas 用 width、height、pixels: Vec<u32> 保存像素，颜色是 0x00RRGGBB，坐标原点在左上角，y 轴向下。
    /// 先把逻辑坐标经过 scaled_point 转成物理坐标；然后用 clip_liang_barsky 把线段裁到画布范围，防止超大坐标产生巨量无效循环。两端点本来就在画布内时，裁剪不会改动坐标。
    /// 初始化整数误差项：dx = abs(x1 - x0)，sx = ±1；dy = -abs(y1 - y0)，sy = ±1；err = dx + dy。
    /// e2 >= dy 时，err += dy，x0 += sx
    /// e2 <= dx 时，err += dx，y0 += sy
    /// 两个条件都成立时同时走 x、y，形成斜线
    /// put 检查坐标越界后写入 pixels[y * width + x]。
    pub fn circle(&mut self, center: [i32; 2], r: i32, color: u32) {
        if r < 0 || self.width == 0 || self.height == 0 {
            return;
        }
        let center = self.scaled_point(center);
        let r = ((r as f64) * self.scale).round().max(0.0) as i32;
        let cx = center[0] as i64;
        let cy = center[1] as i64;
        let r = r as i64;

        // 圆的外接正方形与画布不相交时直接跳过，也避免超大半径的空转。
        if cx + r < 0 || cx - r >= self.width as i64 || cy + r < 0 || cy - r >= self.height as i64 {
            return;
        }

        // 用“画布到圆心的距离区间”剔除完全在圆内或完全在圆外的环；
        // 留下 ±1 的余量，避免舍入影响正常像素。
        let cx128 = cx as i128;
        let cy128 = cy as i128;
        let wm1 = self.width as i128 - 1;
        let hm1 = self.height as i128 - 1;
        let nx = cx128.clamp(0, wm1);
        let ny = cy128.clamp(0, hm1);
        let min_d2 = (nx - cx128).pow(2) + (ny - cy128).pow(2);
        let mut max_d2 = 0i128;
        for (px, py) in [(0, 0), (wm1, 0), (0, hm1), (wm1, hm1)] {
            let d2 = (px - cx128).pow(2) + (py - cy128).pow(2);
            max_d2 = max_d2.max(d2);
        }
        let r128 = r as i128;
        let inner = (r128 - 1).max(0);
        let outer = r128 + 1;
        if min_d2 > outer * outer || max_d2 < inner * inner {
            return;
        }

        // 半径远大于画布像素数时，逐像素的距离判定比中点循环更有界。
        // 圆用的是中点圆算法。它只计算八分之一圆弧，另外七个对称点通过交换 x、y 和加减号直接画出来。代码从 x = r, y = 0 开始，维护决策变量 err = 1 - r；每次循环往画布写 8 个对称点，然后 y 加一，根据 err 的符号决定要不要把 x 减一：err < 0 时只更新 err += 2y + 1，否则 x -= 1 后更新 err += 2(y - x) + 1。本质也是整数迭代，不用 sin/cos，也不用逐像素判断圆方程。
        let pixels = self.width as u128 * self.height as u128;
        if (r as u128) * 3 > pixels * 10 {
            self.circle_implicit(cx, cy, r, color);
            return;
        }

        let mut x = r;
        let mut y = 0i64;
        // 从 (r,0) 开始，决策变量 err=1-r 近似比较中点到圆弧的内外；
        // 根据 err 的符号选择只向右，或同时向右上，维持圆周误差在半个像素内。
        let mut err = 1 - r;
        while x >= y {
            self.put(cx + x, cy + y, color);
            self.put(cx - x, cy + y, color);
            self.put(cx + x, cy - y, color);
            self.put(cx - x, cy - y, color);
            self.put(cx + y, cy + x, color);
            self.put(cx - y, cy + x, color);
            self.put(cx + y, cy - x, color);
            self.put(cx - y, cy - x, color);

            y += 1;
            if err < 0 {
                err += 2 * y + 1;
            } else {
                x -= 1;
                err += 2 * (y - x) + 1;
            }
        }
    }

    /// 超大半径的兜底画圆：逐像素判断整数格点到圆心的距离是否落在半径 ±0.5 内。
    fn circle_implicit(&mut self, cx: i64, cy: i64, r: i64, color: u32) {
        let lo = (2 * r as i128 - 1).pow(2);
        let hi = (2 * r as i128 + 1).pow(2);
        for y in 0..self.height {
            let dy = y as i64 - cy;
            let dy2 = (dy as i128) * (dy as i128);
            let base = y * self.width;
            for x in 0..self.width {
                let dx = x as i64 - cx;
                let d2 = (dx as i128) * (dx as i128) + dy2;
                let q = 4 * d2;
                if q >= lo && q <= hi {
                    self.pixels[base + x] = color;
                }
            }
        }
    }

    /// 用边函数填充三角形（含边界），两种环绕方向都接受。
    /// 三个顶点先转物理坐标，再转成 i128，防止坐标相乘溢出。
    /// edge(a, b, p) = (b.x - a.x) * (p.y - a.y) - (b.y - a.y) * (p.x - a.x)，它表示叉积，数值上等于三角形有向面积的两倍。
    /// 先算 area = edge(p0, p1, p2)；面积为 0 就直接返回。
    /// 求三角形包围盒并夹到画布范围内，只扫描包围盒里的像素。
    /// 对每个像素 q，计算三条边的边函数：
    /// e0 = edge(p1, p2, q)
    /// 如果 area > 0，三个边函数都 >= 0 就在三角形内部；如果 area < 0，三个都 <= 0 就在内部。这样顺时针、逆时针两种顶点顺序都能填充。
    pub fn triangle(&mut self, points: [[i32; 2]; 3], color: u32) {
        if self.width == 0 || self.height == 0 {
            return;
        }
        let points = points.map(|point| self.scaled_point(point));
        let p = points.map(|q| [q[0] as i128, q[1] as i128]);
        let area = edge(p[0], p[1], p[2]);
        if area == 0 {
            return;
        }

        let min_x = points.iter().map(|q| q[0] as i64).min().unwrap();
        let max_x = points.iter().map(|q| q[0] as i64).max().unwrap();
        let min_y = points.iter().map(|q| q[1] as i64).min().unwrap();
        let max_y = points.iter().map(|q| q[1] as i64).max().unwrap();

        let x0 = min_x.max(0);
        let x1 = max_x.min(self.width as i64 - 1);
        let y0 = min_y.max(0);
        let y1 = max_y.min(self.height as i64 - 1);
        if x0 > x1 || y0 > y1 {
            return;
        }

        // 填充三角形用的是边函数，也叫叉积法或半平面法。edge(a, b, p) 算的是向量 b-a 和 p-a 的叉积，用 i128 避免整数溢出。先算整个三角形的有向面积 area = edge(p0, p1, p2)；然后只扫描三角形包围盒内的像素。对每个像素 q，分别算它相对三条边的边函数 e0、e1、e2：如果 area 为正，三个值全非负就在内部；如果 area 为负，三个值全非正就在内部。全部满足就写像素。3D 光栅化阶段继续复用同一个边函数，只是坐标变成 f64，并且用边函数除以总面积得到重心坐标。
        for y in y0..=y1 {
            let row = y as usize * self.width;
            for x in x0..=x1 {
                // 对三条有向边分别求叉积；点在三角形内部时三个符号相同。
                // area 的符号给出环绕方向，因此顺时针/逆时针两种顶点顺序都能填充。
                let q = [x as i128, y as i128];
                let e0 = edge(p[1], p[2], q);
                let e1 = edge(p[2], p[0], q);
                let e2 = edge(p[0], p[1], q);
                let inside = if area > 0 {
                    e0 >= 0 && e1 >= 0 && e2 >= 0
                } else {
                    e0 <= 0 && e1 <= 0 && e2 <= 0
                };
                if inside {
                    self.pixels[row + x as usize] = color;
                }
            }
        }
    }

    /// 填充轴对齐矩形，参数可越界，内部裁剪到画布。
    pub fn fill_rect(&mut self, x: i32, y: i32, width: usize, height: usize, color: u32) {
        if width == 0 || height == 0 || self.width == 0 || self.height == 0 {
            return;
        }
        let x0 = ((x as f64) * self.scale).round() as i32;
        let y0 = ((y as f64) * self.scale).round() as i32;
        let x1 = (((x as i64 + width as i64) as f64) * self.scale).round() as i32;
        let y1 = (((y as i64 + height as i64) as f64) * self.scale).round() as i32;
        let width = (x1 - x0).max(0) as usize;
        let height = (y1 - y0).max(0) as usize;
        let x = x0;
        let y = y0;
        if width == 0 || height == 0 {
            return;
        }
        let x_start = x as i128;
        let y_start = y as i128;
        let x_end = x_start + width as i128;
        let y_end = y_start + height as i128;

        let cx0 = x_start.max(0).min(self.width as i128);
        let cx1 = x_end.max(0).min(self.width as i128);
        let cy0 = y_start.max(0).min(self.height as i128);
        let cy1 = y_end.max(0).min(self.height as i128);
        if cx0 >= cx1 || cy0 >= cy1 {
            return;
        }

        for row in cy0..cy1 {
            let base = row as usize * self.width;
            self.pixels[base + cx0 as usize..base + cx1 as usize].fill(color);
        }
    }

    /// 把外部行优先像素块贴到画布 `(x, y)`，越界部分裁掉。
    pub fn blit(&mut self, x: i32, y: i32, width: usize, height: usize, pixels: &[u32]) {
        let expected = width.saturating_mul(height);
        if pixels.len() < expected {
            return;
        }
        let (x, y) = self.physical_point(x, y);
        for row in 0..height {
            for column in 0..width {
                self.put(
                    x as i64 + column as i64,
                    y as i64 + row as i64,
                    pixels[row * width + column],
                );
            }
        }
    }

    /// 把当前画布写成 8 位 RGB PNG；用于保存视口截图。
    pub fn save_png(&self, path: &Path) -> io::Result<()> {
        let file = File::create(path)?;
        let writer = BufWriter::new(file);
        let mut encoder = png::Encoder::new(writer, self.width as u32, self.height as u32);
        encoder.set_color(png::ColorType::Rgb);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header()?;
        let mut bytes = Vec::with_capacity(self.pixels.len() * 3);
        for &pixel in &self.pixels {
            bytes.extend_from_slice(&[(pixel >> 16) as u8, (pixel >> 8) as u8, pixel as u8]);
        }
        writer.write_image_data(&bytes)?;
        Ok(())
    }

    /// 以二进制 P6 格式保存为 PPM（每通道 8 位，忽略颜色高 8 位）。
    pub fn save_ppm(&self, path: &Path) -> io::Result<()> {
        let row_len = self
            .width
            .checked_mul(3)
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "PPM 单行字节数溢出"))?;
        let file = File::create(path)?;
        let mut out = BufWriter::new(file);
        write!(out, "P6\n{} {}\n255\n", self.width, self.height)?;

        let mut row = vec![0u8; row_len];
        for y in 0..self.height {
            let base = y * self.width;
            for x in 0..self.width {
                let c = self.pixels[base + x];
                let o = x * 3;
                row[o] = ((c >> 16) & 0xff) as u8;
                row[o + 1] = ((c >> 8) & 0xff) as u8;
                row[o + 2] = (c & 0xff) as u8;
            }
            out.write_all(&row)?;
        }
        out.flush()
    }
}

/// 二维叉积形式的边函数：`(b - a) × (p - a)`。
#[inline]
fn edge(a: [i128; 2], b: [i128; 2], p: [i128; 2]) -> i128 {
    (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn count(canvas: &Canvas, color: u32) -> usize {
        canvas.pixels.iter().filter(|&&c| c == color).count()
    }

    #[test]
    fn save_png_writes_rgb_dimensions() {
        let mut c = Canvas::new(3, 2);
        c.clear(0x00112233);
        let path = std::env::temp_dir().join("graphics-lab-canvas-test.png");
        c.save_png(&path).unwrap();
        let bytes = std::fs::read(&path).unwrap();
        let _ = std::fs::remove_file(&path);
        assert_eq!(&bytes[..8], b"\x89PNG\r\n\x1a\n");
        assert_eq!(u32::from_be_bytes(bytes[16..20].try_into().unwrap()), 3);
        assert_eq!(u32::from_be_bytes(bytes[20..24].try_into().unwrap()), 2);
    }

    #[test]
    fn new_and_clear_size_the_buffer() {
        let mut c = Canvas::new(3, 2);
        assert_eq!((c.width, c.height, c.pixels.len()), (3, 2, 6));

        c.clear(0xff0000);
        assert!(c.pixels.iter().all(|&p| p == 0xff0000));
    }

    #[test]
    fn line_horizontal_vertical_and_diagonal() {
        let mut c = Canvas::new(8, 8);
        c.line([0, 3], [7, 3], 1);
        for x in 0..8 {
            assert_eq!(c.pixels[3 * 8 + x], 1);
        }
        assert_eq!(count(&c, 1), 8);

        c.clear(0);
        c.line([4, 0], [4, 7], 2);
        for y in 0..8 {
            assert_eq!(c.pixels[y * 8 + 4], 2);
        }

        c.clear(0);
        c.line([0, 0], [7, 7], 3);
        for i in 0..8 {
            assert_eq!(c.pixels[i * 8 + i], 3);
        }
        assert_eq!(count(&c, 3), 8);
    }

    #[test]
    fn line_all_octants_and_exact_in_frame_stepping() {
        let mut c = Canvas::new(21, 21);
        let center = [10, 10];
        let targets = [
            [13, 11],
            [11, 13],
            [7, 13],
            [9, 11],
            [7, 9],
            [9, 7],
            [13, 9],
            [11, 7],
        ];
        for (i, t) in targets.iter().enumerate() {
            c.line(center, *t, (i + 1) as u32);
            assert_eq!(c.pixels[t[1] as usize * 21 + t[0] as usize], (i + 1) as u32);
            assert!(count(&c, (i + 1) as u32) >= 2);
        }

        // 在画布内部时走样模式保持经典 Bresenham。
        c.clear(0);
        c.line([1, 1], [4, 2], 7);
        let expected = [(1, 1), (2, 1), (3, 2), (4, 2)];
        assert_eq!(count(&c, 7), expected.len());
        for (x, y) in expected {
            assert_eq!(c.pixels[y * 21 + x], 7);
        }
    }

    #[test]
    fn line_offscreen_is_clipped_and_bounded() {
        let mut c = Canvas::new(20, 10);
        c.line([-1_000_000, 0], [1_000_000, 0], 5);
        for pixel in c.pixels.iter().take(20) {
            assert_eq!(*pixel, 5);
        }
        assert_eq!(count(&c, 5), 20);

        c.clear(0);
        c.line([-100, -100], [100, 100], 6);
        assert!(count(&c, 6) > 0);
        // 对角线 y=x 在 20x10 画布内只覆盖 (0,0)..(9,9)。
        assert_eq!(count(&c, 6), 10);

        c.clear(0);
        c.line([-50, -50], [-10, -10], 7);
        assert_eq!(count(&c, 7), 0);
        c.line([0, 100], [19, 100], 7);
        assert_eq!(count(&c, 7), 0);
    }

    #[test]
    fn line_degenerate_and_reversed() {
        let mut c = Canvas::new(5, 5);
        c.line([2, 2], [2, 2], 4);
        assert_eq!(count(&c, 4), 1);
        assert_eq!(c.pixels[2 * 5 + 2], 4);

        c.clear(0);
        c.line([4, 0], [0, 0], 3);
        assert_eq!(count(&c, 3), 5);
    }

    #[test]
    fn circle_midpoint_symmetry() {
        let mut c = Canvas::new(20, 20);
        c.circle([10, 10], 3, 9);
        // 半径 3 的八分圆采样点：(3,0)、(3,1)、(2,2)。
        let offsets = [
            (3, 0),
            (-3, 0),
            (0, 3),
            (0, -3),
            (3, 1),
            (3, -1),
            (-3, 1),
            (-3, -1),
            (1, 3),
            (-1, 3),
            (1, -3),
            (-1, -3),
            (2, 2),
            (2, -2),
            (-2, 2),
            (-2, -2),
        ];
        assert_eq!(count(&c, 9), offsets.len());
        for (dx, dy) in offsets {
            let x = (10 + dx) as usize;
            let y = (10 + dy) as usize;
            assert_eq!(c.pixels[y * 20 + x], 9, "offset ({dx},{dy})");
        }

        c.clear(0);
        c.circle([10, 10], 0, 1);
        assert_eq!(count(&c, 1), 1);
        assert_eq!(c.pixels[10 * 20 + 10], 1);
    }

    #[test]
    fn circle_negative_and_offscreen() {
        let mut c = Canvas::new(10, 10);
        c.circle([5, 5], -3, 1);
        assert_eq!(count(&c, 1), 0);

        c.circle([-100, -100], 2, 1);
        assert_eq!(count(&c, 1), 0);

        c.circle([9, 9], 3, 2);
        assert!(count(&c, 2) > 0);
        assert_eq!(c.pixels[6 * 10 + 9], 2);
    }

    #[test]
    fn circle_huge_radius_is_bounded() {
        // 画布完全在圆内：环不可能经过画布，应直接剔除。
        let mut c = Canvas::new(8, 8);
        c.circle([4, 4], i32::MAX, 1);
        assert_eq!(count(&c, 1), 0);

        // 半径很大但圆环确实穿过画布：走有界的逐像素兜底。
        let mut c = Canvas::new(20, 20);
        c.circle([-100_000, 10], 100_005, 2);
        assert!(count(&c, 2) > 0);
        assert_eq!(c.pixels[10 * 20 + 5], 2);
    }

    #[test]
    fn triangle_fills_boundaries_and_both_windings() {
        let mut c = Canvas::new(8, 8);
        let tri = [[0, 0], [4, 0], [0, 4]];
        c.triangle(tri, 1);
        let mut expected = 0;
        for y in 0..5 {
            for x in 0..5 {
                if x + y <= 4 {
                    assert_eq!(c.pixels[y * 8 + x], 1, "({x},{y})");
                    expected += 1;
                }
            }
        }
        assert_eq!(count(&c, 1), expected);
        assert_eq!(expected, 15);
        assert_eq!(c.pixels[8 + 4], 0);

        c.clear(0);
        c.triangle([[0, 4], [4, 0], [0, 0]], 2);
        assert_eq!(count(&c, 2), 15);

        c.clear(0);
        c.triangle([[1, 1], [2, 2], [3, 3]], 3);
        assert_eq!(count(&c, 3), 0);
    }

    #[test]
    fn triangle_clips_bounding_box() {
        let mut c = Canvas::new(12, 12);
        c.triangle([[-100, 0], [100, 0], [0, 100]], 4);
        assert!(count(&c, 4) > 0);
        // 该三角形覆盖整个 12x12 画布。
        assert_eq!(c.pixels[0], 4);
        assert_eq!(count(&c, 4), 12 * 12);
        assert_eq!(c.pixels[6 * 12 + 6], 4);
    }

    #[test]
    fn fill_rect_clips_all_sides() {
        let mut c = Canvas::new(10, 10);
        c.fill_rect(-2, -1, 4, 3, 1);
        assert_eq!(count(&c, 1), 4);
        assert_eq!(c.pixels[0], 1);
        assert_eq!(c.pixels[10 + 1], 1);
        assert_eq!(c.pixels[2 * 10], 0);

        c.clear(0);
        c.fill_rect(7, 7, 100, 100, 2);
        assert_eq!(count(&c, 2), 9);

        c.clear(0);
        c.fill_rect(-20, 0, 5, 5, 3);
        assert_eq!(count(&c, 3), 0);
        c.fill_rect(0, 0, 0, 10, 3);
        assert_eq!(count(&c, 3), 0);
    }

    #[test]
    fn save_ppm_binary_layout() {
        let mut c = Canvas::new(2, 1);
        c.pixels[0] = 0x00ff0000;
        c.pixels[1] = 0x0000ff00;
        let path = std::env::temp_dir().join(format!(
            "graphics_lab_canvas_{}_save_ppm.ppm",
            std::process::id()
        ));
        c.save_ppm(&path).unwrap();
        let bytes = std::fs::read(&path).unwrap();
        let _ = std::fs::remove_file(&path);
        assert_eq!(&bytes, b"P6\n2 1\n255\n\xff\x00\x00\x00\xff\x00");
    }

    #[test]
    fn scaled_canvas_maps_logical_rect_and_blend() {
        let mut c = Canvas::new_scaled(10, 8, 2.0);
        assert_eq!((c.width, c.height), (20, 16));
        c.fill_rect(2, 1, 3, 2, 0x00FF0000);
        assert_eq!(c.pixels[2 * 20 + 4], 0x00FF0000);
        assert_eq!(c.pixels[3 * 20 + 9], 0x00FF0000);
        assert_eq!(c.pixels[24], 0);
        c.blend(0, 0, 0x0000FF00, 128);
        assert_eq!(c.pixels[0], 0x00008000);
    }
}
