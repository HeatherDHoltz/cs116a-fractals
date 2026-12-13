use glam::{Mat3, Vec3};

use crate::{material::Material, ray::Ray, shape::Hit};

pub struct Triangle {
    pub vertex_indices: [usize; 3],
    pub normal_indices: [usize; 3],
}

impl Triangle {
    pub fn hit(
        &self,
        vertices: &[Vec3],
        normals: &[Vec3],
        material: Material,
        ray: &Ray,
        t_min: f32,
        t_max: f32,
    ) -> Option<Hit> {
        let a = vertices[self.vertex_indices[0]];
        let b = vertices[self.vertex_indices[1]];
        let c = vertices[self.vertex_indices[2]];
        let ab = a - b;
        let ac = a - c;
        let d = ray.direction();
        let rhs = a - ray.origin();
        let det = Mat3::from_cols(ab, ac, d).determinant();
        if det.abs() < 1e-8 {
            return None;
        }

        let t = Mat3::from_cols(ab, ac, rhs).determinant() / det;
        if t < t_min || t > t_max {
            return None;
        }
        let gamma = Mat3::from_cols(ab, rhs, d).determinant() / det;
        if gamma < 0.0 || gamma > 1.0 {
            return None;
        }
        let beta = Mat3::from_cols(rhs, ac, d).determinant() / det;
        if beta < 0.0 || beta + gamma > 1.0 {
            return None;
        }

        let alpha = 1.0 - beta - gamma;
        let na = normals[self.normal_indices[0]];
        let nb = normals[self.normal_indices[1]];
        let nc = normals[self.normal_indices[2]];
        let normal = (alpha * na + beta * nb + gamma * nc).normalize();
        Some(Hit {
            t,
            point: ray.point(t),
            normal,
            material,
        })
    }
}
