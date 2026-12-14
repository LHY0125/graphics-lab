//! OBJ 网格读取、法线/UV 补全与程序化球体。
//!
//! 面索引支持 `v`、`v/vt`、`v//vn`、`v/vt/vn` 四种写法以及 OBJ 的相对负索引。
//! 纹理坐标与法线是逐顶点属性：只有所有面都引用 `vt`/`vn` 时才使用文件值，
//! 否则分别用包围盒投影和面积加权平均生成，保证光栅化阶段属性长度一致。

use std::collections::HashMap;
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

/// CPU 端三角网格；`normals` 与 `uvs` 始终和 `vertices` 等长。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mesh {
    /// 世界/模型空间顶点坐标。
    pub vertices: Vec<[f64; 3]>,
    /// 与 `vertices` 等长的顶点法线。
    pub normals: Vec<[f64; 3]>,
    /// 与 `vertices` 等长的 UV。
    pub uvs: Vec<[f64; 2]>,
    /// 每个三角形的三个顶点下标，统一按逆时针绕序。
    pub triangles: Vec<[usize; 3]>,
}

#[derive(Clone, Copy)]
struct Corner {
    position: usize,
    texcoord: Option<usize>,
    normal: Option<usize>,
}

impl Mesh {
    /// 从 OBJ 文本构造网格；遇到非法顶点、非法面或非平面凹面时返回错误。
    pub fn from_obj(source: &str) -> Result<Self, ObjError> {
        let mut positions = Vec::new();
        let mut texcoords = Vec::new();
        let mut normals = Vec::new();
        let mut faces: Vec<Vec<Corner>> = Vec::new();

        for (line_index, raw_line) in source.lines().enumerate() {
            let line_number = line_index + 1;
            // 行内注释在 `#` 之后，直接截断；空行跳过。OBJ 不要求
            // 顶点、纹理和法线出现在同一行，这里先分别收集，最后统一索引。
            let line = raw_line.split('#').next().unwrap_or("").trim();
            if line.is_empty() {
                continue;
            }
            let mut fields = line.split_whitespace();
            let keyword = fields.next().unwrap_or("");
            match keyword {
                "v" => positions.push(parse_vertex(fields, line_number)?),
                "vt" => texcoords.push(parse_uv(fields, line_number)?),
                "vn" => normals.push(parse_normal(fields, line_number)?),
                "f" => {
                    let corners = parse_face(
                        fields,
                        positions.len(),
                        texcoords.len(),
                        normals.len(),
                        line_number,
                    )?;
                    let indices: Vec<usize> = corners.iter().map(|c| c.position).collect();
                    validate_planar_convex(&positions, &indices, line_number)?;
                    faces.push(corners);
                }
                _ => {}
            }
        }

        // 属性必须完整才启用：部分面缺 vt/vn 时整张网格回退到生成属性。
        // 这样光栅化阶段拿到的 normals/uvs 始终与 vertices 等长。
        let use_uv = !texcoords.is_empty()
            && faces
                .iter()
                .all(|face| face.iter().all(|corner| corner.texcoord.is_some()));
        let use_normal = !normals.is_empty()
            && faces
                .iter()
                .all(|face| face.iter().all(|corner| corner.normal.is_some()));
        if !use_normal {
            // 先按源位置累计，再复制给 UV 接缝两侧的渲染顶点。
            normals = Self::generate_normals(&positions, &faces);
        }

        let mut mesh = Self::default();
        // OBJ 的同一个位置在不同面上可以带不同 uv/normal；用
        // (position, texcoord, normal) 三元组做键，把一个位置拆成多个
        // 渲染顶点，才能让硬表面每个面拥有独立的法线与 UV。
        let mut vertex_map: HashMap<(usize, usize, usize), usize> = HashMap::new();
        for face in &faces {
            let mut indices = Vec::with_capacity(face.len());
            for corner in face {
                let key = (
                    corner.position,
                    if use_uv {
                        corner.texcoord.unwrap()
                    } else {
                        usize::MAX
                    },
                    if use_normal {
                        corner.normal.unwrap()
                    } else {
                        usize::MAX
                    },
                );
                let index = if let Some(&existing) = vertex_map.get(&key) {
                    existing
                } else {
                    let index = mesh.vertices.len();
                    mesh.vertices.push(positions[corner.position]);
                    if use_normal {
                        mesh.normals.push(normals[corner.normal.unwrap()]);
                    } else {
                        mesh.normals.push(normals[corner.position]);
                    }
                    if use_uv {
                        mesh.uvs.push(texcoords[corner.texcoord.unwrap()]);
                    }
                    vertex_map.insert(key, index);
                    index
                };
                indices.push(index);
            }
            // 面已在解析时验证为平面凸多边形，直接以第 0 个顶点为公共点
            // 扇形三角化；这样无需耳切法也能保证三角形不越出多边形。
            for i in 1..indices.len() - 1 {
                mesh.triangles
                    .push([indices[0], indices[i], indices[i + 1]]);
            }
        }

        if !use_uv {
            mesh.generate_uvs();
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
        // 均匀缩放 + 平移不改变方向，法线与 UV 原样保留。
        self
    }

    /// 生成单位球（半径 1），带有解析法线与经纬 UV。
    ///
    /// `segments` 是经度分段，`rings` 是纬度分段。极点处会出现零面积三角形，
    /// 光栅化阶段会按面积过滤，换取索引简单。
    pub fn sphere(segments: usize, rings: usize) -> Self {
        let segments = segments.max(3);
        let rings = rings.max(2);
        let mut mesh = Self::default();
        for ring in 0..=rings {
            let theta = std::f64::consts::PI * ring as f64 / rings as f64;
            let (sin_theta, cos_theta) = theta.sin_cos();
            for segment in 0..=segments {
                let phi = std::f64::consts::TAU * segment as f64 / segments as f64;
                let (sin_phi, cos_phi) = phi.sin_cos();
                let point = [sin_theta * cos_phi, cos_theta, sin_theta * sin_phi];
                mesh.vertices.push(point);
                mesh.normals.push(point);
                mesh.uvs
                    .push([segment as f64 / segments as f64, ring as f64 / rings as f64]);
            }
        }
        let row = segments + 1;
        for ring in 0..rings {
            for segment in 0..segments {
                let a = ring * row + segment;
                let b = a + 1;
                let d = (ring + 1) * row + segment;
                let c = d + 1;
                // 纬度增大的方向与经度增大的方向叉乘指向球外。
                mesh.triangles.push([a, b, c]);
                mesh.triangles.push([a, c, d]);
            }
        }
        mesh
    }

    /// 按源位置索引生成面积加权法线，避免 UV 拆分制造额外的光照接缝。
    fn generate_normals(positions: &[[f64; 3]], faces: &[Vec<Corner>]) -> Vec<[f64; 3]> {
        let mut normals = vec![[0.0; 3]; positions.len()];
        for polygon in faces {
            // 与最终网格使用相同的扇形三角化及面积权重。
            for i in 1..polygon.len() - 1 {
                let triangle = [
                    polygon[0].position,
                    polygon[i].position,
                    polygon[i + 1].position,
                ];
                let [a, b, c] = triangle.map(|index| positions[index]);
                let face = [
                    (b[1] - a[1]) * (c[2] - a[2]) - (b[2] - a[2]) * (c[1] - a[1]),
                    (b[2] - a[2]) * (c[0] - a[0]) - (b[0] - a[0]) * (c[2] - a[2]),
                    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]),
                ];
                for index in triangle {
                    for axis in 0..3 {
                        normals[index][axis] += face[axis];
                    }
                }
            }
        }
        normals
            .into_iter()
            .map(|normal| normalize_or(normal, [0., 1., 0.]))
            .collect()
    }

    /// 缺少 `vt` 时把 x/z 包围盒投影到 [0,1]，作为程序化球体与降级模型的纹理坐标。
    fn generate_uvs(&mut self) {
        // 缺少 vt 时，用 x/z 包围盒做平面投影：把模型俯视投影到单位方形，
        // 作为最简纹理坐标；它不适合复杂曲面，但足以演示棋盘纹理。
        let mut min = [f64::INFINITY; 2];
        let mut max = [f64::NEG_INFINITY; 2];
        for vertex in &self.vertices {
            min[0] = min[0].min(vertex[0]);
            min[1] = min[1].min(vertex[2]);
            max[0] = max[0].max(vertex[0]);
            max[1] = max[1].max(vertex[2]);
        }
        let extent = [max[0] - min[0], max[1] - min[1]];
        self.uvs = self
            .vertices
            .iter()
            .map(|vertex| {
                let mut uv = [0.5; 2];
                for axis in 0..2 {
                    if extent[axis].is_finite() && extent[axis] > 1e-12 {
                        uv[axis] =
                            (vertex[if axis == 0 { 0 } else { 2 }] - min[axis]) / extent[axis];
                    }
                }
                uv
            })
            .collect();
    }
}

