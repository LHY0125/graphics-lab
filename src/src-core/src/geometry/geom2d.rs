//! 二维几何工具：矩形裁剪（Cohen–Sutherland / Liang–Barsky）与 3x3 仿射矩阵。
//!
//! 所有几何量使用 f64；矩阵按列向量约定参与乘法，`M * v` 表示先变换 v。
//! 仿射点写成齐次坐标 `[x, y, 1]^T`，平移放在矩阵第三列；旋转、缩放、
//! 错切和镜像占据左上 2x2 块。复合矩阵 `A * B` 表示先应用 B 再应用 A。
//! 裁剪函数对非有限输入返回 `None`，并保留输入线段的方向。

/// 轴对齐矩形；字段允许反向，裁剪函数会先规范化再使用。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub xmin: f64,
    pub ymin: f64,
    pub xmax: f64,
    pub ymax: f64,
}

impl Rect {
    /// 构造矩形；有限且顺序颠倒的边界会被规范化。含非有限值时原样保留，
    /// 交给裁剪函数统一拒绝。
    pub fn new(xmin: f64, ymin: f64, xmax: f64, ymax: f64) -> Self {
        if xmin.is_finite() && ymin.is_finite() && xmax.is_finite() && ymax.is_finite() {
            Self {
                xmin: xmin.min(xmax),
                ymin: ymin.min(ymax),
                xmax: xmin.max(xmax),
                ymax: ymin.max(ymax),
            }
        } else {
            Self {
                xmin,
                ymin,
                xmax,
                ymax,
            }
        }
    }
}

/// 校验并规范化矩形边界；任一坐标非有限则返回 None。
fn rect_bounds(rect: Rect) -> Option<(f64, f64, f64, f64)> {
    if !rect.xmin.is_finite()
        || !rect.ymin.is_finite()
        || !rect.xmax.is_finite()
        || !rect.ymax.is_finite()
    {
        return None;
    }
    Some((
        rect.xmin.min(rect.xmax),
        rect.ymin.min(rect.ymax),
        rect.xmin.max(rect.xmax),
        rect.ymin.max(rect.ymax),
    ))
}

const LEFT: u8 = 1;
const RIGHT: u8 = 2;
const TOP: u8 = 4;
const BOTTOM: u8 = 8;

/// 生成 Cohen–Sutherland 的四位区域码：左、右、上、下各占一位。
#[inline]
fn outcode(x: f64, y: f64, xmin: f64, ymin: f64, xmax: f64, ymax: f64) -> u8 {
    let mut code = 0;
    if x < xmin {
        code |= LEFT;
    } else if x > xmax {
        code |= RIGHT;
    }
    if y < ymin {
        code |= TOP;
    } else if y > ymax {
        code |= BOTTOM;
    }
    code
}

/// Cohen–Sutherland 线段裁剪。相切、退化线段与反向线段均支持。
/// 实现思路：
/// rect_bounds 先把矩形规范化，并拒绝非有限值。
/// outcode(x, y) 用 4 个二进制位表示点的位置：左、右、上、下各一位。
/// 循环最多 32 次：
/// 两个端点编码按位或为 0：整条线在矩形内，直接接受；
/// 两个端点编码按位与不为 0：整条线在同一侧，直接拒绝；
/// 否则选一个在矩形外的端点，按直线参数 t 求它和对应边界的交点，把端点“推”到矩形上，重新算编码再循环。
pub fn clip_cohen_sutherland(rect: Rect, a: [f64; 2], b: [f64; 2]) -> Option<[[f64; 2]; 2]> {
    let (xmin, ymin, xmax, ymax) = rect_bounds(rect)?;
    if !a[0].is_finite() || !a[1].is_finite() || !b[0].is_finite() || !b[1].is_finite() {
        return None;
    }

    let (mut x0, mut y0) = (a[0], a[1]);
    let (mut x1, mut y1) = (b[0], b[1]);
    let mut code0 = outcode(x0, y0, xmin, ymin, xmax, ymax);
    let mut code1 = outcode(x1, y1, xmin, ymin, xmax, ymax);

    // 编码规则：端点落在某条边界外，就把对应位设为 1；两个编码相与
    // 非零说明整条线段都在同一侧，可以直接拒绝。否则选一个外侧端点，
    // 用直线参数 t 求它与边界线的交点，把端点“推”到矩形上，再重新编码。
    for _ in 0..32 {
        if code0 | code1 == 0 {
            return Some([[x0, y0], [x1, y1]]);
        }
        if code0 & code1 != 0 {
            return None;
        }

        let code = if code0 != 0 { code0 } else { code1 };
        let (nx, ny) = if code & TOP != 0 {
            let t = (ymin - y0) / (y1 - y0);
            (x0 + t * (x1 - x0), ymin)
        } else if code & BOTTOM != 0 {
            let t = (ymax - y0) / (y1 - y0);
            (x0 + t * (x1 - x0), ymax)
        } else if code & RIGHT != 0 {
            let t = (xmax - x0) / (x1 - x0);
            (xmax, y0 + t * (y1 - y0))
        } else {
            let t = (xmin - x0) / (x1 - x0);
            (xmin, y0 + t * (y1 - y0))
        };
        if !nx.is_finite() || !ny.is_finite() {
            return None;
        }

        if code == code0 {
            x0 = nx;
            y0 = ny;
            code0 = outcode(x0, y0, xmin, ymin, xmax, ymax);
        } else {
            x1 = nx;
            y1 = ny;
            code1 = outcode(x1, y1, xmin, ymin, xmax, ymax);
        }
    }
    None
}

