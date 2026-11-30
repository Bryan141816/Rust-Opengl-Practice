use crate::engine::asset::gltf::{GltfAsset, GltfMaterial, GltfNode};
use crate::engine::scene::components::MeshInstance;
use crate::engine::scene::resources::{
    AlphaMode, Material, MaterialHandle, MaterialTexture, MeshHandle,
};
use crate::engine::scene::{Component, NodeId, Scene, Transform};
use crate::engine::shader::ShaderId;
use crate::engine::texture::TextureHandle;

pub struct GltfConverter;

impl GltfConverter {
    /// Convert a glTF material into an engine material.
    ///
    /// `resolve_texture` maps a glTF texture index to an uploaded engine
    /// texture handle.
    pub fn convert_material<F>(
        source: &GltfMaterial,
        mut resolve_texture: F,
    ) -> Material
    where
        F: FnMut(usize) -> Option<TextureHandle>,
    {
        fn texture<F>(
            index: Option<usize>,
            resolve_texture: &mut F,
        ) -> Option<MaterialTexture>
        where
            F: FnMut(usize) -> Option<TextureHandle>,
        {
            index
                .and_then(|index| resolve_texture(index))
                .map(|texture| MaterialTexture {
                    texture,
                    tex_coord: 0,
                })
        }

        Material {
            base_color: source.base_color_factor,
            base_color_texture: texture(
                source.base_color_texture,
                &mut resolve_texture,
            ),

            metallic: source.metallic_factor,
            roughness: source.roughness_factor,
            metallic_roughness_texture: texture(
                source.metallic_roughness_texture,
                &mut resolve_texture,
            ),

            normal_texture: texture(
                source.normal_texture,
                &mut resolve_texture,
            ),
            normal_scale: source.normal_scale,

            occlusion_texture: texture(
                source.occlusion_texture,
                &mut resolve_texture,
            ),
            occlusion_strength: source.occlusion_strength,

            emissive_factor: source.emissive_factor,
            emissive_texture: texture(
                source.emissive_texture,
                &mut resolve_texture,
            ),

            alpha_mode: match source.alpha_mode {
                gltf::material::AlphaMode::Opaque => AlphaMode::Opaque,
                gltf::material::AlphaMode::Mask => AlphaMode::Mask,
                gltf::material::AlphaMode::Blend => AlphaMode::Blend,
            },
            alpha_cutoff: source.alpha_cutoff,
            double_sided: source.double_sided,
        }
    }
}

/// A converted glTF node ready to be instantiated into an engine [`Scene`].
#[derive(Debug, Clone)]
pub struct GltfNodeInstance {
    pub name: String,
    pub transform: Transform,

    /// Mesh and material handles for every primitive attached to this node.
    pub meshes: Vec<(MeshHandle, MaterialHandle)>,

    pub children: Vec<GltfNodeInstance>,
}

impl GltfNodeInstance {
    /// Recursively insert this node and its children into `scene`.
    pub fn instantiate(
        &self,
        scene: &mut Scene,
        parent: NodeId,
        shader: ShaderId,
    ) -> NodeId {
        let node_id = scene.insert_node(self.name.clone(), Some(parent));
        scene.update_transform(node_id, self.transform.clone());

        for (mesh, material) in &self.meshes {
            scene.insert_component(
                node_id,
                Component::mesh(
                    self.name.clone(),
                    MeshInstance::new(*mesh, *material),
                    shader,
                ),
            );
        }

        for child in &self.children {
            child.instantiate(scene, node_id, shader);
        }

        node_id
    }
}

/// Engine-side representation of a loaded glTF scene.
#[derive(Debug, Clone)]
pub struct GltfModel {
    pub name: Option<String>,
    pub roots: Vec<GltfNodeInstance>,
}

impl GltfModel {
    /// Build the engine-side hierarchy from a loaded glTF asset and the
    /// per-mesh handles created by the engine.
    pub fn from_asset(
        asset: &GltfAsset,
        mesh_handles: &[Vec<(MeshHandle, MaterialHandle)>],
    ) -> Self {
        let scene_index = asset.default_scene.or_else(|| {
            if asset.scenes.is_empty() {
                None
            } else {
                Some(0)
            }
        });

        let roots: Vec<usize> = match scene_index
            .and_then(|index| asset.scenes.get(index))
        {
            Some(scene) => scene.nodes.clone(),

            // A document without scenes: use every node that is not a child.
            None => {
                let mut is_child = vec![false; asset.nodes.len()];

                for node in &asset.nodes {
                    for &child in &node.children {
                        if let Some(is_child) = is_child.get_mut(child) {
                            *is_child = true;
                        }
                    }
                }

                (0..asset.nodes.len())
                    .filter(|&index| !is_child[index])
                    .collect()
            }
        };

        let mut visiting = vec![false; asset.nodes.len()];

        let roots = roots
            .iter()
            .filter_map(|&index| {
                build_node(&asset.nodes, mesh_handles, index, &mut visiting)
            })
            .collect();

        Self {
            name: scene_index
                .and_then(|index| asset.scenes.get(index))
                .and_then(|scene| scene.name.clone()),
            roots,
        }
    }

    /// Insert the whole glTF hierarchy under `parent`.
    ///
    /// Returns the ids of the instantiated root nodes.
    pub fn instantiate(
        &self,
        scene: &mut Scene,
        parent: NodeId,
        shader: ShaderId,
    ) -> Vec<NodeId> {
        self.roots
            .iter()
            .map(|root| root.instantiate(scene, parent, shader))
            .collect()
    }
}

fn build_node(
    nodes: &[GltfNode],
    mesh_handles: &[Vec<(MeshHandle, MaterialHandle)>],
    index: usize,
    visiting: &mut [bool],
) -> Option<GltfNodeInstance> {
    let node = nodes.get(index)?;

    // Guard against malformed files with cyclic node references.
    if visiting.get(index).copied().unwrap_or(true) {
        return None;
    }

    visiting[index] = true;

    let children = node
        .children
        .iter()
        .filter_map(|&child| {
            build_node(nodes, mesh_handles, child, visiting)
        })
        .collect();

    visiting[index] = false;

    Some(GltfNodeInstance {
        name: node
            .name
            .clone()
            .unwrap_or_else(|| format!("GltfNode {}", index)),

        transform: node.transform.clone(),

        meshes: node
            .mesh
            .and_then(|mesh_index| mesh_handles.get(mesh_index))
            .cloned()
            .unwrap_or_default(),

        children,
    })
}

