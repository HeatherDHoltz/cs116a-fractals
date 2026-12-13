use crate::{RenderResult, camera::Camera, film::Film, fractal::Field, ray::Ray};
use glam::Vec3;
use image::{Rgb32FImage, codecs::hdr::HdrDecoder};
use rayon::prelude::*;
use std::{f32::consts::PI, fs::File, io::BufReader, time::Instant};

fn environment() -> image::ImageResult<Rgb32FImage> {
    let file = File::open("assets/venice_sunset_1k.hdr")?;
    let decoder = HdrDecoder::new(BufReader::new(file))?;
    let meta = decoder.metadata();
    let pixels = decoder.read_image_hdr()?;
    Ok(Rgb32FImage::from_fn(meta.width, meta.height, |x, y| {
        pixels[(y * meta.width + x) as usize]
    }))
}

fn lookup(map: &Rgb32FImage, d: Vec3) -> Vec3 {
    let u = (0.5 + d.z.atan2(d.x) / (2.0 * PI)).rem_euclid(1.0);
    let v = d.y.clamp(-1.0, 1.0).acos() / PI;
    let x = (u * map.width() as f32) as u32 % map.width();
    let y = ((v * map.height() as f32) as u32).min(map.height() - 1);
    Vec3::from(map.get_pixel(x, y).0)
}

// One deterministic jittered ray per grid cell. Independent of thread order.
fn offset(pixel: u32, i: u32, grid: u32) -> (f32, f32) {
    if grid == 1 {
        return (0.5, 0.5);
    }
    let mut seed = pixel.wrapping_mul(747796405) ^ i.wrapping_mul(2891336453);
    let mut jitter = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        ((seed >> 16) as f32 + 0.5) / 65536.0
    };
    (
        ((i % grid) as f32 + jitter()) / grid as f32,
        ((i / grid) as f32 + jitter()) / grid as f32,
    )
}

fn shadow(field: Field, p: Vec3, dir: Vec3, limit: f32, eps: f32, soft: bool) -> f32 {
    let mut visibility: f32 = 1.0;
    let mut t = eps;
    for _ in 0..100 {
        if t >= limit {
            break;
        }
        let d = field.sample(p + t * dir).0;
        if d < eps {
            return 0.0;
        }
        // A near miss blocks part of an extended light. d/t measures angular clearance.
        if soft {
            visibility = visibility.min(5.5 * d / t);
        }
        t += 0.85 * d;
    }
    visibility
}

struct Scene {
    field: Field,
    eps: f32,
    lighting: &'static str,
    map: Rgb32FImage,
}
impl Scene {
    fn trace(&self, ray: &Ray) -> Vec3 {
        let eye = -ray.direction();
        let Some(hit) = self.field.march(ray, self.eps) else {
            let sky = (0.5 - 0.9 * eye.y).clamp(0.0, 1.0);
            return Vec3::new(0.003, 0.006, 0.015).lerp(Vec3::new(0.028, 0.071, 0.11), sky);
        };
        let n = hit.normal;
        let to_light = Vec3::new(-3.5, 4.0, 2.5) - hit.point;
        let l = to_light.normalize();
        let diffuse = n.dot(l).max(0.0);
        let halfway = (l + eye).normalize_or_zero();
        let spec = n.dot(halfway).max(0.0).powi(42);
        let mut visibility = 0.0;
        if diffuse > 0.0 {
            visibility = shadow(
                self.field,
                hit.point + n * (4.0 * self.eps),
                l,
                to_light.length(),
                self.eps,
                self.lighting != "hard" && self.lighting != "base",
            );
        }
        if self.lighting == "base" {
            return Vec3::splat(0.12 + visibility * (0.65 * diffuse + 0.2 * spec));
        }
        // Orbit trap: deep teal at small radii, warm copper on the outer ridges.
        let mix = ((hit.trap - 0.66) * 2.9).clamp(0.0, 1.0);
        let tint = Vec3::new(0.012, 0.28, 0.38).lerp(Vec3::new(1.0, 0.41, 0.105), mix * mix);
        let ao = 1.0 / (1.0 + 0.032 * hit.steps as f32);
        let direct = visibility * (tint * diffuse * 1.85 + Vec3::splat(spec * 0.85));
        let fill = tint * Vec3::new(0.06, 0.095, 0.16) * ao;
        let rim = (1.0 - n.dot(eye).clamp(0.0, 1.0)).powi(4);
        if self.lighting != "metal" {
            return direct + fill;
        }
        // Tint the HDR reflection like a conductor. Grazing angles reflect more white.
        let reflected = 2.0 * n.dot(eye) * n - eye;
        let fresnel = tint.lerp(Vec3::ONE, rim);
        let reflection = lookup(&self.map, reflected).min(Vec3::splat(5.0));
        direct + fill + fresnel * reflection * ao * ao * 0.85
    }
}

