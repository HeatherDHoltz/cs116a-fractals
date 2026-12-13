use crate::ray::Ray;
use glam::Vec3;

#[derive(Clone, Copy)]
pub enum Field {
    Sphere,
    Bulb,
    Sponge,
}

pub struct Contact {
    pub point: Vec3,
    pub normal: Vec3,
    pub steps: u32,
    pub trap: f32,
}

// Return a distance estimate and the closest approach of the orbit to the origin.
fn mandelbulb(p: Vec3) -> (f32, f32) {
    let mut z = p;
    let mut derivative = 1.0;
    let mut trap = p.length();
    for _ in 0..14 {
        let r = z.length();
        trap = trap.min(r);
        if r > 4.0 {
            return (0.5 * r * r.ln() / derivative, trap);
        }
        if r < 1e-8 {
            return (0.0, trap);
        }
        // Power eight in spherical coordinates, then add the original point.
        let (st, ct) = (8.0 * (z.z / r).clamp(-1.0, 1.0).acos()).sin_cos();
        let (sp, cp) = (8.0 * z.y.atan2(z.x)).sin_cos();
        let r7 = r.powi(7);
        derivative = 8.0 * r7 * derivative + 1.0;
        z = p + (r7 * r) * Vec3::new(st * cp, st * sp, ct);
    }
    (0.0, trap)
}

fn sponge(p: Vec3) -> (f32, f32) {
    let mut distance = p.abs().max_element() - 1.0;
    let mut scale = 1.0;
    let mut level = 0.0;
    for i in 1..=4 {
        // Fold into a cell of width 2. Cut a tunnel wherever two
        // coordinates are in the center third, along any of the three axes.
        let q = ((p * scale + Vec3::ONE).rem_euclid(Vec3::splat(2.0)) - Vec3::ONE).abs();
        let middle = q.x.max(q.y).min(q.x.max(q.z)).min(q.y.max(q.z));
        let cut = (1.0 / 3.0 - middle) / scale;
        if cut > distance {
            distance = cut;
            level = i as f32 / 4.0;
        }
        scale *= 3.0;
    }
    (distance, level)
}

impl Field {
    pub fn sample(self, p: Vec3) -> (f32, f32) {
        match self {
            Self::Sphere => (p.length() - 1.0, 0.5),
            Self::Bulb => mandelbulb(p),
            Self::Sponge => sponge(p),
        }
    }
    fn normal(self, p: Vec3, h: f32) -> Vec3 {
        let difference = |axis| self.sample(p + h * axis).0 - self.sample(p - h * axis).0;
        Vec3::new(
            difference(Vec3::X),
            difference(Vec3::Y),
            difference(Vec3::Z),
        )
        .normalize_or_zero()
    }
    pub fn march(self, ray: &Ray, eps: f32) -> Option<Contact> {
        // All three objects fit in a sphere of radius 2. Skip empty space.
        let b = ray.origin().dot(ray.direction());
        let discriminant = b * b - ray.origin().length_squared() + 4.0;
        if discriminant < 0.0 {
            return None;
        }
        let mut t = (-b - discriminant.sqrt()).max(0.0);
        let end = -b + discriminant.sqrt();
        for steps in 1..=256 {
            if t > end {
                break;
            }
            let point = ray.point(t);
            let (d, trap) = self.sample(point);
            if d < eps {
                let n = self.normal(point, eps * 1.2);
                let normal = if n == Vec3::ZERO { -ray.direction() } else { n };
                return Some(Contact {
                    point,
                    normal,
                    steps,
                    trap,
                });
            }
            // A safety margin helps because the bulb estimate isn't exact.
            t += 0.85 * d;
        }
        None
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sphere_control() {
        let ray = Ray::new(Vec3::Z * 3.0, -Vec3::Z);
        let hit = Field::Sphere.march(&ray, 0.0001).unwrap();
        assert!((hit.point.z - 1.0).abs() < 0.0002);
        assert!(hit.normal.dot(Vec3::Z) > 0.999);
        assert!(
            Field::Sphere
                .march(&Ray::new(ray.origin(), Vec3::X), 0.0001)
                .is_none()
        );
    }
    #[test]
    fn fractal_surfaces() {
        assert!(Field::Bulb.sample(Vec3::ZERO).0.is_finite());
        assert!(Field::Bulb.sample(Vec3::Z * 3.0).0 > 0.0);
        let ray = Ray::new(Vec3::Z * 3.0, -Vec3::Z);
        assert!(Field::Bulb.march(&ray, 0.0002).is_some());
        assert!(Field::Sponge.march(&ray, 0.0002).is_none());
        let corner = Ray::new(Vec3::new(0.98, 0.98, 3.0), -Vec3::Z);
        assert!(Field::Sponge.march(&corner, 0.0002).is_some());
    }
}