/// Liang–Barsky 线段裁剪，输出与 Cohen–Sutherland 一致。
/// 实现思路：
/// 线段写成参数方程 P(t) = a + t * (b - a)，初始区间 t0 = 0, t1 = 1。
/// 四条边界写成 p_i * t <= q_i，代码循环处理 (-dx, x0-xmin)、(dx, xmax-x0)、(-dy, y0-ymin)、(dy, ymax-y0)。
/// p == 0 时，如果 q < 0 说明线段平行且完全在外侧，直接拒绝。
/// 否则算 r = q / p：p < 0 是从外进入，收紧下界 t0 = max(t0, r)；p > 0 是从内离开，收紧上界 t1 = min(t1, r)。如果 t0 > t1 就拒绝。
/// 最后把 t0、t1 代回参数方程，得到裁剪后的两个端点。
pub fn clip_liang_barsky(rect: Rect, a: [f64; 2], b: [f64; 2]) -> Option<[[f64; 2]; 2]> {
    let (xmin, ymin, xmax, ymax) = rect_bounds(rect)?;
    if !a[0].is_finite() || !a[1].is_finite() || !b[0].is_finite() || !b[1].is_finite() {
        return None;
    }

    let (x0, y0) = (a[0], a[1]);
    let (x1, y1) = (b[0], b[1]);
    let dx = x1 - x0;
    let dy = y1 - y0;
    let mut t0 = 0.0_f64;
    let mut t1 = 1.0_f64;

    // 把线段写成 P(t)=a+t(b-a)，四条边界分别给出 p_i t <= q_i。
    // p<0 时交点从矩形外进入，收紧下界 t0；p>0 时交点从内离开，收紧上界 t1。
    // p=0 且 q<0 表示线段平行于该边界且完全在外侧，直接拒绝。
    for (p, q) in [
        (-dx, x0 - xmin),
        (dx, xmax - x0),
        (-dy, y0 - ymin),
        (dy, ymax - y0),
    ] {
        if p == 0.0 {
            if q < 0.0 {
                return None;
            }
        } else {
            let r = q / p;
            if r.is_nan() {
                return None;
            }
            if p < 0.0 {
                if r > t1 {
                    return None;
                }
                if r > t0 {
                    t0 = r;
                }
            } else {
                if r < t0 {
                    return None;
                }
                if r < t1 {
                    t1 = r;
                }
            }
        }
    }

    let at = |t: f64| {
        if t == 0.0 {
            [x0, y0]
        } else if t == 1.0 {
            [x1, y1]
        } else {
            [x0 + t * dx, y0 + t * dy]
        }
    };
    let start = at(t0);
    let end = at(t1);
    if !start[0].is_finite() || !start[1].is_finite() || !end[0].is_finite() || !end[1].is_finite()
    {
        return None;
    }
    Some([start, end])
}

/// 3x3 仿射矩阵，行主序存储，最后一行为 `[0, 0, 1]`。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mat3 {
    pub m: [[f64; 3]; 3],
}

impl Mat3 {
    /// 单位矩阵：应用后点保持不变。
    pub const IDENTITY: Self = Self {
        m: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
    };

    /// 平移矩阵：x/y 平移量写在第三列，乘以齐次点后直接加到坐标上。
    pub fn translation(x: f64, y: f64) -> Self {
        Self {
            m: [[1.0, 0.0, x], [0.0, 1.0, y], [0.0, 0.0, 1.0]],
        }
    }

