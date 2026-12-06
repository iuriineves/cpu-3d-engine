use std::vec;

use crate::{
    camera::Camera,
    color::Color,
    directional_light::DirectionalLight,
    framebuffer::{self, FrameBuffer},
    math::{mat4::Mat4, vector2::Vec2, vector3::Vec3, vector4::Vec4},
    mesh::Mesh,
    plane::Plane,
    transform::Transform,
    triangle::Triangle,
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

    fn clip_polygon(polygon: Vec<Vec4>, plane: &Plane) -> Vec<Vec4> {
        let mut clipped_polygon = Vec::new();
        if polygon.is_empty() {
            return clipped_polygon;
        }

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
        lights: &Vec<DirectionalLight>,
        transform: &Transform,
        projection: &Mat4,
        color: Color,
        wireframe: bool,
    ) {
        let model = transform.model_matrix();
        let view = camera.view_matrix();

        let mesh_triangles = mesh.to_triangles();

        let mut world_space: Vec<Triangle> = mesh_triangles
            .iter()
            .map(|t| Triangle::new(t.vertices.map(|v| model * v), t.lighting))
            .collect();

        world_space.iter_mut().for_each(|t| {
            let a = t.vertices[0].xyz();
            let b = t.vertices[1].xyz();
            let c = t.vertices[2].xyz();

            let ab = b - a;
            let ac = c - a;

            let normal = ab.cross(ac);

            let mut face_lighting = 0.0;
            for l in lights {
                face_lighting += l.compute(normal);
            }
            t.lighting = face_lighting;
        });

        let camera_space: Vec<Triangle> = world_space
            .iter()
            .map(|t| Triangle::new(t.vertices.map(|v| view * v), t.lighting))
            .collect();

        let front_facing: Vec<&Triangle> = camera_space
            .iter()
            .filter(|t| {
                let a = t.vertices[0].xyz();
                let b = t.vertices[1].xyz();
                let c = t.vertices[2].xyz();

                let ab = b - a;
                let ac = c - a;

                let centroid = (a + b + c) / 3.0;
                let to_camera = -centroid;

                ab.cross(ac).dot(to_camera) >= 0.0
            })
            .collect();

        let clip_space: Vec<Triangle> = front_facing
            .iter()
            .map(|t| Triangle::new(t.vertices.map(|v| *projection * v), t.lighting))
            .collect();

        let frustum_planes_coefficients = [
            Vec4::new(0.0, 0.0, 1.0, 1.0),
            Vec4::new(0.0, 0.0, -1.0, 1.0),
            Vec4::new(0.0, 1.0, 0.0, 1.0),
            Vec4::new(0.0, -1.0, 0.0, 1.0),
            Vec4::new(1.0, 0.0, 0.0, 1.0),
            Vec4::new(-1.0, 0.0, 0.0, 1.0),
        ];

        let mut clipped_triangles: Vec<Triangle> = Vec::new();

        for t in clip_space {
            let mut poly = t.to_poly();

            for coefficients in frustum_planes_coefficients {
                let plane = Plane::new(coefficients);
                poly = Renderer::clip_polygon(poly, &plane);
                if poly.is_empty() {
                    break;
                }
            }
            if poly.len() < 3 {
                continue;
            }
            for tri in 0..poly.len() - 2 {
                clipped_triangles.push(Triangle::new(
                    [poly[0], poly[tri + 1], poly[tri + 2]],
                    t.lighting,
                ));
            }
        }

        // Vec4: x, y, depth, lighting
        let projected: Vec<[Vec4; 3]> = clipped_triangles
            .iter()
            .map(|triangle| {
                triangle.vertices.map(|vertex| {
                    vertex
                        .ndc()
                        .unwrap()
                        .to_screen(self.framebuffer.width, self.framebuffer.height)
                        .extend(triangle.lighting)
                })
            })
            .collect();

        for triangle in projected {
            let [a, b, c] = triangle;

            if wireframe {
                self.framebuffer
                    .draw_triangle(a.xyz(), b.xyz(), c.xyz(), color * a.w);
            } else {
                self.framebuffer
                    .draw_filled_triangle(a.xyz(), b.xyz(), c.xyz(), color * a.w);
            }
        }
    }
}
