use crate::math::mat4::Mat4;
use crate::math::vector3::Vec3;

pub struct Camera {
    pub position: Vec3,
    pub direction: Vec3,
    pub up: Vec3,
}

impl Camera {
    pub fn new(position: Vec3, direction: Vec3, up: Vec3) -> Self {
        Self {
            position,
            direction,
            up,
        }
    }
    // world space -> camera space
    pub fn view_matrix(&self) -> Mat4 {
        let forward = self.direction.normalized();
        let right = forward.cross(self.up).normalized();
        let up = right.cross(forward);

        Mat4::new([
            [right.x, right.y, right.z, -right.dot(self.position)],
            [up.x, up.y, up.z, -up.dot(self.position)],
            [
                -forward.x,
                -forward.y,
                -forward.z,
                forward.dot(self.position),
            ],
            [0.0, 0.0, 0.0, 1.0],
        ])
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        camera::Camera,
        math::{vector3::Vec3, vector4::Vec4},
    };

    #[test]
    fn view_matrix_at_origin_and_default_orientation() {
        let cam = Camera::new(
            Vec3::ZERO,
            Vec3::new(0.0, 0.0, -1.0),
            Vec3::new(0.0, 1.0, 0.0),
        );

        let point = Vec4::new(2.0, 3.0, -5.0, 1.0);

        let expected = Vec4::new(2.0, 3.0, -5.0, 1.0);

        assert_eq!(cam.view_matrix() * point, expected);
    }

    #[test]
    fn view_matrix_translated_camera_default_orientation() {
        let cam = Camera::new(
            Vec3::new(0.0, 0.0, 5.0),
            Vec3::new(0.0, 0.0, -1.0),
            Vec3::new(0.0, 1.0, 0.0),
        );

        let point = Vec4::new(2.0, 3.0, 1.0, 1.0);

        let expected = Vec4::new(2.0, 3.0, -4.0, 1.0);

        assert_eq!(cam.view_matrix() * point, expected);
    }

    #[test]
    fn view_matrix_at_origin_rotated() {
        let cam = Camera::new(
            Vec3::ZERO,
            Vec3::new(-1.0, 0.0, -1.0).normalized(),
            Vec3::new(0.0, 1.0, 0.0),
        );

        let point = Vec4::new(3.0, 0.0, 0.0, 1.0);

        let expected = Vec4::new(2.1213205, 0.0, 2.1213205, 1.0);

        assert_eq!(cam.view_matrix() * point, expected);
    }
}
