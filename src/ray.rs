use glam::{Mat4, Vec3};
use std::fmt;

pub struct Ray {
    origin: Vec3,       // Start point
    direction: Vec3,    // Travel direction
}

impl Ray {
    // Make ray
    pub fn new(origin: Vec3, direction: Vec3) -> Self {
        Self {
            origin,
            direction,
        }
    }

    // Get start point
    pub fn origin(&self) -> Vec3 {
        self.origin
    }

    // Get direction
    pub fn direction(&self) -> Vec3 {
        self.direction
    }

    // Point on ray at t
    pub fn at(&self, t: f32) -> Vec3 {
        self.origin + t * self.direction
    }

    // Transform ray
    pub fn transform(&self, matrix: Mat4) -> Self {
        Self {
            origin: matrix.transform_point3(self.origin),
            direction: matrix.transform_vector3(self.direction),
        }
    }
}

// Print ray
impl fmt::Display for Ray{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result{
        write!(
            f,
            "Ray(origin: {:?}, direction: {:?})",
            self.origin,
            self.direction,
        )
    }
}

// Ray tests
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_ray() {
        let origin = Vec3::new(0.0, 0.0, 0.0);
        let direction = Vec3::new(1.0, 0.0, 0.0);
        
        let ray = Ray::new(origin, direction);
        
        assert_eq!(ray.origin(), origin);
        assert_eq!(ray.direction(), direction);
    }

    #[test]
    fn test_at() {
        let ray = Ray::new(
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
        );

        let point = ray.at(2.0);

        assert_eq!(point, Vec3::new(2.0, 0.0, 0.0));
    }

    #[test]
    fn test_origin() {
        let origin = Vec3::new(1.0, 0.0, 0.0);
        let direction = Vec3::new(0.0, 1.0, 0.0);

        let ray = Ray::new(origin, direction);

        assert_eq!(ray.origin(), origin);
    }

    #[test]
    fn test_direction() {
        let origin = Vec3::new(0.0, 0.0, 0.0);
        let direction = Vec3::new(1.0, 0.0, 0.0);

        let ray = Ray::new(origin, direction);

        assert_eq!(ray.direction(), direction);
    }

    #[test]
    fn test_transformation() {
        let ray = Ray::new(
           Vec3::new(0.0, 0.0, 0.0),
           Vec3::new(1.0, 0.0, 0.0),
        );

        let matrix = Mat4::from_translation(Vec3::new(1.0, 0.0, 0.0));

        let transformed_ray = ray.transform(matrix);

        assert_eq!(transformed_ray.origin(), Vec3::new(1.0, 0.0, 0.0));
        assert_eq!(transformed_ray.direction(), Vec3::new(1.0, 0.0, 0.0));
    }

    #[test]
    fn test_display() {
        let ray = Ray::new(
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
        );

        let output = format!("{}", ray);

        assert!(output.contains("origin"));
        assert!(output.contains("direction"));
    }

}