    /// 绕原点逆时针旋转 `radians`；左上 2×2 块是余弦/正弦矩阵。
    pub fn rotation(radians: f64) -> Self {
        let (sin, cos) = radians.sin_cos();
        Self {
            m: [[cos, -sin, 0.0], [sin, cos, 0.0], [0.0, 0.0, 1.0]],
        }
    }

    /// 非均匀缩放：x/y 两个方向分别乘 `x`、`y`。
    pub fn scale(x: f64, y: f64) -> Self {
        Self {
            m: [[x, 0.0, 0.0], [0.0, y, 0.0], [0.0, 0.0, 1.0]],
        }
    }

    /// `x_by_y` 让 x 随 y 变化，`y_by_x` 让 y 随 x 变化。
    pub fn shear(x_by_y: f64, y_by_x: f64) -> Self {
        Self {
            m: [[1.0, x_by_y, 0.0], [y_by_x, 1.0, 0.0], [0.0, 0.0, 1.0]],
        }
    }

    /// 关于 x 轴的反射：y 坐标取反。
    pub fn reflect_x() -> Self {
        Self {
            m: [[1.0, 0.0, 0.0], [0.0, -1.0, 0.0], [0.0, 0.0, 1.0]],
        }
    }

    /// 关于 y 轴的反射：x 坐标取反。
    pub fn reflect_y() -> Self {
        Self {
            m: [[-1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        }
    }

    /// 以列向量 `[x, y, 1]` 应用仿射变换。
    pub fn apply(self, p: [f64; 2]) -> [f64; 2] {
        [
            self.m[0][0] * p[0] + self.m[0][1] * p[1] + self.m[0][2],
            self.m[1][0] * p[0] + self.m[1][1] * p[1] + self.m[1][2],
        ]
    }

    /// 把当前变换改写为绕 `pivot` 的同一变换。
    ///
    /// 共轭形式为 `T(pivot) * M * T(-pivot)`：先把 pivot 移到原点，
    /// 应用 M，再移回原位置，因此 pivot 本身保持不动。
    pub fn about(self, pivot: [f64; 2]) -> Self {
        Self::translation(pivot[0], pivot[1]) * self * Self::translation(-pivot[0], -pivot[1])
    }
}

impl std::ops::Mul for Mat3 {
    type Output = Mat3;

    fn mul(self, rhs: Mat3) -> Mat3 {
        // 行主序矩阵乘法；`self * rhs` 作用于列向量时等价于先 rhs 后 self。
        let mut m = [[0.0; 3]; 3];
        for (row, out) in m.iter_mut().enumerate() {
            for (col, value) in out.iter_mut().enumerate() {
                *value = (0..3).map(|k| self.m[row][k] * rhs.m[k][col]).sum();
            }
        }
        Mat3 { m }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: [f64; 2], b: [f64; 2], eps: f64) -> bool {
        (a[0] - b[0]).abs() <= eps && (a[1] - b[1]).abs() <= eps
    }

    type ClipFn = fn(Rect, [f64; 2], [f64; 2]) -> Option<[[f64; 2]; 2]>;

    fn assert_clip(
        f: ClipFn,
        rect: Rect,
        a: [f64; 2],
        b: [f64; 2],
        expected: Option<[[f64; 2]; 2]>,
    ) {
        let got = f(rect, a, b);
        match expected {
            None => assert!(got.is_none()),
            Some(exp) => {
                let got = got.expect("应裁剪出线段");
                assert!(close(got[0], exp[0], 1e-9), "起点 {got:?} != {exp:?}");
                assert!(close(got[1], exp[1], 1e-9), "终点 {got:?} != {exp:?}");
            }
        }
    }

    #[test]
    fn rect_normalizes_and_preserves_nonfinite() {
        let r = Rect::new(10.0, 8.0, 0.0, 2.0);
        assert_eq!(
            r,
            Rect {
                xmin: 0.0,
                ymin: 2.0,
                xmax: 10.0,
                ymax: 8.0
            }
        );
        let bad = Rect::new(f64::NAN, 0.0, 1.0, 1.0);
        assert!(bad.xmin.is_nan());
    }

    #[test]
    fn cohen_sutherland_edge_cases() {
        let rect = Rect::new(0.0, 0.0, 10.0, 10.0);

        // 完全在内部时原样返回。
        assert_clip(
            clip_cohen_sutherland,
            rect,
            [1.0, 2.0],
            [9.0, 8.0],
            Some([[1.0, 2.0], [9.0, 8.0]]),
        );
        // 横穿矩形。
        assert_clip(
            clip_cohen_sutherland,
            rect,
            [-5.0, 5.0],
            [15.0, 5.0],
            Some([[0.0, 5.0], [10.0, 5.0]]),
        );
        // 对角穿越。
        assert_clip(
            clip_cohen_sutherland,
            rect,
            [-2.0, -2.0],
            [12.0, 12.0],
            Some([[0.0, 0.0], [10.0, 10.0]]),
        );
        // 仅擦过右上角：退化为一个点。
        assert_clip(
            clip_cohen_sutherland,
            rect,
            [9.0, 11.0],
            [11.0, 9.0],
            Some([[10.0, 10.0], [10.0, 10.0]]),
        );
        // 沿下边界。
        assert_clip(
            clip_cohen_sutherland,
            rect,
            [-5.0, 10.0],
            [5.0, 10.0],
            Some([[0.0, 10.0], [5.0, 10.0]]),
        );
        // 完全在外，且两同侧 outcode 相交。
        assert_clip(
            clip_cohen_sutherland,
            rect,
            [-5.0, -5.0],
            [-1.0, -1.0],
            None,
        );
        // 退化点。
        assert_clip(
            clip_cohen_sutherland,
            rect,
            [5.0, 5.0],
            [5.0, 5.0],
            Some([[5.0, 5.0], [5.0, 5.0]]),
        );
        assert_clip(clip_cohen_sutherland, rect, [11.0, 5.0], [11.0, 5.0], None);
        // 方向保持不变。
        assert_clip(
            clip_cohen_sutherland,
            rect,
            [10.0, 5.0],
            [0.0, 5.0],
            Some([[10.0, 5.0], [0.0, 5.0]]),
        );
    }

    #[test]
    fn liang_barsky_edge_cases() {
        let rect = Rect::new(0.0, 0.0, 10.0, 10.0);

        assert_clip(
            clip_liang_barsky,
            rect,
            [1.0, 2.0],
            [9.0, 8.0],
            Some([[1.0, 2.0], [9.0, 8.0]]),
        );
        assert_clip(
            clip_liang_barsky,
            rect,
            [-5.0, 5.0],
            [15.0, 5.0],
            Some([[0.0, 5.0], [10.0, 5.0]]),
        );
        assert_clip(
            clip_liang_barsky,
            rect,
            [-2.0, -2.0],
            [12.0, 12.0],
            Some([[0.0, 0.0], [10.0, 10.0]]),
        );
        assert_clip(
            clip_liang_barsky,
            rect,
            [9.0, 11.0],
            [11.0, 9.0],
            Some([[10.0, 10.0], [10.0, 10.0]]),
        );
        assert_clip(
            clip_liang_barsky,
            rect,
            [-5.0, 10.0],
            [5.0, 10.0],
            Some([[0.0, 10.0], [5.0, 10.0]]),
        );
        assert_clip(clip_liang_barsky, rect, [-5.0, -5.0], [-1.0, -1.0], None);
        assert_clip(
            clip_liang_barsky,
            rect,
            [5.0, 5.0],
            [5.0, 5.0],
            Some([[5.0, 5.0], [5.0, 5.0]]),
        );
        assert_clip(clip_liang_barsky, rect, [11.0, 5.0], [11.0, 5.0], None);
        assert_clip(
            clip_liang_barsky,
            rect,
            [10.0, 5.0],
            [0.0, 5.0],
            Some([[10.0, 5.0], [0.0, 5.0]]),
        );
    }

    #[test]
    fn clipping_rejects_nonfinite_input() {
        let rect = Rect::new(0.0, 0.0, 10.0, 10.0);
        assert!(clip_cohen_sutherland(rect, [f64::NAN, 0.0], [5.0, 5.0]).is_none());
        assert!(clip_liang_barsky(rect, [0.0, f64::INFINITY], [5.0, 5.0]).is_none());
        let bad_rect = Rect::new(0.0, 0.0, f64::NAN, 10.0);
        assert!(clip_cohen_sutherland(bad_rect, [1.0, 1.0], [5.0, 5.0]).is_none());
        assert!(clip_liang_barsky(bad_rect, [1.0, 1.0], [5.0, 5.0]).is_none());
    }

    #[test]
    fn two_clippers_agree_on_reversed_rect() {
        let rect = Rect::new(10.0, 10.0, 0.0, 0.0);
        let a = [-5.0, 3.0];
        let b = [15.0, 7.0];
        let cs = clip_cohen_sutherland(rect, a, b).unwrap();
        let lb = clip_liang_barsky(rect, a, b).unwrap();
        assert!(close(cs[0], lb[0], 1e-9) && close(cs[1], lb[1], 1e-9));
        assert!(close(cs[0], [0.0, 4.0], 1e-9));
        assert!(close(cs[1], [10.0, 6.0], 1e-9));
    }

    #[test]
    fn clippers_agree_on_many_segments() {
        struct Lcg(u64);
        impl Lcg {
            fn next(&mut self) -> f64 {
                self.0 = self
                    .0
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                ((self.0 >> 11) as f64) / ((1u64 << 53) as f64)
            }
            fn coord(&mut self) -> f64 {
                self.next() * 40.0 - 20.0
            }
        }

        let rect = Rect::new(0.0, 0.0, 10.0, 10.0);
        let mut rng = Lcg(0x1234_5678_9abc_def0);
        for _ in 0..1000 {
            let a = [rng.coord(), rng.coord()];
            let b = [rng.coord(), rng.coord()];
            let cs = clip_cohen_sutherland(rect, a, b);
            let lb = clip_liang_barsky(rect, a, b);
            match (cs, lb) {
                (None, None) => {}
                (Some(c), Some(l)) => {
                    assert!(
                        close(c[0], l[0], 1e-7) && close(c[1], l[1], 1e-7),
                        "两种裁剪不一致：a={a:?} b={b:?} cs={c:?} lb={l:?}"
                    );
                    for p in c {
                        assert!(p[0] >= -1e-9 && p[0] <= 10.0 + 1e-9);
                        assert!(p[1] >= -1e-9 && p[1] <= 10.0 + 1e-9);
                    }
                }
                (c, l) => panic!("去除判定不一致：a={a:?} b={b:?} cs={c:?} lb={l:?}"),
            }
        }
    }

    #[test]
    fn mat3_basic_transforms() {
        assert_eq!(Mat3::translation(3.0, -2.0).apply([1.0, 4.0]), [4.0, 2.0]);
        assert_eq!(Mat3::scale(2.0, 3.0).apply([1.5, -2.0]), [3.0, -6.0]);
        assert_eq!(Mat3::shear(2.0, 0.0).apply([1.0, 3.0]), [7.0, 3.0]);
        assert_eq!(Mat3::shear(0.0, 2.0).apply([3.0, 1.0]), [3.0, 7.0]);
        assert_eq!(Mat3::reflect_x().apply([2.0, 3.0]), [2.0, -3.0]);
        assert_eq!(Mat3::reflect_y().apply([2.0, 3.0]), [-2.0, 3.0]);

        let rotated = Mat3::rotation(std::f64::consts::FRAC_PI_2).apply([1.0, 0.0]);
        assert!(close(rotated, [0.0, 1.0], 1e-12));
    }

    #[test]
    fn mat3_mul_composes_right_to_left() {
        let p = [1.0, 0.0];
        let translate_then_rotate =
            Mat3::rotation(std::f64::consts::FRAC_PI_2) * Mat3::translation(10.0, 0.0);
        assert!(
            close(translate_then_rotate.apply(p), [0.0, 11.0], 1e-12),
            "先平移再旋转"
        );

        let rotate_then_translate =
            Mat3::translation(10.0, 0.0) * Mat3::rotation(std::f64::consts::FRAC_PI_2);
        assert!(
            close(rotate_then_translate.apply(p), [10.0, 1.0], 1e-12),
            "先旋转再平移"
        );

        let m = Mat3::translation(1.0, 2.0) * Mat3::scale(2.0, 2.0);
        assert_eq!(m.apply([3.0, 3.0]), [7.0, 8.0]);
        let via_identity = Mat3::IDENTITY * m;
        assert_eq!(via_identity.apply([3.0, 3.0]), [7.0, 8.0]);
    }

    #[test]
    fn mat3_about_keeps_pivot_fixed() {
        let pivot = [1.0, 1.0];
        let m = Mat3::rotation(std::f64::consts::FRAC_PI_2).about(pivot);
        assert!(close(m.apply(pivot), pivot, 1e-12));
        assert!(close(m.apply([2.0, 1.0]), [1.0, 2.0], 1e-12));

        let m = Mat3::scale(2.0, 2.0).about(pivot);
        assert!(close(m.apply(pivot), pivot, 1e-12));
        assert!(close(m.apply([3.0, 1.0]), [5.0, 1.0], 1e-12));

        let m = Mat3::translation(3.0, 4.0).about(pivot);
        assert!(close(m.apply(pivot), [4.0, 5.0], 1e-12));
        assert!(close(m.apply([2.0, 1.0]), [5.0, 5.0], 1e-12));
    }
}
