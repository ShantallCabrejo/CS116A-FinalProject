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
    let supersampling = true;
    let soft_shadows = true;
    let depth_of_field = true;
    
    // Create film
    let mut film = Film::new(800, 600);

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
        Vec3::new(0.9, 0.05, 0.05),
        Vec3::new(1.0, 0.2, 0.05),
        Vec3::new(1.0, 0.4, 0.05),
        Vec3::new(1.0, 0.65, 0.05),
        Vec3::new(1.0, 0.9, 0.05),
        Vec3::new(0.8, 0.95, 0.1),
        Vec3::new(0.5, 0.9, 0.1),
        Vec3::new(0.1, 0.8, 0.2),
        Vec3::new(0.05, 0.8, 0.5),
        Vec3::new(0.05, 0.8, 0.8),
        Vec3::new(0.05, 0.5, 0.9),
        Vec3::new(0.1, 0.2, 0.9),
        Vec3::new(0.35, 0.1, 0.9),
        Vec3::new(0.6, 0.1, 0.9),
        Vec3::new(0.8, 0.1, 0.8),
    ];

    // Rainbow spheres
    for i in 0..colors.len() {
        let x = -4.2 + i as f32 * 0.6;
        let z = -5.0 - i as f32 * 0.35;

        scene.add(Box::new(Sphere::new(
            Vec3::new(x, -0.7, z),
            0.3,
            Material::new(
                colors[i],
                Vec3::splat(0.3),
                32.0,
            ),
        )));
    }

    // Light
    if soft_shadows {
        scene.add_light(Light::new_area(
            Vec3::new(-3.0, 5.0, -2.0),
            Vec3::ONE,
            4.0,
            4.0,
            64,
        ));
    } else {
        scene.add_light(Light::new(
            Vec3::new(-3.0, 5.0, -2.0),
            Vec3::ONE,
        ));
    }

    // Camera
    let mut camera = Camera::new(
        Vec3::new(0.0, 3.0, 4.5),
        Vec3::new(-0.65, -0.5, -7.4),
        Vec3::Y,
        36.0,
        800.0 / 600.0,
    );

    // Enable depth of field
    if depth_of_field {
        camera = camera.with_depth_of_field(1.5, 12.5);
    }

    // Camera samples
    let samples = if supersampling {
        16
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
    println!("Resolution: {} x {}", film.width(), film.height());
    println!("Camera samples per pixel: {}", samples * samples);
    println!("Light samples: {}", scene.lights[0].samples);
    println!("Render time: {:.2} seconds", elapsed.as_secs_f64());

    // Save image
    film.save("hero.png");
}