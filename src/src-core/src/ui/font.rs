//! 中文位图字体：Noto Sans SC 栅格化后嵌入，避免运行时依赖系统字体。
//!
//! 正文 16px、标题 24px，均带 alpha 抗锯齿。字形数据由
//! `assets/make_font.py` 从 `src/src-core/src/ui/pages.rs` 的界面字符串生成，
//! 字体许可为 SIL OFL 1.1。

use crate::render::canvas::Canvas;
use crate::ui::font_data;

struct Font {
    chars: &'static str,
    advances: &'static [u8],
    glyphs: &'static [u8],
    cell_w: usize,
    cell_h: usize,
}

static BODY: Font = Font {
    chars: font_data::BODY_CHARS,
    advances: font_data::BODY_ADVANCES,
    glyphs: font_data::BODY_GLYPHS,
    cell_w: font_data::BODY_CELL_W,
    cell_h: font_data::BODY_CELL_H,
};

static TITLE: Font = Font {
    chars: font_data::TITLE_CHARS,
    advances: font_data::TITLE_ADVANCES,
    glyphs: font_data::TITLE_GLYPHS,
    cell_w: font_data::TITLE_CELL_W,
    cell_h: font_data::TITLE_CELL_H,
};

/// 在逻辑坐标 `(x, y)` 处绘制文本；`size >= 2` 使用标题字号。
pub fn draw(canvas: &mut Canvas, x: i32, y: i32, text: &str, size: usize, color: u32) {
    let font = if size >= 2 { &TITLE } else { &BODY };
    let (mut pen_x, top) = canvas.physical_point(x, y);
    for character in text.chars() {
        let Some(index) = font
            .chars
            .chars()
            .position(|candidate| candidate == character)
        else {
            pen_x += (font.cell_w / 2) as i32;
            continue;
        };
        let advance = font.advances[index] as i32;
        let offset = index * font.cell_w * font.cell_h;
        for row in 0..font.cell_h {
            for column in 0..font.cell_w {
                let alpha = font.glyphs[offset + row * font.cell_w + column];
                if alpha != 0 {
                    canvas.blend(pen_x + column as i32, top + row as i32, color, alpha);
                }
            }
        }
        pen_x += advance;
    }
}
