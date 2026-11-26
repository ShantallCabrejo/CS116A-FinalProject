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
use plane::Plane;
use scene::Scene;
use material::Material;
use light::Light;
use render::render;

fn main() {
    // Create film
    let mut film = Film::new(800, 600);

    // Create scene
    let mut scene = Scene::new();

    // Floor
    scene.add(Box::new(Plane::new(
        Vec3::new(0.0, -1.0, 0.0),
        Vec3::Y,
        Material::new(
            Vec3::new(0.7, 0.7, 0.7),
            Vec3::ZERO,
            1.0,
        ),
    )));

    // Red sphere
    scene.add(Box::new(Sphere::new(
        Vec3::new(-1.5, -0.3, -4.0),
        0.7,
        Material::new(
            Vec3::new(0.8, 0.1, 0.1),
            Vec3::splat(0.3),
            32.0,
        ),
    )));

    // Blue sphere
    scene.add(Box::new(Sphere::new(
        Vec3::new(0.0, -0.3, -6.0),
        0.7,
        Material::new(
            Vec3::new(0.1, 0.3, 0.8),
            Vec3::splat(0.3),
            32.0,
        ),
    )));

    // Green sphere
    scene.add(Box::new(Sphere::new(
        Vec3::new(1.5, -0.3, -8.0),
        0.7,
        Material::new(
            Vec3::new(0.1, 0.7, 0.2),
            Vec3::splat(0.3),
            32.0,
        ),
    )));

    // Area light
    scene.add_light(Light::new_area(
        Vec3::new(-3.0, 5.0, -2.0),
        Vec3::ONE,
        4.0,
        4.0,
        64,
    ));

    // Camera
    let camera = Camera::new(
        Vec3::new(0.0, 1.0, 2.0),
        Vec3::new(0.0, -0.3, -6.0),
        Vec3::Y,
        45.0,
        800.0 / 600.0,
    ).with_depth_of_field(1.0, 10.1);

    // Render scene
    render(
        &camera,
        &mut film,
        &scene,
        Vec3::new(0.15, 0.15, 0.2),
        16,
    );

    // Save image
    film.save("focusgreen.png");
}