//! 外部 PNG 纹理：解码、UV 环绕与双线性采样。
//!
//! Blender 导出的贴图是 sRGB 8 位 PNG；这里只解码像素，不做色彩空间转换，
//! 让贴图颜色与程序里现有的程序化纹理保持同一套线性颜色约定。

use png::{ColorType, Transformations};
use std::io::Cursor;

/// 解码后的 RGB 纹理，`pixels` 按行优先存储。
#[derive(Clone, Debug, PartialEq)]
pub struct TextureImage {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<[f64; 3]>,
}

impl TextureImage {
    /// 解码 8 位灰度、RGB 或 RGBA PNG；透明通道会被忽略。
    pub fn from_png(bytes: &[u8]) -> Result<Self, String> {
        let mut decoder = png::Decoder::new(Cursor::new(bytes));
        decoder.set_transformations(Transformations::normalize_to_color8());
        let mut reader = decoder.read_info().map_err(|error| error.to_string())?;
        let mut buffer = vec![0; reader.output_buffer_size()];
        let info = reader
            .next_frame(&mut buffer)
            .map_err(|error| error.to_string())?;
        let data = &buffer[..info.buffer_size()];
        let channels = match info.color_type {
            ColorType::Grayscale => 1,
            ColorType::GrayscaleAlpha => 2,
            ColorType::Rgb => 3,
            ColorType::Rgba => 4,
            ColorType::Indexed => return Err("PNG 调色板未被展开".to_string()),
        };
        let pixel_count = info.width as usize * info.height as usize;
        if data.len() < pixel_count * channels {
            return Err("PNG 像素数据长度不足".to_string());
        }
        let sample = |offset: usize| f64::from(data[offset]) / 255.0;
        let pixels = (0..pixel_count)
            .map(|index| {
                let offset = index * channels;
                match channels {
                    1 => {
                        let value = sample(offset);
                        [value, value, value]
                    }
                    2 => {
                        let value = sample(offset);
                        [value, value, value]
                    }
                    3 => [sample(offset), sample(offset + 1), sample(offset + 2)],
                    _ => [sample(offset), sample(offset + 1), sample(offset + 2)],
                }
            })
            .collect();
        Ok(Self {
            width: info.width as usize,
            height: info.height as usize,
            pixels,
        })
    }

    /// 以重复方式按 UV 采样；v 轴翻转以匹配 OBJ 从下到上的纹理坐标。
    /// 纹理处理分两类：程序化纹理和 PNG 贴图。程序化部分在 shade 里：颜色纹理就是按 8×8 网格的 uv 格子奇偶取两种颜色；几何纹理用正弦高度场求两个方向偏导，得到斜率后沿切线和副切线扰动法线；环境纹理先求视线关于法线的反射方向，用该方向查程序化天空和太阳亮斑。PNG 贴图由 TextureImage::from_png 解码，sample 用 rem_euclid 重复寻址，v 轴翻转后对四个相邻像素做双线性插值。PBR 分支还会采样粗糙度、金属度、自发光和 AO 贴图，法线贴图用三角形坐标和 UV 导数构造切线基，把切线空间法线转回世界空间。
    pub fn sample(&self, uv: [f64; 2]) -> [f64; 3] {
        if self.width == 0 || self.height == 0 || self.pixels.is_empty() {
            return [0.; 3];
        }
        let u = uv[0].rem_euclid(1.0);
        let v = (1.0 - uv[1]).rem_euclid(1.0);
        let x = u * self.width as f64 - 0.5;
        let y = v * self.height as f64 - 0.5;
        let x0 = x.floor() as i64;
        let y0 = y.floor() as i64;
        let tx = x - x0 as f64;
        let ty = y - y0 as f64;
        let fetch = |x: i64, y: i64| {
            let column = x.rem_euclid(self.width as i64) as usize;
            let row = y.rem_euclid(self.height as i64) as usize;
            self.pixels[row * self.width + column]
        };
        let top = mix(fetch(x0, y0), fetch(x0 + 1, y0), tx);
        let bottom = mix(fetch(x0, y0 + 1), fetch(x0 + 1, y0 + 1), tx);
        mix(top, bottom, ty)
    }
}

/// 双线性采样的逐通道线性插值。
fn mix(a: [f64; 3], b: [f64; 3], t: f64) -> [f64; 3] {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_blender_roughness_and_metallic_decode() {
        for bytes in [
            include_bytes!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../assets/blender_model_roughness.png"
            ))
            .as_slice(),
            include_bytes!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../assets/blender_model_metallic.png"
            ))
            .as_slice(),
            include_bytes!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../assets/blender_model_emissive.png"
            ))
            .as_slice(),
        ] {
            let image = TextureImage::from_png(bytes).expect("PBR 灰度 PNG 必须可解码");
            assert_eq!((image.width, image.height), (512, 512));
            assert!(image.pixels.iter().any(|pixel| *pixel != image.pixels[0]));
        }
    }

    #[test]
    fn embedded_blender_ao_decodes() {
        let image = TextureImage::from_png(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../assets/blender_model_ao.png"
        )))
        .expect("嵌入的 Blender AO PNG 必须可解码");
        assert_eq!((image.width, image.height), (512, 512));
        assert!(image.pixels.iter().any(|pixel| *pixel != image.pixels[0]));
    }

    #[test]
    fn embedded_blender_normal_map_decodes() {
        let image = TextureImage::from_png(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../assets/blender_model_normal.png"
        )))
        .expect("嵌入的 Blender 法线 PNG 必须可解码");
        assert_eq!((image.width, image.height), (512, 512));
        assert!(image.pixels.iter().any(|pixel| *pixel != image.pixels[0]));
    }

    #[test]
    fn embedded_blender_texture_decodes_and_wraps() {
        let image = TextureImage::from_png(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../assets/blender_model_texture.png"
        )))
        .expect("嵌入的 Blender PNG 必须可解码");
        assert_eq!((image.width, image.height), (512, 512));
        assert!(image.pixels.iter().any(|pixel| *pixel != image.pixels[0]));
        assert_eq!(image.sample([0.12, 0.34]), image.sample([1.12, 0.34]));
        assert_eq!(image.sample([0.12, 0.34]), image.sample([0.12, -0.66]));
    }
}
