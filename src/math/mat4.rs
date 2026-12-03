use std::ops::Mul;

use crate::math::{vector3::Vec3, vector4::Vec4};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mat4 {
    data: [[f32; 4]; 4],
}

impl Mat4 {
    pub const IDENTITY: Self = Self {
        data: [
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ],
    };

    pub const ZERO: Self = Self {
        data: [
            [0.0, 0.0, 0.0, 0.0],
            [0.0, 0.0, 0.0, 0.0],
            [0.0, 0.0, 0.0, 0.0],
            [0.0, 0.0, 0.0, 0.0],
        ],
    };

    pub fn new(data: [[f32; 4]; 4]) -> Self {
        Self { data }
    }

    pub fn translation(offset: Vec3) -> Self {
        Self {
            data: [
                [1.0, 0.0, 0.0, offset.x],
                [0.0, 1.0, 0.0, offset.y],
                [0.0, 0.0, 1.0, offset.z],
                [0.0, 0.0, 0.0, 1.0],
            ],
        }
    }

    pub fn scaling(scale: Vec3) -> Self {
        Self {
            data: [
                [scale.x, 0.0, 0.0, 0.0],
                [0.0, scale.y, 0.0, 0.0],
                [0.0, 0.0, scale.z, 0.0],
                [0.0, 0.0, 0.0, 1.0],
            ],
        }
    }

    pub fn rotation_x(angle: f32) -> Self {
        Self {
            data: [
                [1.0, 0.0, 0.0, 0.0],
                [0.0, f32::cos(angle), -f32::sin(angle), 0.0],
                [0.0, f32::sin(angle), f32::cos(angle), 0.0],
                [0.0, 0.0, 0.0, 1.0],
            ],
        }
    }

    pub fn rotation_y(angle: f32) -> Self {
        Self {
            data: [
                [f32::cos(angle), 0.0, f32::sin(angle), 0.0],
                [0.0, 1.0, 0.0, 0.0],
                [-f32::sin(angle), 0.0, f32::cos(angle), 0.0],
                [0.0, 0.0, 0.0, 1.0],
            ],
        }
    }

    pub fn rotation_z(angle: f32) -> Self {
        Self {
            data: [
                [f32::cos(angle), -f32::sin(angle), 0.0, 0.0],
                [f32::sin(angle), f32::cos(angle), 0.0, 0.0],
                [0.0, 0.0, 1.0, 0.0],
                [0.0, 0.0, 0.0, 1.0],
            ],
        }
    }

    pub fn rotation_axis(axis: Vec3, angle: f32) -> Self {
        let axis = axis.normalized();

        let (x, y, z) = (axis.x, axis.y, axis.z);

        let cos = angle.cos();
        let sin = angle.sin();
        let t = 1.0 - cos;

        Self {
            data: [
                [
                    cos + x * x * t,
                    x * y * t - z * sin,
                    x * z * t + y * sin,
                    0.0,
                ],
                [
                    x * y * t + z * sin,
                    cos + y * y * t,
                    y * z * t - x * sin,
                    0.0,
                ],
                [
                    x * z * t - y * sin,
                    y * z * t + x * sin,
                    cos + z * z * t,
                    0.0,
                ],
                [0.0, 0.0, 0.0, 1.0],
            ],
        }
    }

    pub fn perspective(fov: f32, aspect: f32, near: f32, far: f32) -> Self {
        Self {
            data: [
                [1.0 / (aspect * f32::tan(fov / 2.0)), 0.0, 0.0, 0.0],
                [0.0, 1.0 / f32::tan(fov / 2.0), 0.0, 0.0],
                [
                    0.0,
                    0.0,
                    -(far + near) / (far - near),
                    -(2.0 * far * near) / (far - near),
                ],
                [0.0, 0.0, -1.0, 0.0],
            ],
        }
    }
}

impl Mul for Mat4 {
    type Output = Self;

    fn mul(self, other: Self) -> Self::Output {
        let mut result = Mat4::ZERO;
        for i in 0..4 {
            for j in 0..4 {
                for k in 0..4 {
                    result.data[i][j] += self.data[i][k] * other.data[k][j];
                }
            }
        }
        result
    }
}

impl Mul<Vec4> for Mat4 {
    type Output = Vec4;

