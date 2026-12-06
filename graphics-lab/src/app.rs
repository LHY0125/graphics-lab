//! 应用状态与交互：页面分派、变换参数与键盘映射。

use crate::canvas::Canvas;
use crate::geom2d::Mat3;
use crate::mesh::Mesh;
use crate::pages;
use crate::pipeline::Rasterizer;
use minifb::{Key, KeyRepeat, Window};
use std::path::Path;

pub(crate) const WIDTH: usize = 960;
pub(crate) const HEIGHT: usize = 640;

/// 一点、两点、三点透视与正交投影。
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Projection {
    OnePoint,
    TwoPoint,
    ThreePoint,
    Orthographic,
}

pub(crate) struct App {
    pub(crate) canvas: Canvas,
    pub(crate) rasterizer: Rasterizer,
    pub(crate) cube: Mesh,
    pub(crate) mode: usize,
    pub(crate) projection: Projection,
    pub(crate) cull: bool,
    pub(crate) depth: bool,
    pub(crate) reverse: bool,
    // 二维变换：旋转角、变换中心、平移、缩放、错切与镜像。
    pub(crate) angle: f64,
    pub(crate) pivot: [f64; 2],
    pub(crate) shift: [f64; 2],
    pub(crate) scale: [f64; 2],
    pub(crate) shear: f64,
    pub(crate) reflect2: bool,
    pub(crate) clip_test: bool,
    // 三维变换：三轴旋转角、平移、任意中心、缩放、镜像与错切。
    pub(crate) rotation3: [f64; 3],
    pub(crate) translation3: [f64; 3],
    pub(crate) pivot3: [f64; 3],
    pub(crate) scale3: f64,
    pub(crate) reflect3: bool,
    pub(crate) shear3: f64,
}

impl App {
    pub(crate) fn new() -> Self {
        Self {
            canvas: Canvas::new(WIDTH, HEIGHT),
            rasterizer: Rasterizer::new(670, 484),
            cube: Mesh::from_obj(include_str!("../assets/cube.obj"))
                .expect("嵌入的立方体 OBJ 必须有效")
                .normalized(),
            mode: 0,
            projection: Projection::OnePoint,
            cull: false,
            depth: true,
            reverse: false,
            angle: 0.48,
            pivot: [210., 240.],
            shift: [0., 0.],
            scale: [1., 1.],
            shear: 0.24,
            reflect2: false,
            clip_test: false,
            rotation3: [0.; 3],
            translation3: [0.; 3],
            pivot3: [0.; 3],
            scale3: 1.,
            reflect3: false,
            shear3: 0.,
        }
    }

    pub(crate) fn render(&mut self) {
        pages::draw(self);
    }

    /// 二维复合变换：先缩放/镜像/错切/旋转，再绕任意中心应用，最后平移。
    pub(crate) fn transform_2d(&self) -> Mat3 {
        let operation = Mat3::rotation(self.angle)
            * Mat3::shear(self.shear, 0.0)
            * if self.reflect2 {
                Mat3::reflect_x()
            } else {
                Mat3::IDENTITY
            }
            * Mat3::scale(self.scale[0], self.scale[1]);
        Mat3::translation(self.shift[0], self.shift[1]) * operation.about(self.pivot)
    }

    pub(crate) fn update(&mut self, window: &Window) {
        let pressed = |key| window.is_key_pressed(key, KeyRepeat::No);
        for (key, mode) in [(Key::F1, 0), (Key::F2, 1), (Key::F3, 2), (Key::F4, 3)] {
            if pressed(key) {
                self.mode = mode;
            }
        }
        if pressed(Key::S) {
            let name = format!("graphics-lab-page{}.ppm", self.mode + 1);
            match self.canvas.save_ppm(Path::new(&name)) {
                Ok(()) => println!("已保存 {name}"),
                Err(error) => eprintln!("无法保存 {name}: {error}"),
            }
        }
        if pressed(Key::T) {
            self.clip_test = !self.clip_test;
        }
        if pressed(Key::C) {
            self.cull = !self.cull;
        }
        if pressed(Key::Z) {
            self.depth = !self.depth;
        }
        if pressed(Key::R) {
            self.reverse = !self.reverse;
        }

        if self.mode == 3 {
            self.update_3d(window);
        } else if self.mode == 1 {
            self.update_2d(window);
        }

        for (key, projection) in [
            (Key::Key1, Projection::OnePoint),
            (Key::Key2, Projection::TwoPoint),
            (Key::Key3, Projection::ThreePoint),
            (Key::Key4, Projection::Orthographic),
        ] {
            if pressed(key) {
                self.projection = projection;
                self.reset_model_pose();
            }
        }
    }