/// 归一化三维向量；长度为零或非有限时使用 `fallback`。
fn normalize_or(vector: [f64; 3], fallback: [f64; 3]) -> [f64; 3] {
    let length = vector.iter().map(|value| value * value).sum::<f64>().sqrt();
    if length.is_finite() && length > 1e-12 {
        vector.map(|value| value / length)
    } else {
        fallback
    }
}

/// 解析一行 `v x y z`；坐标必须是有限数值。
fn parse_vertex<'a>(
    mut fields: impl Iterator<Item = &'a str>,
    line: usize,
) -> Result<[f64; 3], ObjError> {
    let mut vertex = [0.0; 3];
    for value in &mut vertex {
        let token = fields
            .next()
            .ok_or_else(|| ObjError::new(line, "顶点需要 3 个坐标"))?;
        let coordinate = parse_number(token, line, "顶点坐标")?;
        *value = coordinate;
    }
    Ok(vertex)
}

/// 解析一行 `vt u v`；OBJ 的第三维 w 不使用。
fn parse_uv<'a>(
    mut fields: impl Iterator<Item = &'a str>,
    line: usize,
) -> Result<[f64; 2], ObjError> {
    let mut uv = [0.0; 2];
    for value in &mut uv {
        let token = fields
            .next()
            .ok_or_else(|| ObjError::new(line, "纹理坐标需要 2 个分量"))?;
        *value = parse_number(token, line, "纹理坐标")?;
    }
    Ok(uv)
}

