use crate::shape::Shape;
use crate::light::Light;

// Scene data
pub struct Scene {
    pub shapes: Vec<Box<dyn Shape>>,
    pub lights: Vec<Light>,
}

impl Scene {
    // Make scene
    pub fn new() -> Self {
        Self {
            shapes: Vec::new(),
            lights: Vec::new(),
        }
    }

    // Add shape
    pub fn add(&mut self, shape: Box<dyn Shape>) {
        self.shapes.push(shape);
    }

    // Add light
    pub fn add_light(&mut self, light: Light) {
        self.lights.push(light);
    }
}