    /// 三维页：Shift+方向键移动变换中心，否则旋转模型。
    fn update_3d(&mut self, window: &Window) {
        let pivot_mode = window.is_key_down(Key::LeftShift) || window.is_key_down(Key::RightShift);
        let arrows = [
            // 键, 中心轴/符号, 旋转轴/符号
            (Key::Left, 0, -1., 1, -1.),
            (Key::Right, 0, 1., 1, 1.),
            (Key::Up, 1, 1., 0, -1.),
            (Key::Down, 1, -1., 0, 1.),
            (Key::J, 2, -1., 2, -1.),
            (Key::L, 2, 1., 2, 1.),
        ];
        for (key, pivot_axis, pivot_sign, rotate_axis, rotate_sign) in arrows {
            if !window.is_key_down(key) {
                continue;
            }
            if pivot_mode {
                self.pivot3[pivot_axis] += 0.01 * pivot_sign;
            } else {
                self.rotation3[rotate_axis] += 0.025 * rotate_sign;
            }
        }
        if window.is_key_down(Key::Q) {
            self.scale3 = (self.scale3 - 0.01).max(0.25);
        }
        if window.is_key_down(Key::E) {
            self.scale3 = (self.scale3 + 0.01).min(2.5);
        }
        for (key, axis, sign) in [
            (Key::I, 1, 1.),
            (Key::K, 1, -1.),
            (Key::H, 0, -1.),
            (Key::Semicolon, 0, 1.),
            (Key::N, 2, 1.),
            (Key::B, 2, -1.),
        ] {
            if window.is_key_down(key) {
                self.translation3[axis] += 0.01 * sign;
            }
        }
        if window.is_key_pressed(Key::M, KeyRepeat::No) {
            self.reflect3 = !self.reflect3;
        }
        if window.is_key_down(Key::PageUp) {
            self.shear3 = (self.shear3 + 0.002).min(0.8);
        }
        if window.is_key_down(Key::PageDown) {
            self.shear3 = (self.shear3 - 0.002).max(-0.8);
        }
    }

    /// 二维页：方向键旋转/移动中心，IJKL 平移，QE/UO 缩放。
    fn update_2d(&mut self, window: &Window) {
        if window.is_key_down(Key::Left) {
            self.angle -= 0.03;
        }
        if window.is_key_down(Key::Right) {
            self.angle += 0.03;
        }
        if window.is_key_down(Key::Up) {
            self.pivot[1] -= 1.;
        }
        if window.is_key_down(Key::Down) {
            self.pivot[1] += 1.;
        }
        if window.is_key_down(Key::A) {
            self.pivot[0] -= 1.;
        }
        if window.is_key_down(Key::D) {
            self.pivot[0] += 1.;
        }
        for (key, axis, sign) in [
            (Key::I, 1, -1.),
            (Key::K, 1, 1.),
            (Key::J, 0, -1.),
            (Key::L, 0, 1.),
        ] {
            if window.is_key_down(key) {
                self.shift[axis] += sign;
            }
        }
        if window.is_key_down(Key::Q) {
            self.scale[0] = (self.scale[0] - 0.01).max(0.2);
        }
        if window.is_key_down(Key::E) {
            self.scale[0] = (self.scale[0] + 0.01).min(3.);
        }
        if window.is_key_down(Key::U) {
            self.scale[1] = (self.scale[1] - 0.01).max(0.2);
        }
        if window.is_key_down(Key::O) {
            self.scale[1] = (self.scale[1] + 0.01).min(3.);
        }
        if window.is_key_pressed(Key::M, KeyRepeat::No) {
            self.reflect2 = !self.reflect2;
        }
        if window.is_key_down(Key::PageUp) {
            self.shear = (self.shear + 0.01).min(1.);
        }
        if window.is_key_down(Key::PageDown) {
            self.shear = (self.shear - 0.01).max(-1.);
        }
    }

    fn reset_model_pose(&mut self) {
        self.rotation3 = [0.; 3];
        self.translation3 = [0.; 3];
        self.pivot3 = [0.; 3];
        self.scale3 = 1.;
        self.reflect3 = false;
        self.shear3 = 0.;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_demonstration_page_renders_a_nonblank_image() {
        let mut app = App::new();
        for mode in 0..4 {
            app.mode = mode;
            app.render();
            assert!(app.canvas.pixels.iter().any(|&p| p != pages::COLOR_BG));
        }
    }

    #[test]
    fn arbitrary_pivot_stays_fixed_before_requested_translation() {
        let mut app = App::new();
        app.angle = 1.1;
        app.scale = [1.8, 0.7];
        app.shear = -0.4;
        app.reflect2 = true;
        app.shift = [13., -9.];
        let pivot = app.pivot;
        let result = app.transform_2d().apply(pivot);
        assert!((result[0] - (pivot[0] + 13.)).abs() < 1e-9);
        assert!((result[1] - (pivot[1] - 9.)).abs() < 1e-9);
    }

    #[test]
    fn four_projections_produce_distinct_images() {
        let mut app = App::new();
        app.mode = 3;
        let mut images = Vec::new();
        for projection in [
            Projection::OnePoint,
            Projection::TwoPoint,
            Projection::ThreePoint,
            Projection::Orthographic,
        ] {
            app.projection = projection;
            app.reset_model_pose();
            app.render();
            images.push(app.canvas.pixels.clone());
        }
        for (i, left) in images.iter().enumerate() {
            for (j, right) in images.iter().enumerate().skip(i + 1) {
                assert_ne!(left, right, "投影 {i} 与 {j} 结果相同");
            }
        }
    }
}