/// 解析一行 `vn x y z`；文件中的法线允许非单位长度，使用时再归一化。
fn parse_normal<'a>(
    mut fields: impl Iterator<Item = &'a str>,
    line: usize,
) -> Result<[f64; 3], ObjError> {
    let mut normal = [0.0; 3];
    for value in &mut normal {
        let token = fields
            .next()
            .ok_or_else(|| ObjError::new(line, "法线需要 3 个分量"))?;
        *value = parse_number(token, line, "法线")?;
    }
    Ok(normal)
}

/// 把 OBJ 字段解析为有限 f64；`kind` 只用于错误信息。
fn parse_number(token: &str, line: usize, kind: &str) -> Result<f64, ObjError> {
    let value = token
        .parse::<f64>()
        .map_err(|_| ObjError::new(line, format!("{kind} `{token}` 不是数字")))?;
    if !value.is_finite() {
        return Err(ObjError::new(
            line,
            format!("{kind} `{token}` 不是有限数值"),
        ));
    }
    Ok(value)
}

/// 解析 `f` 面的每个 `v/vt/vn` 字段，并把一基索引换算为当前网格下标。
fn parse_face<'a>(
    fields: impl Iterator<Item = &'a str>,
    position_count: usize,
    texcoord_count: usize,
    normal_count: usize,
    line: usize,
) -> Result<Vec<Corner>, ObjError> {
    let mut corners = Vec::new();
    for token in fields {
        let mut parts = token.split('/');
        let vertex_field = parts.next().unwrap_or("");
        if vertex_field.is_empty() {
            return Err(ObjError::new(
                line,
                format!("面顶点 `{token}` 缺少顶点索引"),
            ));
        }
        let position = resolve_position(vertex_field, position_count, line, token)?;
        let texcoord = match parts.next() {
            None | Some("") => None,
            Some(field) => Some(resolve_position(field, texcoord_count, line, token)?),
        };
        let normal = match parts.next() {
            None | Some("") => None,
            Some(field) => Some(resolve_position(field, normal_count, line, token)?),
        };
        if parts.next().is_some() {
            return Err(ObjError::new(line, format!("面顶点 `{token}` 字段过多")));
        }
        corners.push(Corner {
            position,
            texcoord,
            normal,
        });
    }

    if corners.len() < 3 {
        return Err(ObjError::new(line, "面至少需要 3 个顶点"));
    }
    for i in 0..corners.len() {
        for j in i + 1..corners.len() {
            if corners[i].position == corners[j].position {
                return Err(ObjError::new(line, "面包含重复顶点"));
            }
        }
    }
    Ok(corners)
}

