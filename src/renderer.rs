use crate::{
    camera::Camera,
    framebuffer::{self, FrameBuffer},
    math::{mat4::Mat4, vector2::Vec2, vector3::Vec3, vector4::Vec4},
    mesh::Mesh,
    plane::Plane,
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

        let mv = view * model;

        let vertices_camera_space: Vec<Vec4> = mesh
            .vertices
            .iter()
            .map(|vertex| mv * Vec4::new(vertex.x, vertex.y, vertex.z, 1.0))
            .collect();

        let transformed_vertices: Vec<Vec4> = vertices_camera_space
            .iter()
            .map(|vertex| *projection * *vertex)
            .collect();

        let frustum_planes_coefficients = [
            Vec4::new(0.0, 0.0, 1.0, 1.0),
            Vec4::new(0.0, 0.0, -1.0, 1.0),
            Vec4::new(0.0, 1.0, 0.0, 1.0),
            Vec4::new(0.0, -1.0, 0.0, 1.0),
            Vec4::new(1.0, 0.0, 0.0, 1.0),
            Vec4::new(-1.0, 0.0, 0.0, 1.0),
        ];

        let mut draw_triangle = vec![true; mesh.indices.len()];
        for coefficients in frustum_planes_coefficients {
            let plane = Plane::new(coefficients);
            for (i, t) in mesh.indices.iter().enumerate() {
                let a = transformed_vertices[t[0]];
                let b = transformed_vertices[t[1]];
                let c = transformed_vertices[t[2]];
                if plane.evaluate(a) < 0.0 && plane.evaluate(b) < 0.0 && plane.evaluate(c) < 0.0 {
                    draw_triangle[i] = false;
                }
            }
        }

        let projected: Vec<Vec3> = transformed_vertices
            .iter()
            .filter_map(|transformed| transformed.ndc())
            .map(|ndc| ndc.to_screen(self.framebuffer.width, self.framebuffer.height))
            .collect();

        for (i, tri) in mesh.indices.iter().enumerate() {
            if !draw_triangle[i] {
                continue;
            }

            let a = Vec3::new(
                vertices_camera_space[tri[0]].x,
                vertices_camera_space[tri[0]].y,
                vertices_camera_space[tri[0]].z,
            );

            let b = Vec3::new(
                vertices_camera_space[tri[1]].x,
                vertices_camera_space[tri[1]].y,
                vertices_camera_space[tri[1]].z,
            );

            let c = Vec3::new(
                vertices_camera_space[tri[2]].x,
                vertices_camera_space[tri[2]].y,
                vertices_camera_space[tri[2]].z,
            );

            let ab = b - a;
            let ac = c - a;

            let centroid = (a + b + c) / Vec3::new(3.0, 3.0, 3.0);
            let to_camera = -centroid;

            if ab.cross(ac).dot(to_camera) < 0.0 {
                continue;
            }

            if wireframe {
                self.framebuffer.draw_triangle(
                    projected[tri[0]],
                    projected[tri[1]],
                    projected[tri[2]],
                    color,
                );
            } else {
                self.framebuffer.draw_filled_triangle(
                    projected[tri[0]],
                    projected[tri[1]],
                    projected[tri[2]],
                    color,
                );
            }
        }
    }
}
