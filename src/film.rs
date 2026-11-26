use glam::Vec3;
use image::{Rgb, RgbImage};

// Image data
pub struct Film {
    width: u32,         // Pixels across
    height: u32,        // Pixels down
    pixels: Vec<Vec3>,  // RGB pixels
}

impl Film {
    // Make black film
    pub fn new(width: u32, height:u32) -> Self {
        let mut pixels = Vec::new();

        for _ in 0..(width * height) {
            pixels.push(Vec3::new(0.0, 0.0, 0.0));
        }

        Self {
            width,
            height, 
            pixels,
        }
    }

    // Image shape
    pub fn aspect(&self) -> f32 {
        self.width as f32 / self.height as f32
    }

    // Image width
    pub fn width(&self) -> u32 {
        self.width
    }

    // Image height
    pub fn height(&self) -> u32 {
        self.height
    }

    // Store pixel
    pub fn set_pixel(&mut self, x: u32, y: u32, color: Vec3) {
        let index = (y * self.width + x) as usize;
        self.pixels[index] = color;
    }

    // Read pixel
    pub fn get_pixel(&self, x: u32, y: u32) -> Vec3 {
        let index = (y * self.width + x) as usize;
        self.pixels[index]
    }

    /// Save image as PNG
    pub fn save(&self, path: &str) {
        let mut image = RgbImage::new(self.width, self.height);

        for y in 0..self.height {
            for x in 0..self.width {
                let color = self.get_pixel(x, y);
                let red = (color.x.clamp(0.0, 1.0) * 255.0) as u8;
                let green = (color.y.clamp(0.0, 1.0) * 255.0) as u8;
                let blue = (color.z.clamp(0.0, 1.0) * 255.0) as u8;

                image.put_pixel(x, y, Rgb([red, green, blue]));
            }
        }
        image.save(path).unwrap();
    }
}

// Pixel test
#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec3;

    #[test]
    fn set_and_get_pixel() {
        let mut film = Film::new(4, 3);
        let red = Vec3::new(1.0, 0.0, 0.0);

        film.set_pixel(2, 1, red);

        assert_eq!(film.get_pixel(2,1), red);
    }
}

// PNG test
#[test]
fn saves_png_file() {
    let mut film = Film::new(2,2);

    film.set_pixel(0, 0, Vec3::new(1.0, 0.0, 0.0));
    film.save("film_test.png");

    assert!(std::path::Path::new("film_test.png").exists());
}