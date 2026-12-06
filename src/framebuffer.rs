use crate::{
    color::Color,
    math::{
        vector2::{Vec2, barycentric_coordinates},
        vector3::Vec3,
    },
};

pub struct FrameBuffer {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u32>,
    pub depth: Vec<f32>,
}

impl FrameBuffer {
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            pixels: vec![0; (width * height) as usize],
            depth: vec![1.0; (width * height) as usize],
        }
    }

    pub fn clear(&mut self, color: u32) {
        self.pixels.fill(color);
        self.depth.fill(1.0);
    }

    pub fn set_pixel(&mut self, x: u32, y: u32, color: Color) {
        if x >= self.width || y >= self.height {
            return;
        }
        self.pixels[(y * self.width + x) as usize] = color.to_hex();
    }

    pub fn set_pixel_with_depth(&mut self, pos: Vec2, depth: f32, color: Color) {
        if pos.x < 0.0 || pos.y < 0.0 || pos.x >= self.width as f32 || pos.y >= self.height as f32 {
            return;
        }
        let x = pos.x as u32;
        let y = pos.y as u32;
        let depth_at_pos = self.depth[(y * self.width + x) as usize];

        if depth_at_pos > depth {
            self.set_pixel(x, y, color);
            self.depth[(y * self.width + x) as usize] = depth;
        }
    }

    pub fn draw_line(&mut self, pos0: Vec2, pos1: Vec2, color: Color) {
        let delta = (pos1 - pos0).abs();
        let dx = delta.x as i32;
        let dy = delta.y as i32;

        let sx = if pos0.x < pos1.x { 1 } else { -1 };
        let sy = if pos0.y < pos1.y { 1 } else { -1 };

        let mut x = pos0.x as i32;
        let mut y = pos0.y as i32;

        if dx >= dy {
            let mut err = 2 * dy - dx;
            for _ in 0..=dx {
                self.set_pixel(x as u32, y as u32, color);
                if err >= 0 {
                    y += sy;
                    err -= 2 * dx;
                }
                x += sx;
                err += 2 * dy;
            }
        } else {
            let mut err = 2 * dx - dy;
            for _ in 0..=dy {
                self.set_pixel(x as u32, y as u32, color);
                if err >= 0 {
                    x += sx;
                    err -= 2 * dy;
                }
                y += sy;
                err += 2 * dx;
            }
        }
    }

    pub fn draw_triangle(&mut self, pos0: Vec3, pos1: Vec3, pos2: Vec3, color: Color) {
        self.draw_line(Vec2::new(pos0.x, pos0.y), Vec2::new(pos1.x, pos1.y), color);
        self.draw_line(Vec2::new(pos1.x, pos1.y), Vec2::new(pos2.x, pos2.y), color);
        self.draw_line(Vec2::new(pos2.x, pos2.y), Vec2::new(pos0.x, pos0.y), color);
    }

    pub fn draw_filled_triangle(&mut self, pos0: Vec3, pos1: Vec3, pos2: Vec3, color: Color) {
        let min_x = pos0.x.min(pos1.x).min(pos2.x).floor();
        let max_x = pos0.x.max(pos1.x).max(pos2.x).ceil();

        let min_y = pos0.y.min(pos1.y).min(pos2.y).floor();
        let max_y = pos0.y.max(pos1.y).max(pos2.y).ceil();

        if max_x < 0.0 || min_x >= self.width as f32 || max_y < 0.0 || min_y >= self.height as f32 {
            return;
        }

        let bounding_x = (
            min_x.max(0.0) as u32,
            max_x.min((self.width - 1) as f32) as u32,
        );

        let bounding_y = (
            min_y.max(0.0) as u32,
            max_y.min((self.height - 1) as f32) as u32,
        );

        for y in bounding_y.0..=bounding_y.1 {
            for x in bounding_x.0..=bounding_x.1 {
                let (a, b, g) = barycentric_coordinates(
                    Vec2::new(pos0.x, pos0.y),
                    Vec2::new(pos1.x, pos1.y),
                    Vec2::new(pos2.x, pos2.y),
                    Vec2::new(x as f32, y as f32),
                );
                if a >= 0.0 && b >= 0.0 && g >= 0.0 {
                    let depth = a * pos0.z + b * pos1.z + g * pos2.z;
                    self.set_pixel_with_depth(Vec2::new(x as f32, y as f32), depth, color);
                }
            }
        }
    }

    pub fn pixels(&self) -> &[u32] {
        &self.pixels
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        self.width = width;
        self.height = height;
        self.pixels.resize((width * height) as usize, 0);
        self.depth.resize((width * height) as usize, 1.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn depth_closer_pixel_overwrites() {
        let mut fb = FrameBuffer::new(10, 10);

        fb.set_pixel_with_depth(Vec2::new(5.0, 5.0), 0.2, Color::RED);
        fb.set_pixel_with_depth(Vec2::new(5.0, 5.0), 0.8, Color::GREEN);

        let index = 5 * 10 + 5;
        assert_eq!(fb.pixels[index], 0xFF0000);
        assert_eq!(fb.depth[index], 0.2);
    }

    #[test]
    fn depth_nearer_pixel_replaces_farther_pixel() {
        let mut fb = FrameBuffer::new(10, 10);

        fb.set_pixel_with_depth(Vec2::new(5.0, 5.0), 0.8, Color::GREEN);
        fb.set_pixel_with_depth(Vec2::new(5.0, 5.0), 0.2, Color::RED);

        let index = 5 * 10 + 5;
        assert_eq!(fb.pixels[index], 0xFF0000);
        assert_eq!(fb.depth[index], 0.2);
    }

    #[test]
    fn depth_rejects_out_of_bounds_pixels() {
        let mut fb = FrameBuffer::new(10, 10);

        fb.set_pixel_with_depth(Vec2::new(-1.0, 5.0), 0.2, Color::RED);
        fb.set_pixel_with_depth(Vec2::new(10.0, 5.0), 0.2, Color::RED);

        assert!(fb.pixels.iter().all(|&pixel| pixel == 0));
    }
    #[test]
    fn depth_test_is_independent_of_draw_order() {
        let mut framebuffer = FrameBuffer::new(100, 100);

        let p0 = Vec3::new(10.0, 10.0, 0.5);
        let p1 = Vec3::new(90.0, 10.0, 0.5);
        let p2 = Vec3::new(50.0, 90.0, 0.5);

        let p0_near = Vec3::new(10.0, 10.0, -0.5);
        let p1_near = Vec3::new(90.0, 10.0, -0.5);
        let p2_near = Vec3::new(50.0, 90.0, -0.5);

        // Far first, near second.
        framebuffer.draw_filled_triangle(p0, p1, p2, Color::RED);
        framebuffer.draw_filled_triangle(p0_near, p1_near, p2_near, Color::GREEN);

        assert_eq!(framebuffer.pixels[50 * 100 + 50], Color::GREEN.to_hex());

        framebuffer.clear(0x000000);

        // Near first, far second.
        framebuffer.draw_filled_triangle(p0_near, p1_near, p2_near, Color::GREEN);
        framebuffer.draw_filled_triangle(p0, p1, p2, Color::RED);

        assert_eq!(framebuffer.pixels[50 * 100 + 50], Color::GREEN.to_hex());
    }
}
