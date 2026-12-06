use crate::{math::vector3::Vec3, triangle::Triangle};

pub struct Mesh {
    pub vertices: Vec<Vec3>,
    pub indices: Vec<[usize; 3]>,
}

impl Mesh {
    pub fn new(vertices: Vec<Vec3>, indices: Vec<[usize; 3]>) -> Self {
        Self { vertices, indices }
    }

    pub fn is_valid(&self) -> bool {
        self.indices
            .iter()
            .all(|triangle| triangle.iter().all(|&index| index < self.vertices.len()))
    }

    pub fn to_triangles(&self) -> Vec<Triangle> {
        self.indices
            .iter()
            .map(|i| {
                Triangle::new(
                    [
                        self.vertices[i[0]].extend(1.0),
                        self.vertices[i[1]].extend(1.0),
                        self.vertices[i[2]].extend(1.0),
                    ],
                    0.0,
                )
            })
            .collect()
    }

    pub fn cube() -> Self {
        let vertices = vec![
            Vec3::new(-1.0, -1.0, -1.0), // 0
            Vec3::new(1.0, -1.0, -1.0),  // 1
            Vec3::new(1.0, 1.0, -1.0),   // 2
            Vec3::new(-1.0, 1.0, -1.0),  // 3
            Vec3::new(-1.0, -1.0, 1.0),  // 4
            Vec3::new(1.0, -1.0, 1.0),   // 5
            Vec3::new(1.0, 1.0, 1.0),    // 6
            Vec3::new(-1.0, 1.0, 1.0),   // 7
        ];

        let indices = vec![
            // Back (-Z)
            [0, 2, 1],
            [0, 3, 2],
            // Front (+Z)
            [4, 5, 6],
            [4, 6, 7],
            // Top (+Y)
            [3, 7, 6],
            [3, 6, 2],
            // Bottom (-Y)
            [0, 1, 5],
            [0, 5, 4],
            // Right (+X)
            [1, 2, 6],
            [1, 6, 5],
            // Left (-X)
            [0, 4, 7],
            [0, 7, 3],
        ];

        Self { vertices, indices }
    }
}
