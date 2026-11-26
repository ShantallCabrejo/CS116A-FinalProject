use glam::Vec3;
use crate::ray::Ray;
use crate::transform::Transform;
use crate::material::Material;

// Hit data
pub struct Hit {
    pub t: f32,
    pub p: Vec3,
    pub n: Vec3,
}

// Shape data
pub trait Shape {
    fn hit(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<Hit>;
    fn transform(&self) -> &Transform;
    fn material(&self) -> &Material;
}