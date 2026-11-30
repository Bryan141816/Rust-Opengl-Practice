
use glam::{Vec2, Vec3, Vec4};
use crate::engine::scene::resources::{Mesh, Vertex};

#[allow(dead_code)]
pub enum Primitive {
    Cube {
        size: f32,
    },
    Sphere {
        radius: f32,
        sectors: u32,
        stacks: u32,
    },
    Plane {
        width: f32,
        height: f32,
    },
}

impl Primitive {
    pub fn generate(&self) -> Mesh {
        match self {
            Primitive::Cube { size } => {
                let mut vertices = Vec::new();
                let mut indices = Vec::new();

                let faces = [
                    (
                        Vec3::Z,
                        [
                            Vec3::new(-*size, -*size, *size),
                            Vec3::new(*size, -*size, *size),
                            Vec3::new(*size, *size, *size),
                            Vec3::new(-*size, *size, *size),
                        ],
                    ),
                    (
                        -Vec3::Z,
                        [
                            Vec3::new(*size, -*size, -*size),
                            Vec3::new(-*size, -*size, -*size),
                            Vec3::new(-*size, *size, -*size),
                            Vec3::new(*size, *size, -*size),
                        ],
                    ),
                    (
                        -Vec3::X,
                        [
                            Vec3::new(-*size, -*size, -*size),
                            Vec3::new(-*size, -*size, *size),
                            Vec3::new(-*size, *size, *size),
                            Vec3::new(-*size, *size, -*size),
                        ],
                    ),
                    (
                        Vec3::X,
                        [
                            Vec3::new(*size, -*size, *size),
                            Vec3::new(*size, -*size, -*size),
                            Vec3::new(*size, *size, -*size),
                            Vec3::new(*size, *size, *size),
                        ],
                    ),
                    (
                        Vec3::Y,
                        [
                            Vec3::new(-*size, *size, *size),
                            Vec3::new(*size, *size, *size),
                            Vec3::new(*size, *size, -*size),
                            Vec3::new(-*size, *size, -*size),
                        ],
                    ),
                    (
                        -Vec3::Y,
                        [
                            Vec3::new(-*size, -*size, -*size),
                            Vec3::new(*size, -*size, -*size),
                            Vec3::new(*size, -*size, *size),
                            Vec3::new(-*size, -*size, *size),
                        ],
                    ),
                ];

                let face_uvs = [
                    Vec2::new(0.0, 0.0),
                    Vec2::new(1.0, 0.0),
                    Vec2::new(1.0, 1.0),
                    Vec2::new(0.0, 1.0),
                ];

                for (normal, corners) in faces {
                    let base_index = vertices.len() as u32;

                    // Calculate tangent from increasing U.
                    let tangent = (corners[1] - corners[0]).normalize();

                    // Calculate handedness using increasing V.
                    let bitangent = corners[3] - corners[0];

                    let handedness = if normal.cross(tangent).dot(bitangent) < 0.0 {
                        -1.0
                    } else {
                        1.0
                    };

                    let tangent = Vec4::new(
                        tangent.x,
                        tangent.y,
                        tangent.z,
                        handedness,
                    );

                    for (i, position) in corners.into_iter().enumerate() {
                        vertices.push(Vertex {
                            position,
                            normal,
                            tex_coords: face_uvs[i],
                            tangent,
                        });
                    }

                    indices.extend_from_slice(&[
                        base_index,
                        base_index + 1,
                        base_index + 2,

                        base_index,
                        base_index + 2,
                        base_index + 3,
                    ]);
                }

                Mesh::new(vertices, indices)
            }

            Primitive::Sphere {
                radius,
                sectors,
                stacks,
            } => {
                assert!(*sectors >= 3, "Sphere needs at least 3 sectors");
                assert!(*stacks >= 2, "Sphere needs at least 2 stacks");

                let mut vertices = Vec::new();
                let mut indices = Vec::new();

                for i in 0..=*stacks {
                    let stack_angle = std::f32::consts::PI / 2.0
                        - i as f32 * std::f32::consts::PI / *stacks as f32;

                    let xy = *radius * stack_angle.cos();
                    let z = *radius * stack_angle.sin();

                    for j in 0..=*sectors {
                        let sector_angle = j as f32
                            * 2.0
                            * std::f32::consts::PI
                            / *sectors as f32;

                        let cos_theta = sector_angle.cos();
                        let sin_theta = sector_angle.sin();

                        let x = xy * cos_theta;
                        let y = xy * sin_theta;

                        let position = Vec3::new(x, y, z);
                        let normal = position.normalize();

                        let u = j as f32 / *sectors as f32;
                        let v = i as f32 / *stacks as f32;

                        let tex_coords = Vec2::new(u, v);

                        // Derivative along increasing U.
                        let tangent = Vec3::new(
                            -sin_theta,
                            cos_theta,
                            0.0,
                        ).normalize();

                        // Increasing V moves from north to south.
                        // This sphere UV orientation has negative handedness.
                        let tangent = Vec4::new(
                            tangent.x,
                            tangent.y,
                            tangent.z,
                            -1.0,
                        );

                        vertices.push(Vertex {
                            position,
                            normal,
                            tex_coords,
                            tangent,
                        });
                    }
                }

                for i in 0..*stacks {
                    let k1 = i * (*sectors + 1);
                    let k2 = k1 + *sectors + 1;

                    for j in 0..*sectors {
                        if i != 0 {
                            indices.push((k1 + j) as u32);
                            indices.push((k2 + j) as u32);
                            indices.push((k1 + j + 1) as u32);
                        }

                        if i != *stacks - 1 {
                            indices.push((k1 + j + 1) as u32);
                            indices.push((k2 + j) as u32);
                            indices.push((k2 + j + 1) as u32);
                        }
                    }
                }

                Mesh::new(vertices, indices)
            }

            Primitive::Plane { width, height } => {
                let half_width = *width / 2.0;
                let half_height = *height / 2.0;

                let normal = Vec3::Y;

                // Increasing U follows positive X.
                // Increasing V follows positive Z.
                let tangent = Vec4::new(
                    1.0, 0.0, 0.0, -1.0,
                );

                let vertices = vec![
                    Vertex {
                        position: Vec3::new(-half_width, 0.0, -half_height),
                        normal,
                        tex_coords: Vec2::new(0.0, 0.0),
                        tangent,
                    },
                    Vertex {
                        position: Vec3::new(-half_width, 0.0, half_height),
                        normal,
                        tex_coords: Vec2::new(0.0, 1.0),
                        tangent,
                    },
                    Vertex {
                        position: Vec3::new(half_width, 0.0, half_height),
                        normal,
                        tex_coords: Vec2::new(1.0, 1.0),
                        tangent,
                    },
                    Vertex {
                        position: Vec3::new(half_width, 0.0, -half_height),
                        normal,
                        tex_coords: Vec2::new(1.0, 0.0),
                        tangent,
                    },
                ];

                let indices = vec![
                    0, 1, 2,
                    0, 2, 3,
                ];

                Mesh::new(vertices, indices)
            }
        }
    }
}
