use glam::{Vec3, Mat4};
use crate::ray::Ray;
use crate::material::Material;
use crate::shape::{Shape, Hit};
use crate::texture::Texture;
use std::f32::consts::{PI, TAU};

pub struct Sphere {
    pub transform: Mat4,
    pub material: Material,
    pub texture: Option<Texture>,
}

impl Sphere {
    pub fn new(position: Vec3, radius: f32, material: Material) -> Self {
        assert!(radius.is_finite() && radius > 0.0);
        let scale = Mat4::from_scale(Vec3::splat(radius));
        let translation = Mat4::from_translation(position);
        let transform = translation * scale;
        Self { transform, material, texture: None }
    }
    fn material_at(&self, point: Vec3) -> Material {
        let mut material = self.material;
        if let Some(texture) = &self.texture {
            let world_to_local = self.transform.inverse(); // move to local coordinates
            let local_point = world_to_local.transform_point3(point);
            let n = local_point.normalize();
            let phi = (-n.z).atan2(n.x).rem_euclid(TAU); // longitude
            let theta = n.y.clamp(-1.0, 1.0).acos(); // how far down from the north pole
            let u = phi / TAU;
            let v = theta / PI;
            material.diffuse = texture.sample(u, v);
        }
        material
    }
}

impl Shape for Sphere {
    fn hit(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<Hit> {
        let center = self.transform.transform_point3(Vec3::ZERO);
        let radius = self.transform.transform_vector3(Vec3::X).length();

        let offset = ray.origin() - center;
        let a = ray.direction().length_squared();
        let b = 2.0 * offset.dot(ray.direction());
        let c = offset.length_squared() - radius * radius;
        let discriminant = b * b - 4.0 * a * c;
        if discriminant < 0.0 {
            return None;
        }
        let root = discriminant.sqrt();
        let near = (-b - root) / (2.0 * a);
        let far = (-b + root) / (2.0 * a);
        
        if t_max >= near && near >= t_min {
            let mut normal = (ray.point(near) - center).normalize();
            if normal.dot(ray.direction()) > 0.0 { // camera inside sphere
                normal = -normal;
            }
            Some(Hit {
                t: near,
                point: ray.point(near),
                normal: normal,
                material: self.material_at(ray.point(near)) // sets material of the hit, not the sphere
            })
        } else if t_max >= far && far >= t_min {
            let mut normal = (ray.point(far) - center).normalize();
            if normal.dot(ray.direction()) > 0.0 { // camera inside sphere
                normal = -normal;
            }
            Some(Hit {
                t: far,
                point: ray.point(far),
                normal: normal,
                material: self.material_at(ray.point(far)) // gets material
            })
        } else {
            None
        }

    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn material() -> Material {
        Material { diffuse: Vec3::X, specular: Vec3::ONE, shininess: 32.0 }
    }

    #[test]
    fn texture_orientation_and_poles() {
        let mut pixels = image::RgbImage::new(4, 3);
        for y in 0..3 {
            for x in 0..4 {
                pixels.put_pixel(x, y, image::Rgb([(x * 60) as u8, (y * 100) as u8, 0]));
            }
        }
        let mut sphere = Sphere::new(Vec3::ZERO, 1.0, material());
        sphere.texture = Some(crate::texture::Texture { pixels });
        for (direction, expected) in [
            (Vec3::X, Vec3::new(0.0, 100.0, 0.0)),
            (-Vec3::Z, Vec3::new(60.0, 100.0, 0.0)),
            (-Vec3::X, Vec3::new(120.0, 100.0, 0.0)),
            (Vec3::Z, Vec3::new(180.0, 100.0, 0.0)),
            (Vec3::Y, Vec3::ZERO),
            (-Vec3::Y, Vec3::new(0.0, 200.0, 0.0)),
        ] {
            let ray = Ray::new(3.0 * direction, -direction);
            let hit = sphere.hit(&ray, 0.001, 10.0).unwrap();
            assert!((hit.material.diffuse - expected / 255.0).length() < 0.0001);
            assert_eq!(hit.material.specular, Vec3::ONE);
            assert_eq!(hit.material.shininess, 32.0);
        }
        let inside = sphere.hit(&Ray::new(Vec3::ZERO, Vec3::Z), 0.001, 10.0).unwrap();
        assert_eq!(inside.material.diffuse, Vec3::new(180.0, 100.0, 0.0) / 255.0);
    }

    #[test]
    fn texture_moves_with_sphere() {
        let mut pixels = image::RgbImage::new(4, 1);
        pixels.put_pixel(0, 0, image::Rgb([255, 0, 0]));
        pixels.put_pixel(3, 0, image::Rgb([0, 0, 255]));
        let center = Vec3::new(3.0, 2.0, -4.0);
        let mut sphere = Sphere::new(center, 2.0, material());
        sphere.texture = Some(crate::texture::Texture { pixels });
        sphere.transform *= Mat4::from_rotation_y(-std::f32::consts::FRAC_PI_2);
        let ray = Ray::new(center + 5.0 * Vec3::Z, -Vec3::Z);
        let hit = sphere.hit(&ray, 0.001, 10.0).unwrap();
        assert_eq!(hit.material.diffuse, Vec3::X);
    }

    #[test]
    fn nearest_intersection() {
        let sphere = Sphere::new(Vec3::ZERO, 1.0, material());
        let ray = Ray::new(Vec3::new(0.0, 0.0, 3.0), Vec3::new(0.0, 0.0, -2.0));
        let hit = sphere.hit(&ray, 0.001, f32::INFINITY).unwrap();
        assert_eq!(hit.t, 1.0);
        assert_eq!(hit.point, Vec3::Z);
        assert_eq!(hit.normal, Vec3::Z);
        assert_eq!(hit.material.diffuse, Vec3::X);
        assert_eq!(hit.material.specular, Vec3::ONE);
        assert_eq!(hit.material.shininess, 32.0);
    }

    #[test]
    fn ray_inside_sphere() {
        let sphere = Sphere::new(Vec3::ZERO, 1.0, material());
        let hit = sphere.hit(&Ray::new(Vec3::ZERO, Vec3::X), 0.001, 10.0).unwrap();
        assert_eq!(hit.t, 1.0);
        assert_eq!(hit.point, Vec3::X);
        assert_eq!(hit.normal, -Vec3::X);
    }

    #[test]
    fn sphere_behind_ray() {
        let sphere = Sphere::new(Vec3::ZERO, 1.0, material());
        let ray = Ray::new(Vec3::new(0.0, 0.0, 3.0), Vec3::Z);
        assert!(sphere.hit(&ray, 0.001, 10.0).is_none());
    }

    #[test]
    fn ray_misses_sphere() {
        let sphere = Sphere::new(Vec3::ZERO, 1.0, material());
        let ray = Ray::new(Vec3::new(2.0, 0.0, 3.0), -Vec3::Z);
        assert!(sphere.hit(&ray, 0.001, 10.0).is_none());
    }

    #[test]
    fn tangent_ray() {
        let sphere = Sphere::new(Vec3::ZERO, 1.0, material());
        let ray = Ray::new(Vec3::new(1.0, 0.0, 3.0), -Vec3::Z);
        let hit = sphere.hit(&ray, 0.001, 10.0).unwrap();
        assert_eq!(hit.t, 3.0);
        assert_eq!(hit.point, Vec3::X);
        assert_eq!(hit.normal, Vec3::X);
    }

    #[test]
    fn translated_and_scaled_sphere() {
        let sphere = Sphere::new(Vec3::new(3.0, 2.0, -4.0), 2.0, material());
        let ray = Ray::new(Vec3::new(3.0, 2.0, 1.0), -Vec3::Z);
        let hit = sphere.hit(&ray, 0.001, 10.0).unwrap();
        assert_eq!(hit.t, 3.0);
        assert_eq!(hit.point, Vec3::new(3.0, 2.0, -2.0));
        assert_eq!(hit.normal, Vec3::Z);
    }

    #[test]
    fn hit_range() {
        let sphere = Sphere::new(Vec3::ZERO, 1.0, material());
        let ray = Ray::new(Vec3::new(0.0, 0.0, 3.0), -Vec3::Z);
        assert!(sphere.hit(&ray, 0.001, 1.0).is_none());
        assert!(sphere.hit(&ray, 5.0, 10.0).is_none());
        assert_eq!(sphere.hit(&ray, 3.0, 5.0).unwrap().t, 4.0);
        assert_eq!(sphere.hit(&ray, 2.0, 2.0).unwrap().t, 2.0);
        assert_eq!(sphere.hit(&ray, 4.0, 4.0).unwrap().t, 4.0);
    }

    #[test]
    #[should_panic]
    fn zero_radius_rejected() {
        Sphere::new(Vec3::ZERO, 0.0, material());
    }
}
