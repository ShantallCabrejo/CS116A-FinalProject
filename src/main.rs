mod ray;
mod camera;
mod film;
mod sphere;
mod render;
mod shape;
mod plane;
mod transform;
mod scene;
mod material;
mod light;
mod polymesh;

use glam::Vec3;
use camera::Camera;
use film::Film;
use sphere::Sphere;
use polymesh::PolyMesh;
use scene::Scene;
use material::Material;
use light::Light;
use render::render;
use std::time::Instant;

fn main() {
    // Rendering settings
    let mode = std::env::args().nth(1)
        .unwrap_or("hero".to_string());

    let (supersampling, soft_shadows, depth_of_field, output) =
        match mode.as_str() {
            "before" => (false, false, false, "hero_before.png"),
            "supersampling" => (true, false, false, "hero_supersampling.png"),
            "soft_shadows" => (true, true, false, "hero_soft_shadows.png"),
            "hero" => (true, true, true, "hero.png"),
            _ => panic!("Unknown rendering mode"),
        };

    // Create film
    let mut film = Film::new(1600, 1200);

    // Create scene
    let mut scene = Scene::new();

    // Floor mesh
    let mut floor = PolyMesh::new(Material::new(
        Vec3::new(0.7, 0.7, 0.7),
        Vec3::ZERO,
        1.0,
    ));

    floor.add_vertex(Vec3::new(-100.0, -1.0, 100.0));
    floor.add_vertex(Vec3::new(100.0, -1.0, 100.0));
    floor.add_vertex(Vec3::new(100.0, -1.0, -100.0));
    floor.add_vertex(Vec3::new(-100.0, -1.0, -100.0));

    floor.add_normal(Vec3::Y);

    floor.add_triangle([0, 1, 2], [0, 0, 0]);
    floor.add_triangle([0, 2, 3], [0, 0, 0]);

    scene.add(Box::new(floor));

    // Rainbow colors
    let colors = [
        Vec3::new(0.95, 0.035, 0.07),
        Vec3::new(1.0, 0.28, 0.035),
        Vec3::new(1.0, 0.8, 0.045),
        Vec3::new(0.16, 0.85, 0.15),
        Vec3::new(0.035, 0.75, 0.65),
        Vec3::new(0.04, 0.31, 0.95),
        Vec3::new(0.62, 0.08, 0.92),
    ];

    // Sphere positions
    let positions = [
        Vec3::new(-2.9, -0.45, -4.1),
        Vec3::new(-1.9, -0.45, -4.8),
        Vec3::new(-0.85, -0.45, -5.5),
        Vec3::new(0.3, -0.45, -6.3),
        Vec3::new(1.55, -0.45, -7.15),
        Vec3::new(2.9, -0.45, -8.05),
        Vec3::new(4.3, -0.45, -8.9),
    ];

    // Rainbow spheres
    for i in 0..colors.len() {
        scene.add(Box::new(Sphere::new(
            positions[i],
            0.55,
            Material::new(
                colors[i],
                Vec3::splat(0.3),
                32.0,
            ),
        )));
    }

    // Lights
    if soft_shadows {
        // Main area light
        scene.add_light(Light::new_area(
            Vec3::new(-3.0, 3.5, -5.5),
            Vec3::ONE,
            3.0,
            3.0,
            32,
        ));

        // Fill area light
        scene.add_light(Light::new_area(
            Vec3::new(0.0, 4.0, 3.0),
            Vec3::splat(0.35),
            5.0,
            5.0,
            8,
        ));
    } else {
        // Main point light
        scene.add_light(Light::new(
            Vec3::new(-3.0, 3.5, -5.5),
            Vec3::ONE,
        ));

        // Fill point light
        scene.add_light(Light::new(
            Vec3::new(0.0, 4.0, 3.0),
            Vec3::splat(0.35),
        ));
    }

    // Camera
    let mut camera = Camera::new(
        Vec3::new(0.0, 3.5, 2.5),
        Vec3::new(0.0, -0.45, -6.5),
        Vec3::Y,
        42.0,
        1600.0 / 1200.0,
    );

    // Enable depth of field
    if depth_of_field {
        camera = camera.with_depth_of_field(0.55, 9.65);
    }

    // Camera samples
    let samples = if supersampling {
        8
    } else {
        1
    };

    // Render scene
    let start = Instant::now();

    render(
        &camera,
        &mut film,
        &scene,
        Vec3::new(0.15, 0.15, 0.2),
        samples,
    );

    let elapsed = start.elapsed();

    // Print render information
    println!("Rendering mode: {}", mode);
    println!("Resolution: {} x {}", film.width(), film.height());
    println!("Camera samples per pixel: {}", samples * samples);
    println!("Render time: {:.2} seconds", elapsed.as_secs_f64());
    println!("Main light samples: {}", scene.lights[0].samples);
    println!("Fill light samples: {}", scene.lights[1].samples);

    // Save image
    film.save(output);
    println!("Saved image: {}", output);
}