
use glam::{Vec2, Vec3, Vec4};

use crate::engine::scene::resources::{Material, Mesh, Vertex};
use yaop::{convert_to_mesh, parse_obj};
use yaop::mesh::Mesh as YaopMesh;
use yaop::parser::MtlMaterial;

#[derive(Debug)]
pub struct MeshMaterialBundle {
    pub mesh: Mesh,
    pub material: Option<MtlMaterial>,
}

impl MeshMaterialBundle {
    pub fn new(mesh: Mesh, material: Option<MtlMaterial>) -> Self {
        Self { mesh, material }
    }
}

#[derive(Debug)]
pub struct LoadObjResult {
    pub models: Vec<MeshMaterialBundle>,
}

// Generate tangent vectors for a mesh.
fn generate_tangents(vertices: &mut [Vertex], indices: &[u32]) {
    let mut tangents = vec![Vec3::ZERO; vertices.len()];
    let mut bitangents = vec![Vec3::ZERO; vertices.len()];

    // Calculate tangent and bitangent for each triangle.
    for triangle in indices.chunks_exact(3) {
        let i0 = triangle[0] as usize;
        let i1 = triangle[1] as usize;
        let i2 = triangle[2] as usize;

        let v0 = &vertices[i0];
        let v1 = &vertices[i1];
        let v2 = &vertices[i2];

        // Position edges.
        let edge1 = v1.position - v0.position;
        let edge2 = v2.position - v0.position;

        // UV edges.
        let delta_uv1 = v1.tex_coords - v0.tex_coords;
        let delta_uv2 = v2.tex_coords - v0.tex_coords;

        // UV determinant.
        let determinant =
            delta_uv1.x * delta_uv2.y -
            delta_uv2.x * delta_uv1.y;

        // Avoid degenerate UV triangles.
        if determinant.abs() < 1e-8 {
            continue;
        }

        let f = 1.0 / determinant;

        // Calculate tangent.
        let tangent = (
            edge1 * delta_uv2.y -
            edge2 * delta_uv1.y
        ) * f;

        // Calculate bitangent.
        let bitangent = (
            edge2 * delta_uv1.x -
            edge1 * delta_uv2.x
        ) * f;

        // Accumulate for each vertex.
        for index in [i0, i1, i2] {
            tangents[index] += tangent;
            bitangents[index] += bitangent;
        }
    }

    // Normalize and calculate handedness.
    for (i, vertex) in vertices.iter_mut().enumerate() {
        let normal = vertex.normal.normalize();

        let mut tangent = tangents[i];

        // Gram-Schmidt orthogonalization.
        tangent = tangent - normal * normal.dot(tangent);

        // Fallback for missing or degenerate UV data.
        if tangent.length_squared() < 1e-8 {
            let axis = if normal.x.abs() < 0.9 {
                Vec3::X
            } else {
                Vec3::Y
            };

            tangent = axis.cross(normal);
        }

        tangent = tangent.normalize();

        // Determine tangent space handedness.
        let handedness = if normal.cross(tangent).dot(bitangents[i]) < 0.0 {
            -1.0
        } else {
            1.0
        };

        vertex.tangent = Vec4::new(
            tangent.x,
            tangent.y,
            tangent.z,
            handedness,
        );
    }
}

pub fn convert_mesh(mesh: &YaopMesh) -> Mesh {
    let mut vertices: Vec<Vertex> = mesh.vertices
        .iter()
        .map(|vertex| Vertex {
            position: Vec3::from_array(vertex.position),
            normal: Vec3::from_array(vertex.normal),
            tex_coords: Vec2::from_array(vertex.tex_coord),
            tangent: Vec4::ZERO,
        })
        .collect();

    let indices: Vec<u32> = mesh.indices
        .iter()
        .map(|&index| index as u32)
        .collect();

    // Generate tangent data.
    generate_tangents(&mut vertices, &indices);

    Mesh::new(vertices, indices)
}

pub struct LoadObj;

impl LoadObj {
    pub fn load_obj(
        path: &str,
    ) -> Result<LoadObjResult, Box<dyn std::error::Error>> {
        let mut result = LoadObjResult {
            models: Vec::new(),
        };

        let obj = parse_obj(path)?;
        let model = convert_to_mesh(obj);

        let material = model.materials;
        let meshes = model.meshes;

        for mesh in meshes {
            let new_mesh = convert_mesh(&mesh);

            if let Some(material_id) = mesh.material_id {
                let yaop_material = &material[material_id];

                result.models.push(
                    MeshMaterialBundle::new(
                        new_mesh,
                        Some(yaop_material.clone()),
                    )
                );
            } else {
                result.models.push(
                    MeshMaterialBundle::new(new_mesh, None)
                );
            }
        }

        Ok(result)
    }
}
