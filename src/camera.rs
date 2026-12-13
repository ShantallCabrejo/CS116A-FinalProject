use glam::Vec3;
use rand::Rng;
use crate::ray::Ray;

// Camera data
pub struct Camera {
    origin: Vec3,
    horizontal: Vec3,
    vertical: Vec3,
    lower_left: Vec3,
    u: Vec3,
    v: Vec3,
    lens_radius: f32,
    focus_distance: f32,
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
        let lower_left =
            eye - horizontal * 0.5 - vertical * 0.5 - w;

        Self {
            origin: eye,
            horizontal,
            vertical,
            lower_left,
            u,
            v,
            lens_radius: 0.0,
            focus_distance: 1.0,
        }
    }

    // Set depth of field
    pub fn with_depth_of_field(
        mut self,
        aperture: f32,
        focus_distance: f32,
    ) -> Self {
        self.lens_radius = aperture / 2.0;
        self.focus_distance = focus_distance;
        self
    }

    // Ray through viewplane point
    pub fn ray(&self, s: f32, t: f32) -> Ray {
        let p = self.lower_left
            + s * self.horizontal
            + t * self.vertical;

        // Original pinhole camera
        if self.lens_radius == 0.0 {
            return Ray::new(self.origin, p - self.origin);
        }

        // Random point inside lens
        let mut rng = rand::thread_rng();

        let offset = loop {
            let x = rng.gen_range(-1.0..1.0);
            let y = rng.gen_range(-1.0..1.0);

            if x * x + y * y <= 1.0 {
                break (self.u * x + self.v * y)
                    * self.lens_radius;
            }
        };

        // Point on focus plane
        let focus_point = self.origin
            + (p - self.origin) * self.focus_distance;

        // New ray from lens
        let ray_origin = self.origin + offset;

        Ray::new(ray_origin, focus_point - ray_origin)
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

#[test]
fn rays_converge_on_focus_plane() {
    for focus_distance in [4.0, 8.0] {
        let camera = Camera::new(
            Vec3::ZERO,
            Vec3::new(0.0, 0.0, -1.0),
            Vec3::Y,
            90.0,
            1.0,
        ).with_depth_of_field(1.0, focus_distance);

        for _ in 0..100 {
            let ray = camera.ray(0.5, 0.5);

            let focus_point = Vec3::new(
                0.0, 0.0, -focus_distance
            );

            assert!(
                (ray.at(1.0) - focus_point).length() < 0.001
            );

            assert!(ray.origin().length() <= 0.5001);
        }
    }
}