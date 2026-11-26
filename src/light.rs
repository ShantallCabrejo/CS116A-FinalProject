use glam::Vec3;
use rand::Rng;

// Light data
pub struct Light {
    pub position: Vec3,
    pub color: Vec3,
    pub width: f32,
    pub height: f32,
    pub samples: u32,
}

impl Light {
    // Make point light
    pub fn new(position: Vec3, color: Vec3) -> Self {
        Self {
            position,
            color,
            width: 0.0,
            height: 0.0,
            samples: 1,
        }
    }

    // Make area light
    pub fn new_area(
        position: Vec3,
        color: Vec3,
        width: f32,
        height: f32,
        samples: u32,
    ) -> Self {
        Self {
            position,
            color,
            width,
            height,
            samples,
        }
    }

    // Sample light position
    pub fn sample_position(&self) -> Vec3 {
        let mut rng = rand::thread_rng();

        let x = rng.gen_range(-0.5..0.5) * self.width;
        let z = rng.gen_range(-0.5..0.5) * self.height;

        self.position + Vec3::new(x, 0.0, z)
    }
}
