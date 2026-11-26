use glam::Vec3;
use image::RgbImage;

// Material data
pub struct Material {
    pub diffuse: Vec3,
    pub specular: Vec3,
    pub shininess: f32,
    pub texture: Option<RgbImage>,
}

impl Material {
    // Make material
    pub fn new(diffuse: Vec3, specular: Vec3, shininess: f32) -> Self {
        Self {
            diffuse,
            specular,
            shininess,
            texture: None,
        }
    }

    // Load texture image
    pub fn with_texture(mut self, path: &str) -> Self {
        let image = image::open(path)
            .expect("Could not open texture image")
            .to_rgb8();

        self.texture = Some(image);
        self
    }
}