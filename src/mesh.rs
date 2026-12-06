//! OBJ 网格读取：保留顶点与三角面，解析失败一律返回带行号的错误。
//!
//! 只处理 `v` 与 `f` 两类记录；`vt`、`vn`、材质等其余记录忽略。
//! 面索引支持 `v`、`v/vt`、`v//vn`、`v/vt/vn` 四种写法以及 OBJ 的相对负索引。

use std::error::Error;
use std::fmt;

/// OBJ 中的非法记录。`line` 从 1 开始计数。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ObjError {
    line: usize,
    message: String,
}

impl ObjError {
    fn new(line: usize, message: impl Into<String>) -> Self {
        Self {
            line,
            message: message.into(),
        }
    }
}

impl fmt::Display for ObjError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "OBJ 第 {} 行：{}", self.line, self.message)
    }
}

impl Error for ObjError {}

/// CPU 端三角网格。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mesh {
    pub vertices: Vec<[f64; 3]>,
    pub triangles: Vec<[usize; 3]>,
}

impl Mesh {
    /// 从 OBJ 文本构造网格；遇到非法顶点、非法面或非平面凹面时返回错误。
    pub fn from_obj(source: &str) -> Result<Self, ObjError> {
        let mut mesh = Self::default();
        for (line_index, raw_line) in source.lines().enumerate() {
            let line_number = line_index + 1;
            // 行内注释在 `#` 之后，直接截断；空行跳过。
            let line = raw_line.split('#').next().unwrap_or("").trim();
            if line.is_empty() {
                continue;
            }
            let mut fields = line.split_whitespace();
            let keyword = fields.next().unwrap_or("");
            match keyword {
                "v" => {
                    let vertex = parse_vertex(fields, line_number)?;
                    mesh.vertices.push(vertex);
                }
                "f" => {
                    let indices = parse_face(fields, mesh.vertices.len(), line_number)?;
                    triangulate_face(&mesh.vertices, &indices, line_number, &mut mesh.triangles)?;
                }
                _ => {}
            }
        }
        Ok(mesh)
    }

    /// 以包围盒中心为原点、最长轴为直径做均匀缩放，使所有坐标落在 [-1,1]。
    /// 空网格原样返回；所有顶点重合时收缩到原点。
    pub fn normalized(mut self) -> Self {
        if self.vertices.is_empty() {
            return self;
        }

        let mut min = self.vertices[0];
        let mut max = self.vertices[0];
        for vertex in &self.vertices[1..] {
            for axis in 0..3 {
                min[axis] = min[axis].min(vertex[axis]);
                max[axis] = max[axis].max(vertex[axis]);
            }
        }

        // 用 min/2 + max/2 求中点，避免 min + max 在超大坐标下溢出。
        let center = [
            min[0] * 0.5 + max[0] * 0.5,
            min[1] * 0.5 + max[1] * 0.5,
            min[2] * 0.5 + max[2] * 0.5,
        ];

        let mut max_distance = 0.0_f64;
        for vertex in &self.vertices {
            for axis in 0..3 {
                max_distance = max_distance.max((vertex[axis] - center[axis]).abs());
            }
        }

        let scale = if max_distance > 0.0 {
            1.0 / max_distance
        } else {
            0.0
        };
        for vertex in &mut self.vertices {
            for axis in 0..3 {
                let offset = vertex[axis] - center[axis];
                vertex[axis] = if scale.is_finite() && scale > 0.0 {
                    (offset * scale).clamp(-1.0, 1.0)
                } else {
                    // 极端小尺度下 1/max_distance 可能溢出；此时偏移量本身已小于 1。
                    offset
                };
            }
        }
        self
    }
}

fn parse_vertex<'a>(
    mut fields: impl Iterator<Item = &'a str>,
    line: usize,
) -> Result<[f64; 3], ObjError> {
    let mut vertex = [0.0; 3];
    for value in &mut vertex {
        let token = fields
            .next()
            .ok_or_else(|| ObjError::new(line, "顶点需要 3 个坐标"))?;
        let coordinate = token
            .parse::<f64>()
            .map_err(|_| ObjError::new(line, format!("顶点坐标 `{token}` 不是数字")))?;
        if !coordinate.is_finite() {
            return Err(ObjError::new(
                line,
                format!("顶点坐标 `{token}` 不是有限数值"),
            ));
        }
        *value = coordinate;
    }
    Ok(vertex)
}