/// 把 OBJ 正/负索引解析为绝对下标；负索引相对当前已读记录数计数。
fn resolve_position(
    field: &str,
    count: usize,
    line: usize,
    token: &str,
) -> Result<usize, ObjError> {
    let raw = field
        .parse::<i64>()
        .map_err(|_| ObjError::new(line, format!("面索引 `{field}` 不是整数")))?;
    if raw == 0 {
        return Err(ObjError::new(line, format!("面索引 `{token}` 不能为 0")));
    }
    let resolved = if raw > 0 {
        // OBJ 正索引从 1 开始，转换为从 0 开始。
        let index = usize::try_from(raw - 1)
            .map_err(|_| ObjError::new(line, format!("面索引 `{token}` 超出范围")))?;
        if index >= count {
            return Err(ObjError::new(
                line,
                format!("面索引 `{token}` 超出当前记录数 {count}"),
            ));
        }
        index
    } else {
        // 负索引相对当前已读记录：-1 是最后一个，-count 是第一个。
        let offset = usize::try_from(raw.unsigned_abs())
            .map_err(|_| ObjError::new(line, format!("面索引 `{token}` 超出范围")))?;
        if offset == 0 || offset > count {
            return Err(ObjError::new(
                line,
                format!("面索引 `{token}` 超出当前记录数 {count}"),
            ));
        }
        count - offset
    };
    Ok(resolved)
}

