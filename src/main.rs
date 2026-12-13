pub mod demo;
pub mod fractal;
pub mod camera;
pub mod film;
pub mod material;
pub mod plane;
pub mod polymesh;
pub mod ray;
pub mod render;
pub mod scene;
pub mod shape;
pub mod sphere;
pub mod texture;
pub mod triangle;

use std::error::Error;

use camera::Camera;
use glam::{Mat4, Vec3};
use material::Material;
use scene::{PointLight, Scene};
use sphere::Sphere;
use texture::Texture;

type RenderResult = Result<(), Box<dyn Error>>;

fn main() -> RenderResult {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) != Some("earth") {
        return demo::run(&args);
    }
    let material = Material {
        diffuse: Vec3::ONE,
        specular: Vec3::splat(0.08),
        shininess: 32.0,
    };
    let mut earth = Sphere::new(Vec3::ZERO, 1.4, material);
    earth.texture = Some(Texture::load("assets/stage4/earth-map.jpg")?);
    earth.transform *= Mat4::from_rotation_z(-15.0_f32.to_radians())
        * Mat4::from_rotation_y(150.0_f32.to_radians()); // rotates earth and tilts it

    let mut scene = Scene {
        shapes: vec![Box::new(earth)],
        lights: vec![PointLight {
            position: Vec3::new(-4.0, 5.0, 5.0),
            color: Vec3::ONE,
        }],
    };

    let star_material = Material {
        diffuse: Vec3::splat(10.0),
        specular: Vec3::ZERO,
        shininess: 1.0,
    };
    for i in 0..100 {
        let x = ((i as f32 * 2.0).sin() * 40000.0).fract().abs() * 12.0 - 6.0; // sine based formula gives random like locations
        let y = ((i as f32 * 3.0).sin() * 40000.0).fract().abs() * 8.0 - 4.0;
        let radius = 0.012 + (i % 4) as f32 * 0.006; // cycles thru 4 sizes
        let star = Sphere::new(Vec3::new(x, y, -4.0), radius, star_material);
        scene.shapes.push(Box::new(star));
    }

    let camera = Camera::new(
        Vec3::new(0.0, 0.0, 6.0),
        Vec3::ZERO,
        Vec3::Y,
        4.0 / 3.0,
        40.0,
    );
    let film = render::render(
        &camera,
        &scene,
        960,
        720,
        0.001,
        f32::INFINITY,
        [0, 0, 0],
    );
    film.save("stage4_earth.png")?;
    Ok(())
}
