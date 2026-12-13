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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn area_light_samples_inside_rectangle() {
        let light = Light::new_area(
            Vec3::new(0.0, 5.0, 0.0),
            Vec3::ONE,
            4.0,
            4.0,
            64,
        );

        for _ in 0..100 {
            let point = light.sample_position();

            assert!(point.x >= -2.0 && point.x <= 2.0);
            assert!(point.z >= -2.0 && point.z <= 2.0);
            assert_eq!(point.y, 5.0);
        }
    }
}
