use std::{fs, io, path::Path};

use glam::Vec3;

use crate::{
    material::Material,
    ray::Ray,
    shape::{Hit, Shape},
    triangle::Triangle,
};

pub struct PolyMesh {
    pub vertices: Vec<Vec3>,
    pub normals: Vec<Vec3>,
    pub triangles: Vec<Triangle>,
    pub material: Material,
}

impl PolyMesh {
    pub fn load_obj(path: &Path, material: Material) -> io::Result<Self> {
        let text = fs::read_to_string(path)?;
        let mut mesh = Self {
            vertices: Vec::new(),
            normals: Vec::new(),
            triangles: Vec::new(),
            material,
        };

        for line in text.lines() {
            let line = line.split('#').next().unwrap();
            let words: Vec<&str> = line.split_whitespace().collect();
            if words.is_empty() {
                continue;
            }

            if words[0] == "v" || words[0] == "vn" {
                let x = words[1].parse::<f32>().unwrap();
                let y = words[2].parse::<f32>().unwrap();
                let z = words[3].parse::<f32>().unwrap();
                let vector = Vec3::new(x, y, z);
                if words[0] == "v" {
                    mesh.vertices.push(vector);
                } else {
                    mesh.normals.push(vector);
                }
            } else if words[0] == "f" {
                if words.len() != 4 {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        "OBJ faces must be triangles",
                    ));
                }
                let mut vertex_indices = [0; 3];
                let mut normal_indices = [0; 3];
                for corner in 0..3 {
                    let parts: Vec<&str> = words[corner + 1].split('/').collect();
                    let vertex = parts[0].parse::<usize>().unwrap();
                    let normal = parts[2].parse::<usize>().unwrap();
                    vertex_indices[corner] = vertex - 1;
                    normal_indices[corner] = normal - 1;
                }
                mesh.triangles.push(Triangle {
                    vertex_indices,
                    normal_indices,
                });
            }
        }

        Ok(mesh)
    }
}

impl Shape for PolyMesh {
    fn hit(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<Hit> {
        let mut closest_t = f32::INFINITY;
        let mut closest_hit = None;
        for triangle in &self.triangles {
            let triangle_t_max = t_max.min(closest_t);
            if let Some(hit) = triangle.hit(
                &self.vertices,
                &self.normals,
                self.material,
                ray,
                t_min,
                triangle_t_max,
            ) {
                if hit.t < closest_t {
                    closest_t = hit.t;
                    closest_hit = Some(hit);
                }
            }
        }
        closest_hit
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn obj_loads_separate_position_and_normal_indices() {
        let path = std::env::temp_dir().join(format!("stage3-mesh-{}.obj", std::process::id()));
        let obj = "v 0 0 0\nv 1 0 0\nv 0 1 0\nvn 0 0 1\nvn 0 1 0\nf 1//2 2/1/1 3//2\n";
        fs::write(&path, obj).unwrap();
        let material = Material {
            diffuse: Vec3::ONE,
            specular: Vec3::ZERO,
            shininess: 1.0,
        };
        let result = PolyMesh::load_obj(&path, material);
        fs::remove_file(path).unwrap();
        let mesh = result.unwrap();

        assert_eq!(mesh.vertices[1], Vec3::X);
        assert_eq!(mesh.normals[1], Vec3::Y);
        assert_eq!(mesh.triangles.len(), 1);
        assert_eq!(mesh.triangles[0].vertex_indices, [0, 1, 2]);
        assert_eq!(mesh.triangles[0].normal_indices, [1, 0, 1]);
    }

    #[test]
    fn mesh_keeps_the_nearest_hit_in_either_order() {
        let mut mesh = PolyMesh {
            vertices: vec![
                Vec3::ZERO,
                Vec3::X,
                Vec3::Y,
                Vec3::Z,
                Vec3::X + Vec3::Z,
                Vec3::Y + Vec3::Z,
            ],
            normals: vec![Vec3::Z, Vec3::new(1.0, 0.0, 1.0).normalize()],
            triangles: vec![
                Triangle {
                    vertex_indices: [0, 1, 2],
                    normal_indices: [0, 0, 0],
                },
                Triangle {
                    vertex_indices: [3, 4, 5],
                    normal_indices: [0, 1, 0],
                },
            ],
            material: Material {
                diffuse: Vec3::ONE,
                specular: Vec3::ZERO,
                shininess: 1.0,
            },
        };
        let ray = Ray::new(Vec3::new(0.25, 0.25, 3.0), -Vec3::Z);
        let hit = mesh.hit(&ray, 0.0, 10.0).unwrap();
        assert_eq!(hit.t, 2.0);
        assert_eq!(hit.point, Vec3::new(0.25, 0.25, 1.0));
        let expected = (0.75 * Vec3::Z + 0.25 * mesh.normals[1]).normalize();
        assert!(hit.normal.abs_diff_eq(expected, 1e-6));

        mesh.triangles.reverse();
        assert_eq!(mesh.hit(&ray, 0.0, 10.0).unwrap().t, 2.0);
        assert_eq!(mesh.hit(&ray, 2.5, 10.0).unwrap().t, 3.0);
        assert!(mesh.hit(&ray, 0.0, 1.0).is_none());

        let outside = Ray::new(Vec3::new(0.75, 0.75, 3.0), -Vec3::Z);
        assert!(mesh.hit(&outside, 0.0, 10.0).is_none());
    }
}
