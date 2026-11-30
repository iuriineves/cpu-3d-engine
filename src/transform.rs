use crate::math::{mat4::Mat4, vector3::Vec3};

pub struct Transform {
    pub position: Vec3,
    pub rotation: Vec3,
    pub scale: Vec3,
}

impl Transform {
    pub fn new(position: Vec3, rotation: Vec3, scale: Vec3) -> Self {
        Self {
            position,
            rotation,
            scale,
        }
    }

    pub fn model_matrix(&self) -> Mat4 {
        Mat4::translation(self.position)
            * Mat4::rotation_z(self.rotation.z)
            * Mat4::rotation_y(self.rotation.y)
            * Mat4::rotation_x(self.rotation.x)
            * Mat4::scaling(self.scale)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::{mat4::Mat4, vector3::Vec3, vector4::Vec4};

    const EPSILON: f32 = 1e-5;

    fn assert_vec4_eq(actual: Vec4, expected: Vec4) {
        assert!((actual.x - expected.x).abs() < EPSILON);
        assert!((actual.y - expected.y).abs() < EPSILON);
        assert!((actual.z - expected.z).abs() < EPSILON);
        assert!((actual.w - expected.w).abs() < EPSILON);
    }

    #[test]
    fn model_matrix_translation() {
        let transform = Transform {
            position: Vec3::new(5.0, -2.0, 3.0),
            rotation: Vec3::ZERO,
            scale: Vec3::UNIT,
        };

        let result = transform.model_matrix() * Vec4::new(1.0, 2.0, 3.0, 1.0);

        assert_vec4_eq(result, Vec4::new(6.0, 0.0, 6.0, 1.0));
    }

    #[test]
    fn model_matrix_scaling() {
        let transform = Transform {
            position: Vec3::ZERO,
            rotation: Vec3::ZERO,
            scale: Vec3::new(2.0, 3.0, 4.0),
        };

        let result = transform.model_matrix() * Vec4::new(1.0, 2.0, 3.0, 1.0);

        assert_vec4_eq(result, Vec4::new(2.0, 6.0, 12.0, 1.0));
    }

    #[test]
    fn model_matrix_rotation_x() {
        let transform = Transform {
            position: Vec3::ZERO,
            rotation: Vec3::new(std::f32::consts::FRAC_PI_2, 0.0, 0.0),
            scale: Vec3::UNIT,
        };

        let result = transform.model_matrix() * Vec4::new(0.0, 1.0, 0.0, 1.0);

        assert_vec4_eq(result, Vec4::new(0.0, 0.0, 1.0, 1.0));
    }

    #[test]
    fn model_matrix_rotation_y() {
        let transform = Transform {
            position: Vec3::ZERO,
            rotation: Vec3::new(0.0, std::f32::consts::FRAC_PI_2, 0.0),
            scale: Vec3::UNIT,
        };

        let result = transform.model_matrix() * Vec4::new(0.0, 0.0, 1.0, 1.0);

        assert_vec4_eq(result, Vec4::new(1.0, 0.0, 0.0, 1.0));
    }

    #[test]
    fn model_matrix_rotation_z() {
        let transform = Transform {
            position: Vec3::ZERO,
            rotation: Vec3::new(0.0, 0.0, std::f32::consts::FRAC_PI_2),
            scale: Vec3::UNIT,
        };

        let result = transform.model_matrix() * Vec4::new(1.0, 0.0, 0.0, 1.0);

        assert_vec4_eq(result, Vec4::new(0.0, 1.0, 0.0, 1.0));
    }

    #[test]
    fn model_matrix_composition() {
        let transform = Transform {
            position: Vec3::new(10.0, 0.0, 0.0),
            rotation: Vec3::ZERO,
            scale: Vec3::new(2.0, 2.0, 2.0),
        };

        let result = transform.model_matrix() * Vec4::new(1.0, 1.0, 1.0, 1.0);

        // Scale first, then translate.
        assert_vec4_eq(result, Vec4::new(12.0, 2.0, 2.0, 1.0));
    }
}
