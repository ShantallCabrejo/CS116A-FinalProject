use glam::Vec3;
use crate::ray::Ray;
use crate::shape::{Hit, Shape};
use crate::transform::Transform;
use crate::material::Material;

// Sphere data
pub struct Sphere {
    center: Vec3,   // Position
    radius: f32,    // Size
    material: Material,
    transform: Transform,
}

impl Sphere {
    // Make sphere
    pub fn new(center: Vec3, radius: f32, material: Material) -> Self {
        Self {
            center,
            radius,
            material,
            transform: Transform::new(),
        }
    }
}

impl Shape for Sphere {
    fn hit(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<Hit> {

        // Quadratic values
        let origin_minus_center = ray.origin() - self.center;
        let a = ray.direction().dot(ray.direction());
        let b = 2.0 * ray.direction().dot(origin_minus_center);
        let c = origin_minus_center.dot(origin_minus_center) - self.radius * self.radius;
        let discriminant = b * b - 4.0 * a * c;

        // Ray misses
        if discriminant < 0.0 {
            return None;
        }

        // Two hit distances
        let sqrt_discriminant = discriminant.sqrt();
        let t1 = (-b - sqrt_discriminant) / (2.0 * a);
        let t2 = (-b + sqrt_discriminant) / (2.0 * a);

        // Nearest valid hit
        let t;
        if t1 > t_min && t1 < t_max {
            t = t1;
        } else if t2 > t_min && t2 < t_max {
            t = t2;
        } else {
            return None;
        }

        // Hit point
        let p = ray.at(t);

        // Surface normal
        let n = (p - self.center).normalize();

        Some(Hit { t, p, n })
    }

    fn material(&self) -> &Material {
        &self.material
    }

    fn transform(&self) -> &Transform {
        &self.transform
    }
}

// Sphere tests
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rays_hits_sphere_at_expected_point() {
        let sphere = Sphere::new(
            Vec3::new(0.0, 0.0, -5.0),
            1.0,
            Material::new(
                Vec3::new(1.0, 0.0, 0.0),
                Vec3::ZERO,
                0.0,
            ),
        );

        let ray = Ray::new(
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, -1.0),
        );

        let hit = sphere.hit(&ray, 0.001, f32::INFINITY).unwrap();

        assert_eq!(hit.t, 4.0);
        assert_eq!(ray.at(hit.t), Vec3::new(0.0, 0.0, -4.0));
    }

    #[test]
    fn ray_misses_sphere() {
        let sphere = Sphere::new(
            Vec3::new(0.0, 0.0, -5.0),
            1.0,
            Material::new(
                Vec3::new(1.0, 0.0, 0.0),
                Vec3::ZERO,
                0.0,
            ),
        );

        let ray = Ray::new(
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
        );

        assert!(sphere.hit(&ray, 0.001, f32::INFINITY).is_none());
    }
}