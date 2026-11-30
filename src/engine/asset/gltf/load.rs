use glam::{Mat4, Quat, Vec2, Vec3, Vec4};
use gltf::material::AlphaMode;

use crate::engine::scene::resources::{Mesh, Vertex};
use crate::engine::scene::Transform;

#[derive(Debug, Clone)]
pub struct GltfImage {
    pub name: Option<String>,

    pub width: u32,
    pub height: u32,

    pub format: gltf::image::Format,
    pub data: Vec<u8>,
}

fn bytes_to_u16(data: &[u8]) -> Vec<u16> {
    data
        .chunks_exact(2)
        .map(|bytes| u16::from_ne_bytes([bytes[0], bytes[1]]))
        .collect()
}

fn bytes_to_f32(data: &[u8]) -> Vec<f32> {
    data
        .chunks_exact(4)
        .map(|bytes| f32::from_ne_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
        .collect()
}

impl GltfImage {
    /// Convert the decoded image data to tightly packed RGBA8.
    ///
    /// glTF texture coordinates use a top-left origin, so the rows are kept in
    /// their original order. This intentionally differs from the OBJ texture
    /// loader, which flips images vertically.
    pub fn to_rgba8(&self) -> Option<Vec<u8>> {
        use image::{DynamicImage, ImageBuffer, Luma, LumaA, Rgb, Rgba};

        let width = self.width;
        let height = self.height;

        let image = match self.format {
            gltf::image::Format::R8 => DynamicImage::ImageLuma8(
                ImageBuffer::<Luma<u8>, Vec<u8>>::from_raw(
                    width,
                    height,
                    self.data.clone(),
                )?,
            ),

            gltf::image::Format::R8G8 => DynamicImage::ImageLumaA8(
                ImageBuffer::<LumaA<u8>, Vec<u8>>::from_raw(
                    width,
                    height,
                    self.data.clone(),
                )?,
            ),

            gltf::image::Format::R8G8B8 => DynamicImage::ImageRgb8(
                ImageBuffer::<Rgb<u8>, Vec<u8>>::from_raw(
                    width,
                    height,
                    self.data.clone(),
                )?,
            ),

            gltf::image::Format::R8G8B8A8 => DynamicImage::ImageRgba8(
                ImageBuffer::<Rgba<u8>, Vec<u8>>::from_raw(
                    width,
                    height,
                    self.data.clone(),
                )?,
            ),

            gltf::image::Format::R16 => DynamicImage::ImageLuma16(
                ImageBuffer::<Luma<u16>, Vec<u16>>::from_raw(
                    width,
                    height,
                    bytes_to_u16(&self.data),
                )?,
            ),

            gltf::image::Format::R16G16 => DynamicImage::ImageLumaA16(
                ImageBuffer::<LumaA<u16>, Vec<u16>>::from_raw(
                    width,
                    height,
                    bytes_to_u16(&self.data),
                )?,
            ),

            gltf::image::Format::R16G16B16 => DynamicImage::ImageRgb16(
                ImageBuffer::<Rgb<u16>, Vec<u16>>::from_raw(
                    width,
                    height,
                    bytes_to_u16(&self.data),
                )?,
            ),

            gltf::image::Format::R16G16B16A16 => DynamicImage::ImageRgba16(
                ImageBuffer::<Rgba<u16>, Vec<u16>>::from_raw(
                    width,
                    height,
                    bytes_to_u16(&self.data),
                )?,
            ),

            gltf::image::Format::R32G32B32FLOAT => DynamicImage::ImageRgb32F(
                ImageBuffer::<Rgb<f32>, Vec<f32>>::from_raw(
                    width,
                    height,
                    bytes_to_f32(&self.data),
                )?,
            ),

            gltf::image::Format::R32G32B32A32FLOAT => DynamicImage::ImageRgba32F(
                ImageBuffer::<Rgba<f32>, Vec<f32>>::from_raw(
                    width,
                    height,
                    bytes_to_f32(&self.data),
                )?,
            ),
        };

        Some(image.to_rgba8().into_raw())
    }
}
#[derive(Debug, Clone)]
pub struct GltfSampler {
    pub mag_filter: Option<TextureFilter>,
    pub min_filter: Option<TextureFilter>,

    pub wrap_s: TextureWrap,
    pub wrap_t: TextureWrap,
}

#[derive(Debug, Clone, Copy)]
pub enum TextureFilter {
    Nearest,
    Linear,

    NearestMipmapNearest,
    LinearMipmapNearest,

    NearestMipmapLinear,
    LinearMipmapLinear,
}

#[derive(Debug, Clone, Copy)]
pub enum TextureWrap {
    ClampToEdge,
    MirroredRepeat,
    Repeat,
}

#[derive(Debug, Clone)]
pub struct GltfTexture {
    pub name: Option<String>,

    /// Index of the image source
    pub source: usize,

    /// Index of the sampler
    pub sampler: Option<usize>,
}

#[derive(Debug, Clone)]
pub struct GltfMaterial {
    pub name: Option<String>,

    pub base_color_factor: Vec4,
    pub metallic_factor: f32,
    pub roughness_factor: f32,

    pub base_color_texture: Option<usize>,
    pub metallic_roughness_texture: Option<usize>,
    pub normal_texture: Option<usize>,
    pub occlusion_texture: Option<usize>,
    pub emissive_texture: Option<usize>,

    pub normal_scale: f32,

    pub occlusion_strength: f32,

    pub emissive_factor: Vec3,

    pub alpha_mode: AlphaMode,
    pub alpha_cutoff: f32,
    pub double_sided: bool,
}
impl Default for GltfMaterial {
    fn default() -> Self {
        Self {
            name: None,

            base_color_factor: Vec4::ONE,
            metallic_factor: 1.0,
            roughness_factor: 1.0,

            base_color_texture: None,
            metallic_roughness_texture: None,
            normal_texture: None,
            occlusion_texture: None,
            emissive_texture: None,

            normal_scale: 1.0,
            occlusion_strength: 1.0,

            emissive_factor: Vec3::ZERO,

            alpha_mode: AlphaMode::Opaque,
            alpha_cutoff: 0.5,
            double_sided: false,
        }
    }
}
#[derive(Debug, Clone)]
pub struct GltfPrimitive {
    /// Engine-ready mesh data.
    pub mesh: Mesh,

    /// Index into [`GltfAsset::materials`].
    pub material: Option<usize>,

    /// Original glTF primitive mode. Only triangle-based modes are loaded.
    pub mode: gltf::mesh::Mode,
}

#[derive(Debug, Clone)]
pub struct GltfMesh {
    pub name: Option<String>,
    pub primitives: Vec<GltfPrimitive>,
}

#[derive(Debug, Clone)]
pub struct GltfNode {
    pub name: Option<String>,

    /// Local transform relative to the parent node.
    pub transform: Transform,

    /// Index into [`GltfAsset::meshes`].
    pub mesh: Option<usize>,

    /// Indices into [`GltfAsset::nodes`].
    pub children: Vec<usize>,
}

#[derive(Debug, Clone)]
pub struct GltfScene {
    pub name: Option<String>,

    /// Root node indices into [`GltfAsset::nodes`].
    pub nodes: Vec<usize>,
}

#[derive(Debug)]
pub struct GltfAsset {
    pub images: Vec<GltfImage>,
    pub samplers: Vec<GltfSampler>,
    pub textures: Vec<GltfTexture>,
    pub materials: Vec<GltfMaterial>,
    pub meshes: Vec<GltfMesh>,
    pub nodes: Vec<GltfNode>,
    pub scenes: Vec<GltfScene>,
    pub default_scene: Option<usize>,
}

fn convert_transform(transform: gltf::scene::Transform) -> Transform {
    match transform {
        gltf::scene::Transform::Matrix { matrix } => {
            let (scale, rotation, position) =
                Mat4::from_cols_array_2d(&matrix).to_scale_rotation_translation();

            Transform {
                position,
                rotation,
                scale,
            }
        }

        gltf::scene::Transform::Decomposed {
            translation,
            rotation,
            scale,
        } => Transform {
            position: Vec3::from_array(translation),
            rotation: Quat::from_xyzw(
                rotation[0],
                rotation[1],
                rotation[2],
                rotation[3],
            ),
            scale: Vec3::from_array(scale),
        },
    }
}

/// Build vertex normals by averaging the normals of the adjacent triangles.
fn generate_normals(vertices: &mut [Vertex], indices: &[u32]) {
    for vertex in vertices.iter_mut() {
        vertex.normal = Vec3::ZERO;
    }

    for triangle in indices.chunks_exact(3) {
        let i0 = triangle[0] as usize;
        let i1 = triangle[1] as usize;
        let i2 = triangle[2] as usize;

        if i0 >= vertices.len() || i1 >= vertices.len() || i2 >= vertices.len() {
            continue;
        }

        let edge1 = vertices[i1].position - vertices[i0].position;
        let edge2 = vertices[i2].position - vertices[i0].position;

        let normal = edge1.cross(edge2);

        for index in [i0, i1, i2] {
            vertices[index].normal += normal;
        }
    }

    for vertex in vertices.iter_mut() {
        vertex.normal = if vertex.normal.length_squared() > 1e-8 {
            vertex.normal.normalize()
        } else {
            Vec3::Y
        };
    }
}

/// Generate tangent vectors for a mesh.
fn generate_tangents(vertices: &mut [Vertex], indices: &[u32]) {
    let mut tangents = vec![Vec3::ZERO; vertices.len()];
    let mut bitangents = vec![Vec3::ZERO; vertices.len()];

    for triangle in indices.chunks_exact(3) {
        let i0 = triangle[0] as usize;
        let i1 = triangle[1] as usize;
        let i2 = triangle[2] as usize;

        if i0 >= vertices.len() || i1 >= vertices.len() || i2 >= vertices.len() {
            continue;
        }

        let v0 = &vertices[i0];
        let v1 = &vertices[i1];
        let v2 = &vertices[i2];

        let edge1 = v1.position - v0.position;
        let edge2 = v2.position - v0.position;

        let delta_uv1 = v1.tex_coords - v0.tex_coords;
        let delta_uv2 = v2.tex_coords - v0.tex_coords;

        let determinant =
            delta_uv1.x * delta_uv2.y -
            delta_uv2.x * delta_uv1.y;

        if determinant.abs() < 1e-8 {
            continue;
        }

        let f = 1.0 / determinant;

        let tangent = (
            edge1 * delta_uv2.y -
            edge2 * delta_uv1.y
        ) * f;

        let bitangent = (
            edge2 * delta_uv1.x -
            edge1 * delta_uv2.x
        ) * f;

        for index in [i0, i1, i2] {
            tangents[index] += tangent;
            bitangents[index] += bitangent;
        }
    }

    for (i, vertex) in vertices.iter_mut().enumerate() {
        let normal = vertex.normal.normalize();

        let mut tangent = tangents[i];

        // Gram-Schmidt orthogonalization.
        tangent = tangent - normal * normal.dot(tangent);

        if tangent.length_squared() < 1e-8 {
            let axis = if normal.x.abs() < 0.9 {
                Vec3::X
            } else {
                Vec3::Y
            };

            tangent = axis.cross(normal);
        }

        tangent = tangent.normalize();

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

fn triangle_strip_to_triangles(indices: &[u32]) -> Vec<u32> {
    if indices.len() < 3 {
        return Vec::new();
    }

    let mut triangles = Vec::with_capacity((indices.len() - 2) * 3);

    for i in 0..indices.len() - 2 {
        // A triangle strip alternates winding order every triangle.
        if i % 2 == 0 {
            triangles.extend_from_slice(&[indices[i], indices[i + 1], indices[i + 2]]);
        } else {
            triangles.extend_from_slice(&[indices[i + 1], indices[i], indices[i + 2]]);
        }
    }

    triangles
}

fn triangle_fan_to_triangles(indices: &[u32]) -> Vec<u32> {
    if indices.len() < 3 {
        return Vec::new();
    }

    let mut triangles = Vec::with_capacity((indices.len() - 2) * 3);

    for i in 1..indices.len() - 1 {
        triangles.extend_from_slice(&[indices[0], indices[i], indices[i + 1]]);
    }

    triangles
}

/// Load a single glTF primitive into an engine mesh.
///
/// Returns `None` for primitive modes that cannot be represented by the
/// engine's triangle mesh (points and lines) or for primitives without
/// positions.
fn load_primitive(
    primitive: &gltf::Primitive,
    buffers: &[gltf::buffer::Data],
) -> Option<GltfPrimitive> {
    let mode = primitive.mode();

    if !matches!(
        mode,
        gltf::mesh::Mode::Triangles
            | gltf::mesh::Mode::TriangleStrip
            | gltf::mesh::Mode::TriangleFan
    ) {
        return None;
    }

    let reader = primitive.reader(|buffer| {
        buffers
            .get(buffer.index())
            .map(|data| data.0.as_slice())
    });

    let positions: Vec<[f32; 3]> = reader.read_positions()?.collect();

    if positions.is_empty() {
        return None;
    }

    let normals: Vec<[f32; 3]> = reader
        .read_normals()
        .map(|normals| normals.collect())
        .unwrap_or_default();

    let tex_coords: Vec<[f32; 2]> = reader
        .read_tex_coords(0)
        .map(|tex_coords| tex_coords.into_f32().collect())
        .unwrap_or_default();

    let tangents: Vec<[f32; 4]> = reader
        .read_tangents()
        .map(|tangents| tangents.collect())
        .unwrap_or_default();

    let vertex_count = positions.len() as u32;

    let mut indices: Vec<u32> = reader
        .read_indices()
        .map(|indices| indices.into_u32().collect())
        .unwrap_or_else(|| (0..vertex_count).collect());

    // Drop any out-of-range indices so Mesh::new cannot panic.
    indices.retain(|&index| index < vertex_count);

    let indices = match mode {
        gltf::mesh::Mode::TriangleStrip => triangle_strip_to_triangles(&indices),
        gltf::mesh::Mode::TriangleFan => triangle_fan_to_triangles(&indices),
        _ => indices,
    };

    if indices.is_empty() {
        return None;
    }

    let mut vertices: Vec<Vertex> = positions
        .iter()
        .enumerate()
        .map(|(index, position)| Vertex {
            position: Vec3::from_array(*position),

            normal: normals
                .get(index)
                .map(|normal| Vec3::from_array(*normal))
                .unwrap_or(Vec3::ZERO),

            tex_coords: tex_coords
                .get(index)
                .map(|tex_coords| Vec2::from_array(*tex_coords))
                .unwrap_or(Vec2::ZERO),

            tangent: tangents
                .get(index)
                .map(|tangent| Vec4::from_array(*tangent))
                .unwrap_or(Vec4::ZERO),
        })
        .collect();

    // glTF does not require normals or tangents to be present.
    if normals.len() != vertices.len() {
        generate_normals(&mut vertices, &indices);
    }

    if tangents.len() != vertices.len() {
        generate_tangents(&mut vertices, &indices);
    }

    Some(GltfPrimitive {
        mesh: Mesh::new(vertices, indices),
        material: primitive.material().index(),
        mode,
    })
}

pub struct GLTF;

impl GLTF {
    pub fn load_gltf(path: &str) -> Result<GltfAsset, Box<dyn std::error::Error>> {
        let (document, buffers, images) = gltf::import(path)?;

        // -------------------------
        // Images
        // -------------------------

        let images: Vec<GltfImage> = document
            .images()
            .zip(images)
            .map(|(image, data)| {
                GltfImage {
                    name: image.name().map(String::from),
                    width: data.width,
                    height: data.height,
                    format: data.format,
                    data: data.pixels,
                }
            })
            .collect();

        // -------------------------
        // Samplers
        // -------------------------

        let samplers: Vec<GltfSampler> = document
            .samplers()
            .map(|sampler| {
                GltfSampler {
                    mag_filter: sampler.mag_filter().map(|filter| {
                        match filter {
                            gltf::texture::MagFilter::Nearest => TextureFilter::Nearest,
                            gltf::texture::MagFilter::Linear => TextureFilter::Linear,
                        }
                    }),

                    min_filter: sampler.min_filter().map(|filter| {
                        match filter {
                            gltf::texture::MinFilter::Nearest => TextureFilter::Nearest,
                            gltf::texture::MinFilter::Linear => TextureFilter::Linear,
                            gltf::texture::MinFilter::NearestMipmapNearest => {
                                TextureFilter::NearestMipmapNearest
                            }
                            gltf::texture::MinFilter::LinearMipmapNearest => {
                                TextureFilter::LinearMipmapNearest
                            }
                            gltf::texture::MinFilter::NearestMipmapLinear => {
                                TextureFilter::NearestMipmapLinear
                            }
                            gltf::texture::MinFilter::LinearMipmapLinear => {
                                TextureFilter::LinearMipmapLinear
                            }
                        }
                    }),

                    wrap_s: match sampler.wrap_s() {
                        gltf::texture::WrappingMode::ClampToEdge => TextureWrap::ClampToEdge,
                        gltf::texture::WrappingMode::MirroredRepeat => TextureWrap::MirroredRepeat,
                        gltf::texture::WrappingMode::Repeat => TextureWrap::Repeat,
                    },

                    wrap_t: match sampler.wrap_t() {
                        gltf::texture::WrappingMode::ClampToEdge => TextureWrap::ClampToEdge,
                        gltf::texture::WrappingMode::MirroredRepeat => TextureWrap::MirroredRepeat,
                        gltf::texture::WrappingMode::Repeat => TextureWrap::Repeat,
                    },
                }
            })
            .collect();

        // -------------------------
        // Textures
        // -------------------------

        let textures: Vec<GltfTexture> = document
            .textures()
            .map(|texture| {
                GltfTexture {
                    name: texture.name().map(String::from),
                    source: texture.source().index(),
                    sampler: texture.sampler().index(),
                }
            })
            .collect();

        // -------------------------
        // Materials
        // -------------------------

        let materials: Vec<GltfMaterial> = document
            .materials()
            .map(|material| {
                let pbr = material.pbr_metallic_roughness();

                // KHR_materials_pbrSpecularGlossiness predates the standard
                // metallic-roughness model. Prefer it when present: diffuse
                // maps become base-color maps, and glossiness is the inverse
                // of the roughness used by this renderer.
                let specular_glossiness = material.pbr_specular_glossiness();

                let (
                    base_color_factor,
                    metallic_factor,
                    roughness_factor,
                    base_color_texture,
                ) = if let Some(specular_glossiness) = specular_glossiness {
                    (
                        Vec4::from_array(specular_glossiness.diffuse_factor()),
                        0.0,
                        1.0 - specular_glossiness.glossiness_factor(),
                        specular_glossiness
                            .diffuse_texture()
                            .map(|info| info.texture().index()),
                    )
                } else {
                    (
                        Vec4::from_array(pbr.base_color_factor()),
                        pbr.metallic_factor(),
                        pbr.roughness_factor(),
                        pbr.base_color_texture().map(|info| info.texture().index()),
                    )
                };

                GltfMaterial {
                    name: material.name().map(String::from),

                    base_color_factor,

                    metallic_factor,
                    roughness_factor,

                    base_color_texture,

                    metallic_roughness_texture: pbr
                        .metallic_roughness_texture()
                        .map(|info| info.texture().index()),

                    normal_texture: material
                        .normal_texture()
                        .map(|info| info.texture().index()),

                    occlusion_texture: material
                        .occlusion_texture()
                        .map(|info| info.texture().index()),

                    emissive_texture: material
                        .emissive_texture()
                        .map(|info| info.texture().index()),

                    normal_scale: material
                        .normal_texture()
                        .map(|info| info.scale())
                        .unwrap_or(1.0),

                    occlusion_strength: material
                        .occlusion_texture()
                        .map(|info| info.strength())
                        .unwrap_or(1.0),

                    emissive_factor: Vec3::from_array(
                        material.emissive_factor()
                    ),

                    alpha_mode: material.alpha_mode(),

                    alpha_cutoff: material
                        .alpha_cutoff()
                        .unwrap_or(0.5),

                    double_sided: material.double_sided(),
                }
            })
            .collect();

        // -------------------------
        // Meshes
        // -------------------------

        let meshes: Vec<GltfMesh> = document
            .meshes()
            .map(|mesh| {
                let primitives = mesh
                    .primitives()
                    .filter_map(|primitive| load_primitive(&primitive, &buffers))
                    .collect();

                GltfMesh {
                    name: mesh.name().map(String::from),
                    primitives,
                }
            })
            .collect();

        // -------------------------
        // Nodes
        // -------------------------

        let nodes: Vec<GltfNode> = document
            .nodes()
            .map(|node| {
                GltfNode {
                    name: node.name().map(String::from),
                    transform: convert_transform(node.transform()),
                    mesh: node.mesh().map(|mesh| mesh.index()),
                    children: node
                        .children()
                        .map(|child| child.index())
                        .collect(),
                }
            })
            .collect();

        // -------------------------
        // Scenes
        // -------------------------

        let scenes: Vec<GltfScene> = document
            .scenes()
            .map(|scene| {
                GltfScene {
                    name: scene.name().map(String::from),
                    nodes: scene
                        .nodes()
                        .map(|node| node.index())
                        .collect(),
                }
            })
            .collect();

        let default_scene = document.default_scene().map(|scene| scene.index());

        Ok(GltfAsset {
            images,
            samplers,
            textures,
            materials,
            meshes,
            nodes,
            scenes,
            default_scene,
        })
    }
}





