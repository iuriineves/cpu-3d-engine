use crate::math::vector4::Vec4;

pub struct Triangle {
    pub vertices: [Vec4; 3],
    pub lighting: f32,
}

impl Triangle {
    pub fn new(vertices: [Vec4; 3], lighting: f32) -> Self {
        Self { vertices, lighting }
    }

    pub fn to_poly(&self) -> Vec<Vec4> {
        vec![self.vertices[0], self.vertices[1], self.vertices[2]]
    }
}