/// 校验一个平面凸多边形；顶点顺序来自 OBJ，不做重排。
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
        // 第二个面没有 vt，整张网格回退到生成的 UV；法线则来自文件。
        assert_eq!(mesh.uvs.len(), 4);
        assert_eq!(mesh.normals, vec![[0., 0., 1.]; 4]);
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

    #[test]
    fn quad_uvs_and_normals_are_split_per_face() {
        // 内联一个带 vt/vn 的四边形，避免测试依赖任何外部模型文件。
        let source = "\
v -1 -1 0
v 1 -1 0
v 1 1 0
v -1 1 0
vt 0 0
vt 1 0
vt 1 1
vt 0 1
vn 0 0 1
f 1/1/1 2/2/1 3/3/1 4/4/1
";
        let mesh = Mesh::from_obj(source).unwrap();
        assert_eq!(mesh.vertices.len(), 4);
        assert_eq!(mesh.triangles.len(), 2);
        assert_eq!(mesh.normals.len(), 4);
        assert_eq!(mesh.uvs.len(), 4);
        assert_eq!(mesh.uvs[2], [1.0, 1.0]);
        for normal in &mesh.normals {
            assert!((normal.iter().map(|v| v * v).sum::<f64>() - 1.0).abs() < 1e-9);
        }
    }

    #[test]
    fn blender_export_has_complete_uv_and_normals() {
        let mesh = Mesh::from_obj(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../assets/blender_model.obj"
        )))
        .expect("Blender 导出的 OBJ 必须能读取");
        assert!(mesh.vertices.len() > 1000);
        assert!(mesh.triangles.len() > 1000);
        assert_eq!(mesh.normals.len(), mesh.vertices.len());
        assert_eq!(mesh.uvs.len(), mesh.vertices.len());
        assert!(mesh
            .uvs
            .iter()
            .all(|uv| uv[0].is_finite() && uv[1].is_finite()));
        assert!(mesh
            .normals
            .iter()
            .all(|normal| (normal.iter().map(|v| v * v).sum::<f64>() - 1.0).abs() < 1e-3));
    }

    #[test]
    fn sphere_has_unit_normals_and_bounded_uvs() {
        let sphere = Mesh::sphere(16, 8);
        assert_eq!(sphere.vertices.len(), 17 * 9);
        assert_eq!(sphere.triangles.len(), 16 * 8 * 2);
        for (vertex, normal) in sphere.vertices.iter().zip(&sphere.normals) {
            assert!((vertex.iter().map(|v| v * v).sum::<f64>() - 1.0).abs() < 1e-9);
            assert!((normal.iter().map(|v| v * v).sum::<f64>() - 1.0).abs() < 1e-9);
        }
        assert!(sphere
            .uvs
            .iter()
            .all(|uv| (0.0..=1.0).contains(&uv[0]) && (0.0..=1.0).contains(&uv[1])));
    }

    #[test]
    fn generated_normals_cross_uv_seams_with_area_weights() {
        let geometry = "v 0 0 0\nv 2 0 0\nv 0 1 0\nv 0 0 2\n";
        let uv = "vt 0 0\nvt 1 0\nvt 0 1\nvt 1 1\nvt 0.5 0\nvt 0.5 1\n";
        let expected = [0.0, 4.0 / 20.0_f64.sqrt(), 2.0 / 20.0_f64.sqrt()];
        for faces in [
            "f 1/1 2/2 3/3\nf 1/4 4/5 2/6\n",
            "vn 1 0 0\nf 1/1/1 2/2/1 3/3/1\nf 1/4 4/5 2/6\n",
        ] {
            let mesh = Mesh::from_obj(&format!("{geometry}{uv}{faces}")).unwrap();
            let first = mesh.triangles[0][0];
            let second = mesh.triangles[1][0];
            assert_ne!(first, second);
            assert_eq!(mesh.uvs[first], [0.0, 0.0]);
            assert_eq!(mesh.uvs[second], [1.0, 1.0]);
            for index in [first, second, mesh.triangles[0][1], mesh.triangles[1][2]] {
                for (actual, expected) in mesh.normals[index].into_iter().zip(expected) {
                    assert!((actual - expected).abs() < 1e-12);
                }
            }
        }

        let mesh = Mesh::from_obj(&format!("{geometry}f 1 2 3\nf 1 4 2\n")).unwrap();
        for (actual, expected) in mesh.normals[0].into_iter().zip(expected) {
            assert!((actual - expected).abs() < 1e-12);
        }
    }

    #[test]
    fn complete_obj_normals_preserve_hard_edges_at_uv_seams() {
        let mesh = Mesh::from_obj(
            "v 0 0 0\nv 2 0 0\nv 0 1 0\nv 0 0 2\n\
             vt 0 0\nvt 1 1\nvn 0 0 1\nvn 0 1 0\n\
             f 1/1/1 2/1/1 3/1/1\nf 1/2/2 4/2/2 2/2/2\n",
        )
        .unwrap();
        assert_eq!(mesh.normals[mesh.triangles[0][0]], [0.0, 0.0, 1.0]);
        assert_eq!(mesh.normals[mesh.triangles[1][0]], [0.0, 1.0, 0.0]);
    }

    #[test]
    fn cancelling_generated_normals_use_the_existing_fallback() {
        let mesh = Mesh::from_obj("v 0 0 0\nv 1 0 0\nv 0 1 0\nf 1 2 3\nf 1 3 2\n").unwrap();
        assert_eq!(mesh.normals, vec![[0.0, 1.0, 0.0]; 3]);
        assert_eq!(Mesh::from_obj("").unwrap(), Mesh::default());
    }
}
