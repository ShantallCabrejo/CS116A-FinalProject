use glam::Vec3;
use rand::Rng;
use crate::camera::Camera;
use crate::film::Film;
use crate::scene::Scene;
use crate::ray::Ray;
use crate::shape::Hit;
use crate::material::Material;

// Calculate sample offset
fn sample_offset(
    index: u32,
    samples: u32,
    rng: &mut impl Rng,
) -> f32 {
    if samples == 1 {
        0.5
    } else {
        (index as f32 + rng.gen_range(0.0..1.0))
            / samples as f32
    }
}

// Render scene
pub fn render(
    camera: &Camera,
    film: &mut Film,
    scene: &Scene,
    background: Vec3,
    samples: u32,
) {
    let mut rng = rand::thread_rng();

    for y in 0..film.height() {
        for x in 0..film.width() {

            let mut color = Vec3::ZERO;

            // Sample each section of the pixel
            for i in 0..samples {
                for j in 0..samples {

                    // Random offsets
                    let offset_x = sample_offset(i, samples, &mut rng);
                    let offset_y = sample_offset(j, samples, &mut rng);

                    let s = (x as f32 + offset_x)
                        / film.width() as f32;

                    let t = 1.0 - (y as f32 + offset_y)
                        / film.height() as f32;

                    let ray = camera.ray(s, t);
                    color += trace_ray(&ray, scene, background);
                }
            }

            // Average the colors
            color = color / (samples * samples) as f32;

            film.set_pixel(x, y, color);
        }
    }
}

// Find closest shape
fn trace_ray(ray: &Ray, scene: &Scene, background: Vec3) -> Vec3 {
    let mut closest_t = f32::INFINITY;
    let mut closest_hit = None;

    for shape in &scene.shapes {
        if let Some(hit) = shape.hit(ray, 0.001, closest_t) {
            closest_t = hit.t;
            closest_hit = Some((hit, shape.material()));
        }
    }

    // Shade closest hit
    if let Some((hit, material)) = closest_hit {
        shade_pixel(ray, &hit, material, scene)
    } else {
        background
    }
}

// Get color from texture
fn texture_color(hit: &Hit, material: &Material) -> Vec3 {
    if let Some(texture) = &material.texture {
        // Sphere normal
        let n = hit.n.normalize();

        // Spherical coordinates
        let phi = (-n.z).atan2(n.x)
            .rem_euclid(std::f32::consts::TAU);

        let theta = n.y.clamp(-1.0, 1.0).acos();

        // Convert to (u, v)
        let u = phi / std::f32::consts::TAU;
        let v = theta / std::f32::consts::PI;

        // Find texture pixel
        let x = (u * texture.width() as f32).floor() as u32;
        let y = (v * texture.height() as f32).floor() as u32;

        let x = x.min(texture.width() - 1);
        let y = y.min(texture.height() - 1);

        let pixel = texture.get_pixel(x, y);

        // RGB color
        Vec3::new(
            pixel[0] as f32 / 255.0,
            pixel[1] as f32 / 255.0,
            pixel[2] as f32 / 255.0,
        )
    } else {
        material.diffuse
    }
}

// Shade hit point
fn shade_pixel(
    ray: &Ray,
    hit: &Hit,
    material: &Material,
    scene: &Scene,
) -> Vec3 {
    let diffuse_color = texture_color(hit, material);
    let mut color = diffuse_color * 0.1;
    let view = (-ray.direction()).normalize();

    for light in &scene.lights {

        // Number of light samples
        let samples = light.samples;

        let mut light_color = Vec3::ZERO;

        // Sample the light
        for _ in 0..samples {
            let light_position = light.sample_position();
            let light_vector = light_position - hit.p;
            let light_distance = light_vector.length();
            let light_dir = light_vector.normalize();

            // Shadow ray
            let shadow_ray = Ray::new(
                hit.p + hit.n * 0.001,
                light_dir,
            );

            let mut in_shadow = false;

            for shape in &scene.shapes {
                if shape.hit(&shadow_ray, 0.001, light_distance).is_some() {
                    in_shadow = true;
                    break;
                }
            }

            if in_shadow {
                continue;
            }

            // Diffuse
            let diffuse = hit.n.dot(light_dir).max(0.0);

            // Specular
            let halfway = (view + light_dir).normalize();
            let specular = hit.n.dot(halfway)
                .max(0.0)
                .powf(material.shininess);

            light_color += diffuse_color * light.color * diffuse;

            if diffuse > 0.0 {
                light_color += material.specular * light.color * specular;
            }
        }

        // Average light samples
        color += light_color / samples as f32;
    }

    color.clamp(Vec3::ZERO, Vec3::ONE)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jittered_samples_inside_pixel() {
        let mut rng = rand::thread_rng();
        let samples = 8;

        for i in 0..samples {
            for _ in 0..100 {
                let offset = sample_offset(
                    i, samples, &mut rng
                );

                let min = i as f32 / samples as f32;
                let max = (i + 1) as f32 / samples as f32;

                assert!(offset >= min && offset <= max);
            }
        }

        // Single sample stays at the pixel center
        assert_eq!(sample_offset(0, 1, &mut rng), 0.5);
    }
}