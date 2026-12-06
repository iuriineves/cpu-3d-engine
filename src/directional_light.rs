use crate::{color::Color, math::vector3::Vec3};

pub struct DirectionalLight {
    pub direction: Vec3,
    pub intensity: f32,
    pub color: Color,
}

impl DirectionalLight {
    pub fn new(direction: Vec3, intensity: f32, color: Color) -> Self {
        Self {
            direction: direction.normalized(),
            intensity,
            color,
        }
    }

    pub fn compute(&self, face_normal: Vec3) -> f32 {
        (-self.direction.dot(face_normal.normalized()) * self.intensity).clamp(0.1, 1.0)
    }
}