fn parse_face<'a>(
    fields: impl Iterator<Item = &'a str>,
    vertex_count: usize,
    line: usize,
) -> Result<Vec<usize>, ObjError> {
    let mut indices = Vec::new();
    for token in fields {
        let vertex_field = token.split('/').next().unwrap_or("");
        if vertex_field.is_empty() {
            return Err(ObjError::new(
                line,
                format!("面顶点 `{token}` 缺少顶点索引"),
            ));
        }
        let raw = vertex_field
            .parse::<i64>()
            .map_err(|_| ObjError::new(line, format!("面索引 `{vertex_field}` 不是整数")))?;
        indices.push(resolve_index(raw, vertex_count, line, token)?);
    }

    if indices.len() < 3 {
        return Err(ObjError::new(line, "面至少需要 3 个顶点"));
    }
    for i in 0..indices.len() {
        for j in i + 1..indices.len() {
            if indices[i] == indices[j] {
                return Err(ObjError::new(line, "面包含重复顶点"));
            }
        }
    }
    Ok(indices)
}

fn resolve_index(
    raw: i64,
    vertex_count: usize,
    line: usize,
    token: &str,
) -> Result<usize, ObjError> {
    if raw == 0 {
        return Err(ObjError::new(line, format!("面索引 `{token}` 不能为 0")));
    }
    let resolved = if raw > 0 {
        // OBJ 正索引从 1 开始。
        let index = usize::try_from(raw - 1)
            .map_err(|_| ObjError::new(line, format!("面索引 `{token}` 超出范围")))?;
        if index >= vertex_count {
            return Err(ObjError::new(
                line,
                format!("面索引 `{token}` 超出当前顶点数 {vertex_count}"),
            ));
        }
        index
    } else {
        // 负索引相对当前已读顶点：-1 是最后一个，-vertex_count 是第一个。
        let offset = usize::try_from(raw.unsigned_abs())
            .map_err(|_| ObjError::new(line, format!("面索引 `{token}` 超出范围")))?;
        if offset == 0 || offset > vertex_count {
            return Err(ObjError::new(
                line,
                format!("面索引 `{token}` 超出当前顶点数 {vertex_count}"),
            ));
        }
        vertex_count - offset
    };
    Ok(resolved)
}

/// 校验并扇形三角化一个平面凸多边形。
fn triangulate_face(
    vertices: &[[f64; 3]],
    indices: &[usize],
    line: usize,
    triangles: &mut Vec<[usize; 3]>,
) -> Result<(), ObjError> {
    validate_planar_convex(vertices, indices, line)?;
    let first = indices[0];
    for i in 1..indices.len() - 1 {
        triangles.push([first, indices[i], indices[i + 1]]);
    }
    Ok(())
}

