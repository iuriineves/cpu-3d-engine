use crate::{color::Color, mesh::Mesh, transform::Transform};

pub struct RenderObject {
    pub mesh: Mesh,
    pub transform: Transform,
    pub color: Color,
}

impl RenderObject {
    pub fn new(mesh: Mesh, transform: Transform, color: Color) -> Self {
        Self {
            mesh,
            transform,
            color,
        }
    }
}