pub fn run(args: &[String]) -> RenderResult {
    let arg = |index: usize, default: &str| {
        args.get(index)
            .cloned()
            .unwrap_or_else(|| default.to_string())
    };
    let view = arg(0, "bulb");
    let width: u32 = arg(1, "400").parse()?;
    let grid: u32 = arg(2, "1").parse()?;
    let light = arg(3, "metal");
    let file = arg(4, "preview.png");
    if !(16..=4096).contains(&width) || !(1..=8).contains(&grid) || args.len() > 5 {
        return Err("usage: VIEW [width 16..4096] [grid 1..8] [LIGHT] [path.png]".into());
    }
    let lighting = match light.as_str() {
        "base" => "base",
        "hard" => "hard",
        "soft" => "soft",
        "metal" => "metal",
        _ => return Err("choose base, hard, soft or metal".into()),
    };
    let field = match view.as_str() {
        "analytic" | "sphere" => Field::Sphere,
        "sponge" => Field::Sponge,
        "bulb" | "ridge" | "detail" | "coarse" => Field::Bulb,
        _ => return Err("choose analytic, sphere, bulb, ridge, detail, coarse or sponge".into()),
    };
    let height = width * 3 / 4;
    let target = Vec3::new(0.24, 0.18, 0.72);
    let far = Vec3::new(1.65, 1.05, 3.35);
    let (position, aim) = match view.as_str() {
        "sponge" => (Vec3::new(2.6, 2.1, 4.1), Vec3::ZERO),
        "ridge" => (far.lerp(target, 0.64), target),
        "detail" | "coarse" => (far.lerp(target, 0.84), target),
        _ => (far, Vec3::ZERO),
    };
    let camera = Camera::new(position, aim, Vec3::Y, width as f32 / height as f32, 38.0);
    if view == "analytic" {
        use crate::{material::Material, scene::PointLight, sphere::Sphere};
        if grid != 1 || lighting != "base" {
            return Err("the Stage 4 control takes grid 1 and base lighting".into());
        }
        let gray = Material {
            diffuse: Vec3::splat(0.55),
            specular: Vec3::splat(0.2),
            shininess: 42.0,
        };
        let original = crate::scene::Scene {
            shapes: vec![Box::new(Sphere::new(Vec3::ZERO, 1.0, gray))],
            lights: vec![PointLight {
                position: Vec3::new(-3.5, 4.0, 2.5),
                color: Vec3::ONE,
            }],
        };
        let film = crate::render::render(
            &camera,
            &original,
            width,
            height,
            0.001,
            100.0,
            [33, 47, 65],
        );
        film.save(&file)?;
        println!("{file}  Stage 4 analytic sphere  {width}x{height}  1 spp  1 thread");
        return Ok(());
    }
    let eps = if view == "coarse" {
        0.008
    } else {
        0.13 * (position - aim).length() / height as f32
    };
    let scene = Scene {
        field,
        eps,
        lighting,
        map: environment()?,
    };
    let threads = rayon::current_num_threads();
    let start = Instant::now();
    let rows: Vec<Vec<[u8; 3]>> = (0..height)
        .into_par_iter()
        .map(|y| {
            (0..width)
                .map(|x| {
                    let mut sum = Vec3::ZERO;
                    for i in 0..grid * grid {
                        let (dx, dy) = offset(y * width + x, i, grid);
                        let s = (x as f32 + dx) / width as f32;
                        let t = 1.0 - (y as f32 + dy) / height as f32;
                        sum += scene.trace(&camera.ray(s, t));
                    }
                    let c = sum / (grid * grid) as f32;
                    let mapped = c / (Vec3::ONE + c);
                    (mapped.powf(1.0 / 2.2) * 255.0)
                        .to_array()
                        .map(|v| v.round() as u8)
                })
                .collect()
        })
        .collect();
    let seconds = start.elapsed().as_secs_f64();
    let mut film = Film::new(width, height);
    for (y, row) in rows.into_iter().enumerate() {
        for (x, pixel) in row.into_iter().enumerate() {
            film.set_pixel(x as u32, y as u32, pixel);
        }
    }
    film.save(&file)?;
    println!(
        "{file}  {view} {lighting}  {width}x{height}  {} spp  epsilon {eps:.7}  {threads} threads  {seconds:.3} s",
        grid * grid
    );
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn strata_stay_inside_pixel() {
        for i in 0..16 {
            let (x, y) = offset(91, i, 4);
            assert_eq!((x * 4.0) as u32, i % 4);
            assert_eq!((y * 4.0) as u32, i / 4);
        }
        assert_eq!(offset(99, 0, 1), (0.5, 0.5));
    }
    #[test]
    fn shadow_stops_at_light() {
        let p = Vec3::Z * 2.0;
        assert_eq!(shadow(Field::Sphere, p, -Vec3::Z, 0.5, 0.0001, true), 1.0);
        assert_eq!(shadow(Field::Sphere, p, -Vec3::Z, 4.0, 0.0001, true), 0.0);
        let graze = Vec3::new(0.54, 0.0, -0.84).normalize();
        let v = shadow(Field::Sphere, p, graze, 5.0, 0.0001, true);
        assert!(v > 0.0 && v < 1.0);
        assert_eq!(shadow(Field::Sphere, p, graze, 5.0, 0.0001, false), 1.0);
    }
    #[test]
    fn hdr_poles_and_seam() {
        let map = environment().unwrap();
        for d in [Vec3::Y, -Vec3::Y, -Vec3::X, Vec3::Z] {
            assert!(lookup(&map, d).is_finite());
        }
    }
}
