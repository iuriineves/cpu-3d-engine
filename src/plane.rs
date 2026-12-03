use crate::math::{vector3::Vec3, vector4::Vec4};

pub struct Plane {
    normal: Vec3,
    distance: f32,
}

impl Plane {
    pub fn signed_distance(&self, point: Vec4) -> f32 {
        self.normal.extend(-self.distance).dot(point)
    }
}
