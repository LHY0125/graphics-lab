//! 4x4 齐次变换、观察矩阵与投影矩阵。
//!
//! 统一采用列向量约定：点写成 `[x, y, z, 1]^T`，`p' = M p`；
//! 复合矩阵 `A * B` 表示先应用 B 再应用 A。观察空间朝向 −Z，
//! 投影后的 NDC 坐标 x/y/z 都在 [−1,1]，光栅化器再映射到视口。

use std::ops::Mul;

#[derive(Clone, Copy, Debug)]
pub(crate) struct Mat4([[f64; 4]; 4]);

impl Mat4 {
    /// 单位矩阵：应用后点保持不变。
    pub const IDENTITY: Self = Self([
        [1., 0., 0., 0.],
        [0., 1., 0., 0.],
        [0., 0., 1., 0.],
        [0., 0., 0., 1.],
    ]);

    /// 对列向量执行 4×4 矩阵乘法；返回值仍是齐次坐标。
    pub fn apply(self, v: [f64; 4]) -> [f64; 4] {
        self.0
            .map(|row| row.into_iter().zip(v).map(|(a, b)| a * b).sum())
    }

    /// 平移矩阵：平移量放在第 4 列，乘以 `[x, y, z, 1]` 后直接加到坐标上。
    pub fn translation(t: [f64; 3]) -> Self {
        let mut m = Self::IDENTITY;
        for (i, t) in t.into_iter().enumerate() {
            m.0[i][3] = t;
        }
        m
    }

    /// 非均匀缩放：三个对角线元素分别缩放 x/y/z。
    pub fn scale(s: [f64; 3]) -> Self {
        let mut m = Self::IDENTITY;
        for (i, s) in s.into_iter().enumerate() {
            m.0[i][i] = s;
        }
        m
    }

    /// 绕坐标轴旋转，遵循右手定则；代码只填 3x3 旋转块，平移列保持为零。
    ///
    /// 旋转轴通过任意点时用 `about` 共轭。
    pub fn rotation(axis: usize, angle: f64) -> Self {
        let (s, c) = angle.sin_cos();
        let (a, b) = ((axis + 1) % 3, (axis + 2) % 3);
        let mut m = Self::IDENTITY;
        m.0[a][a] = c;
        m.0[a][b] = -s;
        m.0[b][a] = s;
        m.0[b][b] = c;
        m
    }

    /// 对垂直于 `axis` 的坐标平面取镜像；对角线对应分量取 −1。
    pub fn reflect(axis: usize) -> Self {
        let mut m = Self::IDENTITY;
        m.0[axis][axis] = -1.;
        m
    }

    /// 单参数错切：让第 `axis` 个坐标按下一个坐标线性偏移。
    ///
    /// 例如 `shear(0, k)` 把 x 改为 `x + k*y`，常用于演示错切保持平行线。
    pub fn shear(axis: usize, amount: f64) -> Self {
        let mut m = Self::IDENTITY;
        m.0[axis][(axis + 1) % 3] = amount;
        m
    }

    /// 把变换改写为绕任意中心 `pivot` 的同一变换。
    ///
    /// 形式为 `T(pivot) * M * T(-pivot)`：先把中心移到原点，应用 M，
    /// 再移回原位置。
    pub fn about(self, pivot: [f64; 3]) -> Self {
        Self::translation(pivot) * self * Self::translation(pivot.map(|x| -x))
    }

    /// 左上 3×3 的逆转置，用于变换法线；奇异矩阵退化为恒等。
    ///
    /// 数学形式是 `(M^{-1})^T`。这里先求余子式矩阵再除以行列式，
    /// 正好得到逆转置，避免显式求逆。均匀缩放时它与旋转部分只差一个正标量，
    /// 但剪切/非均匀缩放必须用逆转置才能保持法线与表面垂直。
    pub fn normal_matrix(self) -> [[f64; 3]; 3] {
        let m = self.0;
        let cofactor = [
            [
                m[1][1] * m[2][2] - m[1][2] * m[2][1],
                m[1][2] * m[2][0] - m[1][0] * m[2][2],
                m[1][0] * m[2][1] - m[1][1] * m[2][0],
            ],
            [
                m[0][2] * m[2][1] - m[0][1] * m[2][2],
                m[0][0] * m[2][2] - m[0][2] * m[2][0],
                m[0][1] * m[2][0] - m[0][0] * m[2][1],
            ],
            [
                m[0][1] * m[1][2] - m[0][2] * m[1][1],
                m[0][2] * m[1][0] - m[0][0] * m[1][2],
                m[0][0] * m[1][1] - m[0][1] * m[1][0],
            ],
        ];
        let determinant =
            m[0][0] * cofactor[0][0] + m[0][1] * cofactor[0][1] + m[0][2] * cofactor[0][2];
        if !determinant.is_finite() || determinant.abs() < 1e-12 {
            return [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        }
        cofactor.map(|row| row.map(|value| value / determinant))
    }

    /// 构造观察矩阵：把相机放到原点、视线朝向 −Z。
    ///
    /// 先由 `backward = normalize(eye - target)` 得到相机 z 轴，
    /// 再用世界 up 叉乘 backward 得到右轴，最后叉乘得到正交的 up 轴；
    /// 矩阵前三行是三个基向量，第四列把相机位置平移回原点。
    pub fn look_at(eye: [f64; 3], target: [f64; 3]) -> Self {
        let backward = unit(std::array::from_fn(|i| eye[i] - target[i]));
        let right = unit(cross([0., 1., 0.], backward));
        let up = cross(backward, right);
        let [r, u, b] = [right, up, backward].map(|v| [v[0], v[1], v[2], -dot(v, eye)]);
        Self([r, u, b, [0., 0., 0., 1.]])
    }

    /// 透视投影：`f = 1 / tan(fovy/2)`，`w = -z_view`。
    ///
    /// 透视除法后 x/y 与 `1/(-z)` 成正比，远处物体自然变小；
    /// 深度项把近、远平面映射到 NDC 的 −1 和 1。
    pub fn perspective(fovy_radians: f64, aspect: f64, near: f64, far: f64) -> Self {
        let f = 1. / (fovy_radians / 2.).tan();
        Self([
            [f / aspect, 0., 0., 0.],
            [0., f, 0., 0.],
            [
                0.,
                0.,
                (near + far) / (near - far),
                (2. * near * far) / (near - far),
            ],
            [0., 0., -1., 0.],
        ])
    }

    /// 正交投影：没有透视除法，x/y 直接按视景体半高与宽高比缩放；
    /// 平行线在投影后仍保持平行。
    pub fn orthographic(half_height: f64, aspect: f64, near: f64, far: f64) -> Self {
        Self([
            [1. / (half_height * aspect), 0., 0., 0.],
            [0., 1. / half_height, 0., 0.],
            [0., 0., 2. / (near - far), (near + far) / (near - far)],
            [0., 0., 0., 1.],
        ])
    }
}

impl Mul for Mat4 {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self {
        // 行主序乘法；对列向量先应用 rhs，再应用 self。
        Self(std::array::from_fn(|i| {
            std::array::from_fn(|j| (0..4).map(|k| self.0[i][k] * rhs.0[k][j]).sum())
        }))
    }
}

/// 三维点积；也用于求向量长度平方。
pub(crate) fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a.into_iter().zip(b).map(|(x, y)| x * y).sum()
}

