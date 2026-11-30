

use std::path::Path;

use crate::engine::asset::AssetManager;
use crate::engine::backend::factory::create_backend;
use crate::engine::config::EngineConfig;
use crate::engine::converters::{GltfConverter, GltfModel, MtlConverter};
use crate::engine::scene::resources::{Material, MaterialHandle, MeshHandle};
use crate::engine::texture::TextureFormat;
use super::window::Window;
use super::backend::renderer::Renderer;
use super::scene::{NodeId, Scene};
use super::shader::{ShaderId, ShaderSource};
use super::texture::{Texture, TextureHandle};
use super::time::Time;
use super::application::Application;
use crate::engine::primitive::Primitive;
use crate::engine::asset::obj::LoadObj;
use crate::engine::asset::gltf::GLTF;
pub struct Engine {
    pub window: Box<dyn Window>,
    renderer: Box<dyn Renderer>,
    time: Time,
    assets: AssetManager
}

impl  Engine {
    pub fn new(config: &EngineConfig) -> Self {
        let backend = create_backend(&config);

        Self {
            window: backend.window,
            renderer: backend.renderer,
            time: Time::new(),
            assets: AssetManager::new()
        }
    }
}
impl Engine {
    pub fn run<A:Application>(&mut self, mut app:A, mut scene: Scene) {

        while !self.window.should_close() {
            self.time.update();

            
            self.window.poll_events();

            app.update(
                &mut scene,
                self.window.as_mut(),
                &self.time
            );

            self.renderer.begin_frame();
            self.renderer.render(&scene, &self.assets);

            self.window.swap_buffers();
        }
        self.renderer.destroy();
    }
}
impl Engine {
    pub fn create_mesh(&mut self, primitive: Primitive) -> MeshHandle {
        let mesh = primitive.generate();
        
        let (handle, mesh) = self.assets.add_mesh(mesh);
        self.renderer.upload_mesh(handle, mesh);
        handle
    }
    /// Load a glTF/GLB file and convert its resources and node hierarchy into
    /// engine-ready data.
    ///
    /// The returned [`GltfModel`] can be instantiated into one or more scenes
    /// with [`GltfModel::instantiate`].
    pub fn load_gltf(
        &mut self,
        path: &str,
    ) -> Result<GltfModel, Box<dyn std::error::Error>> {
        let asset = GLTF::load_gltf(path)?;

        // -------------------------
        // Textures
        // -------------------------

        let mut texture_handles: Vec<Option<TextureHandle>> =
            Vec::with_capacity(asset.textures.len());

        for texture in &asset.textures {
            let handle = asset
                .images
                .get(texture.source)
                .and_then(|image| {
                    image.to_rgba8().map(|data| Texture {
                        width: image.width,
                        height: image.height,
                        data,
                        format: TextureFormat::Rgba8,
                    })
                })
                .map(|texture| {
                    let (handle, texture) = self.assets.add_texture(texture);
                    self.renderer.upload_texture(handle, texture);
                    handle
                });

            texture_handles.push(handle);
        }

        // -------------------------
        // Materials
        // -------------------------

        let mut material_handles = Vec::with_capacity(asset.materials.len());

        for material in &asset.materials {
            let material = GltfConverter::convert_material(
                material,
                |texture_index| {
                    texture_handles
                        .get(texture_index)
                        .copied()
                        .flatten()
                },
            );

            material_handles.push(self.assets.add_material(material));
        }

        let default_material = self.assets.add_material(Material::new());

        // -------------------------
        // Meshes
        // -------------------------

        let mut mesh_handles: Vec<Vec<(MeshHandle, MaterialHandle)>> =
            Vec::with_capacity(asset.meshes.len());

        for mesh in &asset.meshes {
            let mut primitives = Vec::with_capacity(mesh.primitives.len());

            for primitive in &mesh.primitives {
                let (mesh_handle, mesh) =
                    self.assets.add_mesh(primitive.mesh.clone());

                self.renderer.upload_mesh(mesh_handle, mesh);

                let material = primitive
                    .material
                    .and_then(|index| material_handles.get(index).copied())
                    .unwrap_or(default_material);

                primitives.push((mesh_handle, material));
            }

            mesh_handles.push(primitives);
        }

        // -------------------------
        // Hierarchy
        // -------------------------

        Ok(GltfModel::from_asset(&asset, &mesh_handles))
    }

    /// Load a glTF/GLB file and instantiate its node hierarchy under `parent`.
    pub fn load_gltf_into_scene(
        &mut self,
        path: &str,
        scene: &mut Scene,
        parent: NodeId,
        shader: ShaderId,
    ) -> Result<Vec<NodeId>, Box<dyn std::error::Error>> {
        let model = self.load_gltf(path)?;

        Ok(model.instantiate(scene, parent, shader))
    }

    pub fn import_obj_model(
        &mut self,
        path: &str,
    ) -> Vec<(MeshHandle, MaterialHandle)> {
        let loaded = LoadObj::load_obj(path).unwrap();

        let default_material_handle = self.load_material(Material::new());

        let mut handles: Vec<(MeshHandle, MaterialHandle)> = Vec::new();

        let model_directory = Path::new(path)
            .parent()
            .unwrap_or(Path::new(""));

        for model in loaded.models {
            let (mesh_handle, mesh) = self.assets.add_mesh(model.mesh);

            self.renderer.upload_mesh(mesh_handle, mesh);

            if let Some(material) = model.material {
                let engine_material = MtlConverter::convert(
                    &material,
                    |texture_path| {
                        let full_path = model_directory.join(texture_path);
                        let full_path_str = full_path.to_str()?;

                        Some(self.load_texture(full_path_str))
                    },
                );

                let mat_handle = self.load_material(engine_material);

                handles.push((mesh_handle, mat_handle));
            } else {
                handles.push((mesh_handle, default_material_handle));
            }
        }

        handles
    }


    pub fn load_texture(&mut self, path: &str) -> TextureHandle {
        let texture = Texture::load(path).unwrap();
        let (handle, texture) = self.assets.add_texture(texture);
        self.renderer.upload_texture(handle, &texture);
        handle
    }

    /// Load an equirectangular HDR/LDR image and use it for material
    /// reflections and ambient image-based lighting.
    ///
    /// The image is not drawn as a skybox; it only contributes indirect light
    /// to PBR materials. Calling this again replaces the active environment.
    pub fn load_environment(&mut self, path: &str) -> Result<TextureHandle, String> {
        let texture = Texture::load_environment(path)?;
        let (handle, texture) = self.assets.add_texture(texture);
        self.renderer.upload_texture(handle, texture);
        self.renderer.set_environment(Some(handle));
        Ok(handle)
    }

    /// Disable the image environment and return to the procedural fallback.
    pub fn clear_environment(&mut self) {
        self.renderer.set_environment(None);
    }

    pub fn load_shader(&mut self,vertex_path: &str, fragment_path: &str) -> ShaderId {
        let source = ShaderSource::load(vertex_path, fragment_path).unwrap();
        let (id, shader) = self.assets.add_shader(source);
        self.renderer.upload_shader(id, &shader);
        id
    }
    pub fn load_material(&mut self, material: Material) -> MaterialHandle {
        let handle = self.assets.add_material(material);
        handle
    }
}

