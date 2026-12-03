use crate::math::mat4::Mat4;
use crate::math::vector3::Vec3;
use crate::math::vector4::Vec4;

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

    pub fn translate(&mut self, displacement: Vec3) {
        self.position += displacement;
    }

    pub fn move_along(&mut self, direction: Vec3, distance: f32) {
        self.translate(direction * distance);
    }

    pub fn move_forward(&mut self, distance: f32) {
        self.move_along(self.direction, distance);
    }

    pub fn move_right(&mut self, distance: f32) {
        self.move_along(self.direction.cross(self.up).normalized(), distance);
    }

    pub fn move_up(&mut self, distance: f32) {
        self.move_along(self.up, distance);
    }

    pub fn rotate(&mut self, rotation: Vec3) {
        let rotation_matrix = Mat4::rotation_x(rotation.x)
            * Mat4::rotation_y(rotation.y)
            * Mat4::rotation_z(rotation.z);

        self.up = (rotation_matrix * self.up.extend(0.0)).xyz();
        self.direction = (rotation_matrix * self.direction.extend(0.0)).xyz();
    }

    pub fn rotate_yaw(&mut self, angle: f32) {
        self.direction = (Mat4::rotation_y(angle) * self.direction.extend(0.0)).xyz();
        self.up = (Mat4::rotation_y(angle) * self.up.extend(0.0)).xyz();
    }

    pub fn rotate_pitch(&mut self, angle: f32) {
        let right = self.direction.cross(self.up).normalized();
        let rotation = Mat4::rotation_axis(right, angle);

        self.up = (rotation * self.up.extend(0.0)).xyz();
        self.direction = (rotation * self.direction.extend(0.0)).xyz();
    }

    pub fn orbit(&mut self, target: Vec3, distance: f32, yaw: f32, pitch: f32) {
        self.position = target
            + Vec3::new(
                f32::sin(yaw) * f32::cos(pitch),
                f32::sin(pitch),
                f32::cos(yaw) * f32::cos(pitch),
            ) * distance;
        self.direction = (target - self.position).normalized();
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
