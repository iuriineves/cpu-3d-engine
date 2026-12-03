use crate::{mesh::Mesh, transform::Transform};

pub struct RenderObject {
    pub mesh: Mesh,
    pub transform: Transform,
    pub color: u32,
}

impl RenderObject {
    pub fn new(mesh: Mesh, transform: Transform, color: u32) -> Self {
        Self {
            mesh,
            transform,
            color,
        }
    }
}
