use glam::Vec3;
use crate::ray::Ray;
use crate::shape::{Hit, Shape};
use crate::transform::Transform;
use crate::material::Material;

// Plane data
pub struct Plane {
    point: Vec3,
    normal: Vec3,
    material: Material,
    transform: Transform,
}

impl Plane {
    // Make plane
    pub fn new(point: Vec3, normal: Vec3, material: Material) -> Self {
        Self {
            point,
            normal,
            material,
            transform: Transform::new(),
        }
    }
}

impl Shape for Plane {
    fn hit(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<Hit> {

        // Check ray direction
        let denominator = ray.direction().dot(self.normal);

        if denominator.abs() < 0.000001 {
            return None;
        }

        // Find hit distance
        let numerator = (self.point - ray.origin()).dot(self.normal);
        let t = numerator / denominator;

        // Check valid hit
        if t <= t_min || t >= t_max {
            return None;
        }

        // Hit point
        let p = ray.at(t);

        // Surface normal
        let n = self.normal.normalize();

        Some(Hit { t, p, n })
    }

    fn transform(&self) -> &Transform {
        &self.transform
    }

    fn material(&self) -> &Material {
        &self.material
    }
}

// Plane test
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ray_hits_plane() {
        let plane = Plane::new(
            Vec3::new(0.0, -1.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Material::new(
                Vec3::new(0.0, 1.0, 0.0),
                Vec3::ZERO,
                0.0,
            ),
        );

        let ray = Ray::new(
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, -1.0, 0.0),
        );

        let hit = plane.hit(&ray, 0.001, f32::INFINITY).unwrap();

        assert_eq!(hit.t, 1.0);
        assert_eq!(hit.p, Vec3::new(0.0, -1.0, 0.0));
    }
}