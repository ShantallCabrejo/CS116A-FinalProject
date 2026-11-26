use glam::Vec3;
use crate::ray::Ray;

// Camera data
pub struct Camera {
    origin: Vec3,       // Eye
    horizontal: Vec3,   // View width
    vertical: Vec3,     // View height
    lower_left: Vec3,   // View corner
}

impl Camera {
    // Build camera
    pub fn new(
        eye: Vec3,
        target: Vec3, 
        up: Vec3,
        vfov_deg: f32,
        aspect: f32,
    ) -> Self {
        // Viewplane size
        let theta = vfov_deg.to_radians();
        let h = (theta * 0.5).tan();
        let viewport_h = 2.0 * h;
        let viewport_w = aspect * viewport_h;

        // Camera directions
        let w = (eye - target).normalize();
        let u = up.cross(w).normalize();
        let v = w.cross(u);

        // Viewplane edges
        let horizontal = viewport_w * u;
        let vertical = viewport_h * v;

        // Bottom-left corner
        let lower_left = eye - horizontal * 0.5 - vertical * 0.5 - w;
        Self{
            origin: eye,
            horizontal,
            vertical,
            lower_left,
        }
    }
    /// Ray through viewplane point
    pub fn ray(&self, s: f32, t: f32) -> Ray {
            let p = self.lower_left + s * self.horizontal + t * self.vertical;
            Ray::new(self.origin, p - self.origin)
        }
}

// Camera tests
#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec3;

    #[test]
    fn center_ray_points_at_target() {
        let camera = Camera::new(
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, -1.0),
            Vec3::Y,
            90.0,
            1.0,
        );

        let ray = camera.ray(0.5, 0.5);
        assert_eq!(ray.origin(), Vec3::new(0.0, 0.0, 0.0));
        assert_eq!(ray.direction(), Vec3::new(0.0, 0.0, -1.0));
    }
}