/// 三维叉积；结果垂直于 a、b，方向服从右手定则。
pub(crate) fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// 把向量归一化为单位长度；调用方负责避免传入零向量。
pub(crate) fn unit(v: [f64; 3]) -> [f64; 3] {
    let length = dot(v, v).sqrt();
    v.map(|x| x / length)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::FRAC_PI_2;

    fn close(a: [f64; 4], b: [f64; 4]) {
        assert!(
            a.into_iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-9),
            "{a:?} != {b:?}"
        );
    }

    #[test]
    fn affine_operations_have_distinct_results() {
        let a = [2., 3., 4., 1.];
        close(Mat4::translation([1., 0., -1.]).apply(a), [3., 3., 3., 1.]);
        close(Mat4::scale([3., 1., 2.]).apply(a), [6., 3., 8., 1.]);
        close(Mat4::reflect(1).apply(a), [2., -3., 4., 1.]);
        close(Mat4::shear(2, 0.5).apply(a), [2., 3., 5., 1.]);
    }

    #[test]
    fn rotation_and_scale_leave_custom_pivot_stationary() {
        let q = [2., -1., 5.];
        let center = [2., -1., 5., 1.];
        let input = [3., -1., 5., 1.];
        let rotation = Mat4::rotation(2, FRAC_PI_2).about(q);
        let scale = Mat4::scale([2., 1., 1.]).about(q);
        close(rotation.apply(center), center);
        close(scale.apply(center), center);
        close((rotation * scale).apply(input), [2., 1., 5., 1.]);
    }

    #[test]
    fn normal_matrix_stays_perpendicular_under_nonuniform_scale() {
        // 球面上一点的法线与其两条切向量，缩放后仍应保持垂直。
        let transform = Mat4::scale([3.0, 1.0, 0.5]);
        let normal = unit([0.3, 0.8, 0.5]);
        let tangent = unit(cross(normal, [0., 1., 0.]));
        let bitangent = cross(normal, tangent);
        let n = transform.normal_matrix();
        let apply = |v: [f64; 3]| {
            [
                n[0][0] * v[0] + n[0][1] * v[1] + n[0][2] * v[2],
                n[1][0] * v[0] + n[1][1] * v[1] + n[1][2] * v[2],
                n[2][0] * v[0] + n[2][1] * v[1] + n[2][2] * v[2],
            ]
        };
        let scaled_normal = unit(apply(normal));
        for tangent in [tangent, bitangent] {
            let scaled_tangent = transform.apply([tangent[0], tangent[1], tangent[2], 0.0]);
            let scaled_tangent = [scaled_tangent[0], scaled_tangent[1], scaled_tangent[2]];
            assert!(dot(scaled_normal, scaled_tangent).abs() < 1e-9);
        }
    }

    #[test]
    fn look_at_places_target_on_view_axis() {
        let view = Mat4::look_at([3., 2., 4.], [3., 1., 0.]);
        close(view.apply([3., 2., 4., 1.]), [0., 0., 0., 1.]);
        close(view.apply([3., 1., 0., 1.]), [0., 0., -17_f64.sqrt(), 1.]);
    }

    #[test]
    fn project_depth_endpoints_and_perspective_foreshortening() {
        let p = Mat4::perspective(FRAC_PI_2, 1., 1., 10.);
        let o = Mat4::orthographic(1., 1., 1., 10.);
        let ndc = |m: Mat4, v| {
            let h = m.apply(v);
            h.map(|x| x / h[3])
        };
        for m in [p, o] {
            close(ndc(m, [0., 0., -1., 1.]), [0., 0., -1., 1.]);
            close(ndc(m, [0., 0., -10., 1.]), [0., 0., 1., 1.]);
        }
        assert!((ndc(p, [1., 0., -2., 1.])[0] - 0.5).abs() < 1e-9);
        assert!((ndc(o, [1., 0., -2., 1.])[0] - 1.).abs() < 1e-9);
    }
}
