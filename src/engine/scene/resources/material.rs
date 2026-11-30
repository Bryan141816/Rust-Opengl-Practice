use glam::{Vec3, Vec4};
use crate::engine::{
    shader::ShaderId,
    texture::TextureHandle,
};
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct MaterialHandle(pub u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlphaMode {
    Opaque,
    Mask,
    Blend,
}

#[derive(Debug, Clone)]
pub struct MaterialTexture {
    pub texture: TextureHandle,
    pub tex_coord: u32,
}

#[derive(Debug, Clone)]
pub struct Material {
    // Base color
    pub base_color: Vec4,
    pub base_color_texture: Option<MaterialTexture>,

    // Metallic-Roughness
    pub metallic: f32,
    pub roughness: f32,
    pub metallic_roughness_texture: Option<MaterialTexture>,

    // Normal mapping
    pub normal_texture: Option<MaterialTexture>,
    pub normal_scale: f32,

    // Ambient occlusion
    pub occlusion_texture: Option<MaterialTexture>,
    pub occlusion_strength: f32,

    // Emission
    pub emissive_factor: Vec3,
    pub emissive_texture: Option<MaterialTexture>,

    // Rendering properties
    pub alpha_mode: AlphaMode,
    pub alpha_cutoff: f32,
    pub double_sided: bool,
}
impl Material {
    pub fn new() -> Self {
        Self {
            base_color: Vec4::ONE,
            base_color_texture: None,

            metallic: 0.0,
            roughness: 0.5,
            metallic_roughness_texture: None,

            normal_texture: None,
            normal_scale: 1.0,

            occlusion_texture: None,
            occlusion_strength: 1.0,

            emissive_factor: Vec3::ZERO,
            emissive_texture: None,

            alpha_mode: AlphaMode::Opaque,
            alpha_cutoff: 0.5,
            double_sided: false,
        }
    }
}