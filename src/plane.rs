use crate::math::vector4::Vec4;

pub struct Plane {
    coefficients: Vec4,
}

impl Plane {
    pub fn new(coefficients: Vec4) -> Self {
        Self { coefficients }
    }
    pub fn evaluate(&self, point: Vec4) -> f32 {
        self.coefficients.dot(point)
    }
}
