
use glam::{Vec3, Vec4};
use yaop::parser::MtlMaterial;

use crate::engine::scene::resources::{Material, AlphaMode, MaterialTexture};
use crate::engine::texture::TextureHandle;


pub struct MtlConverter;

impl MtlConverter {
    /// Convert MTL shininess (Ns) to PBR roughness.
    pub fn shininess_to_roughness(shininess: f32) -> f32 {
        let ns = shininess.max(0.0);

        (2.0 / (ns + 2.0)).sqrt().clamp(0.0, 1.0)
    }

    /// Convert MTL dissolve (d) and transparency (Tr)
    /// into alpha.
    pub fn get_alpha(material: &MtlMaterial) -> f32 {
        if let Some(dissolve) = material.dissolve {
            dissolve.clamp(0.0, 1.0)
        } else if let Some(transparency) = material.transparency {
            (1.0 - transparency).clamp(0.0, 1.0)
        } else {
            1.0
        }
    }

    /// Convert an MTL material into a PBR material.
    ///
    /// The texture resolver converts an MTL texture path
    /// into an engine TextureHandle.
    pub fn convert<F>(
        source: &MtlMaterial,
        mut resolve_texture: F,
    ) -> Material
    where
        F: FnMut(&str) -> Option<TextureHandle>,
    {
        let diffuse = source.diffuse.unwrap_or([1.0, 1.0, 1.0]);

        let alpha = Self::get_alpha(source);

        let base_color = Vec4::new(
            diffuse[0],
            diffuse[1],
            diffuse[2],
            alpha,
        );

        let roughness = source
            .shininess
            .map(Self::shininess_to_roughness)
            .unwrap_or(1.0);

        // MTL specular does not reliably indicate metallicness.
        // Default to dielectric.
        let metallic = 0.0;

        let mut material = Material {
            base_color,
            base_color_texture: None,

            metallic,
            roughness,
            metallic_roughness_texture: None,

            normal_texture: None,
            normal_scale: 1.0,

            occlusion_texture: None,
            occlusion_strength: 1.0,

            emissive_factor: Vec3::from_array(
                source.emissive.unwrap_or([0.0, 0.0, 0.0])
            ),
            emissive_texture: None,

            alpha_mode: if alpha < 1.0 {
                AlphaMode::Blend
            } else {
                AlphaMode::Opaque
            },

            alpha_cutoff: 0.5,
            double_sided: false,
        };

        // Diffuse texture -> Base color texture
        if let Some(path) = &source.diffuse_map {
            material.base_color_texture = resolve_texture(path)
                .map(|texture| MaterialTexture {
                    texture,
                    tex_coord: 0,
                });
        }

        // Emissive texture
        if let Some(path) = &source.emissive_map {
            material.emissive_texture = resolve_texture(path)
                .map(|texture| MaterialTexture {
                    texture,
                    tex_coord: 0,
                });
        }

        // NOTE:
        // bump_map is not necessarily a tangent-space normal map.
        // Do not automatically assign it as a normal texture.
        // It may require height-to-normal conversion.

        material
    }
}
