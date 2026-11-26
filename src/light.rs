use glam::Vec3;

// Point light data
pub struct Light {
    pub position: Vec3,
    pub color: Vec3,
}

impl Light {
    // Make light
    pub fn new(position: Vec3, color: Vec3) -> Self {
        Self {
            position,
            color,
        }
    }
}