    fn mul(self, vec: Vec4) -> Self::Output {
        let mut result = Vec4::ZERO;
        result.x = self.data[0][0] * vec.x
            + self.data[0][1] * vec.y
            + self.data[0][2] * vec.z
            + self.data[0][3] * vec.w;
        result.y = self.data[1][0] * vec.x
            + self.data[1][1] * vec.y
            + self.data[1][2] * vec.z
            + self.data[1][3] * vec.w;
        result.z = self.data[2][0] * vec.x
            + self.data[2][1] * vec.y
            + self.data[2][2] * vec.z
            + self.data[2][3] * vec.w;
        result.w = self.data[3][0] * vec.x
            + self.data[3][1] * vec.y
            + self.data[3][2] * vec.z
            + self.data[3][3] * vec.w;
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identity_multiplication() {
        assert_eq!(Mat4::IDENTITY * Mat4::IDENTITY, Mat4::IDENTITY);
    }

    #[test]
    fn matrix_multiplication() {
        let a = Mat4 {
            data: [
                [1.0, 2.0, 3.0, 4.0],
                [5.0, 6.0, 7.0, 8.0],
                [9.0, 10.0, 11.0, 12.0],
                [13.0, 14.0, 15.0, 16.0],
            ],
        };

        let b = Mat4 {
            data: [
                [17.0, 18.0, 19.0, 20.0],
                [21.0, 22.0, 23.0, 24.0],
                [25.0, 26.0, 27.0, 28.0],
                [29.0, 30.0, 31.0, 32.0],
            ],
        };

        let expected = Mat4 {
            data: [
                [250.0, 260.0, 270.0, 280.0],
                [618.0, 644.0, 670.0, 696.0],
                [986.0, 1028.0, 1070.0, 1112.0],
                [1354.0, 1412.0, 1470.0, 1528.0],
            ],
        };

        assert_eq!(a * b, expected);
    }

    #[test]
    fn translation_matrix() {
        let matrix = Mat4::translation(Vec3::new(3.0, 2.0, 1.0));

        assert_eq!(
            matrix.data,
            [
                [1.0, 0.0, 0.0, 3.0],
                [0.0, 1.0, 0.0, 2.0],
                [0.0, 0.0, 1.0, 1.0],
                [0.0, 0.0, 0.0, 1.0],
            ]
        );
    }

    #[test]
    fn scaling_matrix() {
        let matrix = Mat4::scaling(Vec3::new(2.0, 3.0, 4.0));

        assert_eq!(
            matrix.data,
            [
                [2.0, 0.0, 0.0, 0.0],
                [0.0, 3.0, 0.0, 0.0],
                [0.0, 0.0, 4.0, 0.0],
                [0.0, 0.0, 0.0, 1.0],
            ]
        );
    }

    #[test]
    fn rotation_x_zero() {
        assert_eq!(Mat4::rotation_x(0.0), Mat4::IDENTITY);
    }

    #[test]
    fn rotation_y_zero() {
        assert_eq!(Mat4::rotation_y(0.0), Mat4::IDENTITY);
    }

    #[test]
    fn rotation_z_zero() {
        assert_eq!(Mat4::rotation_z(0.0), Mat4::IDENTITY);
    }

    #[test]
    fn identity_transformation() {
        let v = Vec4::new(1.0, 2.0, 3.0, 1.0);
        assert_eq!(Mat4::IDENTITY * v, v);
    }

    #[test]
    fn translation_transformation() {
        let translation = Mat4::translation(Vec3::new(5.0, -2.0, 3.0));
        let point = Vec4::new(1.0, 2.0, 3.0, 1.0);

        assert_eq!(translation * point, Vec4::new(6.0, 0.0, 6.0, 1.0));
    }

    #[test]
    fn translation_does_not_affect_direction() {
        let translation = Mat4::translation(Vec3::new(5.0, -2.0, 3.0));
        let direction = Vec4::new(1.0, 2.0, 3.0, 0.0);

        assert_eq!(translation * direction, direction);
    }

    #[test]
    fn scaling_transformation() {
        let scaling = Mat4::scaling(Vec3::new(2.0, 3.0, 4.0));
        let point = Vec4::new(1.0, 2.0, 3.0, 1.0);

        assert_eq!(scaling * point, Vec4::new(2.0, 6.0, 12.0, 1.0));
    }
    #[test]
    fn perspective_near_plane_maps_to_negative_one() {
        let near = 0.1;
        let far = 100.0;

        let projection = Mat4::perspective(90.0_f32.to_radians(), 16.0 / 9.0, near, far);

        let point = Vec4::new(0.0, 0.0, -near, 1.0);
        let clip = projection * point;

        let ndc_z = clip.z / clip.w;

        assert!((ndc_z - (-1.0)).abs() < 1e-5);
    }

    #[test]
    fn perspective_far_plane_maps_to_positive_one() {
        let near = 0.1;
        let far = 100.0;

        let projection = Mat4::perspective(90.0_f32.to_radians(), 16.0 / 9.0, near, far);

        let point = Vec4::new(0.0, 0.0, -far, 1.0);
        let clip = projection * point;

        let ndc_z = clip.z / clip.w;

        assert!((ndc_z - 1.0).abs() < 1e-5);
    }

    #[test]
    fn perspective_w_equals_negative_view_z() {
        let projection = Mat4::perspective(90.0_f32.to_radians(), 16.0 / 9.0, 0.1, 100.0);

        let point = Vec4::new(2.0, 3.0, -5.0, 1.0);
        let clip = projection * point;

        assert!((clip.w - 5.0).abs() < 1e-5);
    }
}
