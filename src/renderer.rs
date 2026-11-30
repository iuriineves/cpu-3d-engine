use crate::{
    camera::Camera,
    framebuffer::{self, FrameBuffer},
    math::{mat4::Mat4, vector2::Vec2, vector3::Vec3, vector4::Vec4},
    mesh::Mesh,
    transform::Transform,
};

pub struct Renderer<'a> {
    pub framebuffer: &'a mut FrameBuffer,
}

impl<'a> Renderer<'a> {
    pub fn new(framebuffer: &'a mut FrameBuffer) -> Self {
        Self { framebuffer }
    }

    pub fn render_mesh(
        &mut self,
        mesh: &Mesh,
        camera: &Camera,
        transform: &Transform,
        projection: &Mat4,
        color: u32,
        wireframe: bool,
    ) {
        let model = transform.model_matrix();
        let view = camera.view_matrix();

        let mvp = *projection * view * model;

        let transformed_vertices: Vec<Vec3> = mesh
            .vertices
            .iter()
            .filter_map(|vertex| (mvp * Vec4::new(vertex.x, vertex.y, vertex.z, 1.0)).ndc())
            .map(|ndc| ndc.to_screen(self.framebuffer.width, self.framebuffer.height))
            .collect();

        for tri in &mesh.indices {
            if wireframe {
                self.framebuffer.draw_triangle(
                    transformed_vertices[tri[0]],
                    transformed_vertices[tri[1]],
                    transformed_vertices[tri[2]],
                    color,
                );
            } else {
                self.framebuffer.draw_filled_triangle(
                    transformed_vertices[tri[0]],
                    transformed_vertices[tri[1]],
                    transformed_vertices[tri[2]],
                    color,
                );
            }
        }
    }
}
