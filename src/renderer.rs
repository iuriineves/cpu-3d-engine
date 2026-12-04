use std::vec;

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

    fn clip_line(a: Vec4, a_eval: f32, b: Vec4, b_eval: f32) -> Vec<Vec4> {
        let mut vertices = Vec::new();

        if a_eval >= 0.0 && b_eval >= 0.0 {
            //case inside-inside
            vertices.push(b);
        } else if a_eval >= 0.0 && b_eval < 0.0 {
            // case inside-outside
            let t_ab = a_eval / (a_eval - b_eval);
            let p_ab = a + (b - a) * t_ab;

            vertices.push(p_ab);
        } else if a_eval < 0.0 && b_eval >= 0.0 {
            //case outside-inside
            let t_ab = a_eval / (a_eval - b_eval);
            let p_ab = a + (b - a) * t_ab;

            vertices.push(p_ab);
            vertices.push(b);
        }

        vertices
    }

    fn clip_polygon(polygon: &Vec<Vec4>, plane: &Plane) -> Vec<Vec4> {
        let mut clipped_polygon = Vec::new();
        for i in 0..polygon.len() {
            let a = polygon[i];
            let b = polygon[(i + 1) % polygon.len()];
            let a_eval = plane.evaluate(a);
            let b_eval = plane.evaluate(b);
            clipped_polygon.extend(Renderer::clip_line(a, a_eval, b, b_eval));
        }
        clipped_polygon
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

        for t in &mesh.indices {
            let mut poly: Vec<Vec4> = Vec::new();
            poly.push(transformed_vertices[t[0]]);
            poly.push(transformed_vertices[t[1]]);
            poly.push(transformed_vertices[t[2]]);

            for coefficients in frustum_planes_coefficients {
                let plane = Plane::new(coefficients);
                poly = Renderer::clip_polygon(&poly, &plane)
            }
        }

        let projected: Vec<Option<Vec3>> = transformed_vertices
            .iter()
            .map(|transformed| {
                transformed
                    .ndc()
                    .map(|ndc| ndc.to_screen(self.framebuffer.width, self.framebuffer.height))
            })
            .collect();

        for (i, tri) in mesh.indices.iter().enumerate() {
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
                    projected[tri[0]].unwrap(),
                    projected[tri[1]].unwrap(),
                    projected[tri[2]].unwrap(),
                    color,
                );
            } else {
                self.framebuffer.draw_filled_triangle(
                    projected[tri[0]].unwrap(),
                    projected[tri[1]].unwrap(),
                    projected[tri[2]].unwrap(),
                    color,
                );
            }
        }
    }
}
