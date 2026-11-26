use std::fs;
use glam::Vec3;
use crate::ray::Ray;
use crate::shape::{Hit, Shape};
use crate::transform::Transform;
use crate::material::Material;

// Triangle data
pub struct Triangle {
    pub vertices: [usize; 3],
    pub normals: [usize; 3],
}

// Mesh data
pub struct PolyMesh {
    pub vertices: Vec<Vec3>,
    pub triangles: Vec<Triangle>,
    pub normals: Vec<Vec3>,
    material: Material,
    transform: Transform,
}

impl PolyMesh {
    // Make mesh
    pub fn new(material: Material) -> Self {
        Self {
            vertices: Vec::new(),
            triangles: Vec::new(),
            normals: Vec::new(),
            material,
            transform: Transform::new(),
        }
    }

    // Add vertex
    pub fn add_vertex(&mut self, vertex: Vec3) {
        self.vertices.push(vertex);
    }

    // Add normal
    pub fn add_normal(&mut self, normal: Vec3) {
        self.normals.push(normal);
    }

    // Add triangle
    pub fn add_triangle(
        &mut self,
        vertices: [usize; 3],
        normals: [usize; 3],
    ) {
        self.triangles.push(Triangle {
            vertices,
            normals,
        });
    }


    // Load OBJ file
    pub fn load_obj(path: &str, material: Material) -> Self {
        let mut mesh = PolyMesh::new(material);

        // Read file
        let file = fs::read_to_string(path)
            .expect("Could not read OBJ file");

        for line in file.lines() {
            let parts: Vec<&str> = line.split_whitespace().collect();

            if parts.is_empty() {
                continue;
            }

            match parts[0] {
                // Vertex
                "v" => {
                    let x: f32 = parts[1].parse().unwrap();
                    let y: f32 = parts[2].parse().unwrap();
                    let z: f32 = parts[3].parse().unwrap();

                    mesh.add_vertex(Vec3::new(x, y, z));
                }

                // Vertex normal
                "vn" => {
                    let x: f32 = parts[1].parse().unwrap();
                    let y: f32 = parts[2].parse().unwrap();
                    let z: f32 = parts[3].parse().unwrap();

                    mesh.add_normal(Vec3::new(x, y, z).normalize());
                }

                // Triangle
                "f" => {
                    let mut vertices = [0; 3];
                    let mut normals = [0; 3];

                    for i in 0..3 {
                        let indices: Vec<&str> =
                            parts[i + 1].split('/').collect();

                        // OBJ starts at 1
                        vertices[i] =
                            indices[0].parse::<usize>().unwrap() - 1;

                        // Normal index
                        if indices.len() == 3 && !indices[2].is_empty() {
                            normals[i] =
                                indices[2].parse::<usize>().unwrap() - 1;
                        } else {
                            normals[i] = 0;
                        }
                    }

                    // Use face normal if no normal indices
                    let indices: Vec<&str> = parts[1].split('/').collect();

                    if indices.len() < 3 || indices[2].is_empty() {
                        let a = mesh.vertices[vertices[0]];
                        let b = mesh.vertices[vertices[1]];
                        let c = mesh.vertices[vertices[2]];

                        let normal = (b - a).cross(c - a).normalize();
                        let index = mesh.normals.len();

                        mesh.add_normal(normal);
                        normals = [index; 3];
                    }

                    mesh.add_triangle(vertices, normals);
                }

                _ => {}
            }
        }

        mesh
    }

    // Get triangle data
    pub fn triangle_data(
        &self,
        index: usize,
    ) -> ([Vec3; 3], [Vec3; 3]) {
        let triangle = &self.triangles[index];

        // Get vertices
        let vertices = [
            self.vertices[triangle.vertices[0]],
            self.vertices[triangle.vertices[1]],
            self.vertices[triangle.vertices[2]],
        ];

        // Get normals
        let normals = [
            self.normals[triangle.normals[0]],
            self.normals[triangle.normals[1]],
            self.normals[triangle.normals[2]],
        ];

        (vertices, normals)
    }

    // Test one triangle
    fn hit_triangle(
        &self,
        index: usize,
        ray: &Ray,
        t_min: f32,
        t_max: f32,
    ) -> Option<Hit> {
        let (vertices, normals) = self.triangle_data(index);

        let a = vertices[0];
        let b = vertices[1];
        let c = vertices[2];

        // Triangle edges
        let e1 = b - a;
        let e2 = c - a;

        // Check parallel ray
        let p = ray.direction().cross(e2);
        let det = e1.dot(p);

        if det.abs() < 0.00000001 {
            return None;
        }

        let inv = 1.0 / det;
        let s = ray.origin() - a;

        // First triangle weight
        let beta = s.dot(p) * inv;

        if beta < 0.0 || beta > 1.0 {
            return None;
        }

        // Second triangle weight
        let q = s.cross(e1);
        let gamma = ray.direction().dot(q) * inv;

        if gamma < 0.0 || beta + gamma > 1.0 {
            return None;
        }

        // Hit distance
        let t = e2.dot(q) * inv;

        if t <= t_min || t >= t_max {
            return None;
        }

        // Hit point
        let point = ray.at(t);

        // Third triangle weight
        let alpha = 1.0 - beta - gamma;

        // Smooth normal
        let normal = (
            alpha * normals[0]
            + beta * normals[1]
            + gamma * normals[2]
        ).normalize();

        Some(Hit {
            t,
            p: point,
            n: normal,
        })
    }
}

impl Shape for PolyMesh {
    // Find closest triangle
    fn hit(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<Hit> {
        let mut closest = t_max;
        let mut best_hit = None;

        // Check every triangle
        for i in 0..self.triangles.len() {
            if let Some(hit) = self.hit_triangle(i, ray, t_min, closest) {
                closest = hit.t;
                best_hit = Some(hit);
            }
        }

        best_hit
    }

    fn transform(&self) -> &Transform {
        &self.transform
    }

    fn material(&self) -> &Material {
        &self.material
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ray_hits_triangle() {
        let material = Material::new(
            Vec3::ONE,
            Vec3::ONE,
            32.0,
        );

        let mut mesh = PolyMesh::new(material);

        // Add vertices
        mesh.add_vertex(Vec3::new(-1.0, -1.0, 0.0));
        mesh.add_vertex(Vec3::new(1.0, -1.0, 0.0));
        mesh.add_vertex(Vec3::new(0.0, 1.0, 0.0));

        // Add normal
        mesh.add_normal(Vec3::new(0.0, 0.0, 1.0));

        // Add triangle
        mesh.add_triangle([0, 1, 2], [0, 0, 0]);

        // Make ray
        let ray = Ray::new(
            Vec3::new(0.0, 0.0, 2.0),
            Vec3::new(0.0, 0.0, -1.0),
        );

        let hit = mesh.hit(&ray, 0.001, 100.0);

        assert!(hit.is_some());

        let hit = hit.unwrap();

        assert!((hit.t - 2.0).abs() < 0.001);
        assert!((hit.n - Vec3::Z).length() < 0.001);
    }
}