fn validate_planar_convex(
    vertices: &[[f64; 3]],
    indices: &[usize],
    line: usize,
) -> Result<(), ObjError> {
    let count = indices.len();
    let base = vertices[indices[0]];

    let mut min = base;
    let mut max = base;
    for &index in indices {
        let point = vertices[index];
        for axis in 0..3 {
            min[axis] = min[axis].min(point[axis]);
            max[axis] = max[axis].max(point[axis]);
        }
    }
    let extent = max[0] - min[0];
    let extent = extent.max(max[1] - min[1]).max(max[2] - min[2]);
    if !extent.is_finite() || extent <= 0.0 {
        return Err(ObjError::new(line, "面退化或所有顶点重合"));
    }

    // 先平移到局部坐标并缩放到单位尺度，后续容差才有统一含义。
    let scaled: Vec<[f64; 3]> = indices
        .iter()
        .map(|&index| {
            let p = vertices[index];
            [
                (p[0] - base[0]) / extent,
                (p[1] - base[1]) / extent,
                (p[2] - base[2]) / extent,
            ]
        })
        .collect();

    // Newell 法向：长度正比于多边形面积，方向由绕序决定。
    let mut normal = [0.0; 3];
    for i in 0..count {
        let a = scaled[i];
        let b = scaled[(i + 1) % count];
        normal[0] += (a[1] - b[1]) * (a[2] + b[2]);
        normal[1] += (a[2] - b[2]) * (a[0] + b[0]);
        normal[2] += (a[0] - b[0]) * (a[1] + b[1]);
    }
    let length_squared = normal[0] * normal[0] + normal[1] * normal[1] + normal[2] * normal[2];
    if !length_squared.is_finite() || length_squared <= 1e-24 {
        return Err(ObjError::new(line, "面退化或面积为零"));
    }
    let inverse_length = 1.0 / length_squared.sqrt();
    let unit_normal = normal.map(|value| value * inverse_length);

    // 平面判定：所有点到拟合平面的距离都应接近零。
    for point in &scaled {
        let distance =
            unit_normal[0] * point[0] + unit_normal[1] * point[1] + unit_normal[2] * point[2];
        if distance.abs() > 1e-7 {
            return Err(ObjError::new(line, "面不是平面多边形"));
        }
    }

    // 投影到法向绝对值最大的坐标平面，检查所有转角同向（允许共线点）。
    let abs_normal = unit_normal.map(f64::abs);
    let drop_axis = if abs_normal[0] >= abs_normal[1] && abs_normal[0] >= abs_normal[2] {
        0
    } else if abs_normal[1] >= abs_normal[2] {
        1
    } else {
        2
    };
    let (u, v) = match drop_axis {
        0 => (1, 2),
        1 => (0, 2),
        _ => (0, 1),
    };

    let mut turn_sign = 0_i8;
    for i in 0..count {
        let a = scaled[(i + count - 1) % count];
        let b = scaled[i];
        let c = scaled[(i + 1) % count];
        let edge0 = [b[u] - a[u], b[v] - a[v]];
        let edge1 = [c[u] - b[u], c[v] - b[v]];
        let cross = edge0[0] * edge1[1] - edge0[1] * edge1[0];
        let sign = if cross > 1e-12 {
            1
        } else if cross < -1e-12 {
            -1
        } else {
            0
        };
        if sign != 0 {
            if turn_sign != 0 && sign != turn_sign {
                return Err(ObjError::new(line, "面不是凸多边形"));
            }
            turn_sign = sign;
        }
    }
    if turn_sign == 0 {
        return Err(ObjError::new(line, "面退化或所有顶点共线"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_slash_fields_and_relative_indices() {
        let source = "\
# 一个正方形和它的负索引三角形
v 0 0 0
v 1 0 0
v 1 1 0
v 0 1 0
vt 0 0
vn 0 0 1
f 1/1/1 2/1/1 3/1/1 4/1/1
f -4//1 -3//1 -2//1
";
        let mesh = Mesh::from_obj(source).unwrap();
        assert_eq!(mesh.vertices.len(), 4);
        assert_eq!(mesh.triangles, vec![[0, 1, 2], [0, 2, 3], [0, 1, 2]]);
    }

    #[test]
    fn rejects_bad_indices_and_unsupported_faces() {
        let bad_index = "v 0 0 0\nv 1 0 0\nv 0 1 0\nf 0 1 2\n";
        assert!(Mesh::from_obj(bad_index).is_err());

        let out_of_range = "v 0 0 0\nv 1 0 0\nv 0 1 0\nf 1 2 4\n";
        assert!(Mesh::from_obj(out_of_range).is_err());

        let concave = "\
v 0 0 0
v 2 0 0
v 2 2 0
v 1 0.5 0
v 0 2 0
f 1 2 3 4 5
";
        assert!(Mesh::from_obj(concave).is_err());

        let non_planar = "\
v 0 0 0
v 1 0 0
v 1 1 0
v 0 1 1
f 1 2 3 4
";
        assert!(Mesh::from_obj(non_planar).is_err());

        let collinear = "v 0 0 0\nv 1 0 0\nv 2 0 0\nf 1 2 3\n";
        assert!(Mesh::from_obj(collinear).is_err());
    }

    #[test]
    fn normalized_centers_and_fits_the_unit_cube() {
        let mesh = Mesh {
            vertices: vec![[10.0, -20.0, 5.0], [14.0, -16.0, 5.0], [12.0, -14.0, 7.0]],
            ..Mesh::default()
        };
        let normalized = mesh.normalized();

        let mut min = normalized.vertices[0];
        let mut max = normalized.vertices[0];
        for vertex in &normalized.vertices[1..] {
            for axis in 0..3 {
                min[axis] = min[axis].min(vertex[axis]);
                max[axis] = max[axis].max(vertex[axis]);
            }
        }
        for axis in 0..3 {
            assert!((min[axis] + max[axis]).abs() < 1e-12);
            assert!(min[axis] >= -1.0 - 1e-12 && max[axis] <= 1.0 + 1e-12);
        }
        let diameter = (0..3).map(|axis| max[axis] - min[axis]).fold(0.0, f64::max);
        assert!((diameter - 2.0).abs() < 1e-12);

        let empty = Mesh::default().normalized();
        assert!(empty.vertices.is_empty());
    }
}
