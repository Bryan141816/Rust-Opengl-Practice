use std::collections::HashMap;

use glow::HasContext;
use super::light_uniforms::LightUniforms;
use crate::engine::asset::AssetManager;
use crate::engine::backend::renderer::Renderer;
use crate::engine::scene::components::Light;
use crate::engine::scene::resources::{AlphaMode, Material, MaterialHandle, MaterialTexture};
use crate::engine::scene::Component;
use crate::engine::scene::traversal::SceneTraversal;
use crate::engine::{
    scene::resources::{Mesh, MeshHandle}, scene::Scene, shader::{ShaderId, ShaderSource}, texture::{Texture, TextureHandle}
};

use super::{
    mesh::OpenGLMesh,
    shader::OpenGLShader,
    texture::OpenGLTexture,
};

use glam::{Mat4, Vec3};

struct PreparedMesh {
    mesh: MeshHandle,
    material: MaterialHandle,
    shader: ShaderId,
    model: Mat4,
}

struct PreparedCamera {
    pub view: Mat4,
    pub position: Vec3,
    pub projection: Mat4,
}
#[derive(Debug, Clone)]
pub(crate) struct PreparedLight {
    pub(crate) light: Light,
    pub(crate) world_transform: Mat4,
}
#[derive(Default)]
struct RenderData {
    meshes: Vec<PreparedMesh>,
    camera: Option<PreparedCamera>,
    lights: Vec<PreparedLight>,
}
impl RenderData {
    pub fn clear(&mut self) {
        self.meshes.clear();
        self.camera = None;
        self.lights.clear();
    }
}
pub struct OpenGLRendererBackend {
    gl: glow::Context,

    shaders: HashMap<ShaderId, OpenGLShader>,
    meshes: HashMap<MeshHandle, OpenGLMesh>,
    textures: HashMap<TextureHandle, OpenGLTexture>,
    environment: Option<TextureHandle>,
    render_data: RenderData,
    skybox_shader: OpenGLShader,
    skybox_vao: glow::NativeVertexArray,
}
impl OpenGLRendererBackend {
    pub unsafe fn new(gl: glow::Context) -> Self {
        unsafe {
            gl.enable(glow::DEPTH_TEST);
        }
        let skybox_shader = OpenGLShader::new(&gl, &ShaderSource {
            vertex: include_str!("../../../../shaders/skybox.vert").to_owned(),
            fragment: include_str!("../../../../shaders/skybox.frag").to_owned(),
        }).expect("Failed to compile skybox shader");

        let skybox_vao = gl
            .create_vertex_array()
            .expect("Failed to create skybox vertex array");

        Self {
            gl,
            shaders: HashMap::new(),
            meshes: HashMap::new(),
            textures: HashMap::new(),
            environment: None,
            skybox_shader,
            skybox_vao,
            render_data: RenderData::default(),
        }
    }

    pub unsafe fn _upload_shader(
        &mut self,
        id: ShaderId,
        source: &ShaderSource,
    )  {
        unsafe {
            let shader = OpenGLShader::new(&self.gl, source).expect("Failed to load shader");
            self.shaders.insert(id, shader);
        }
    }
    pub unsafe fn _upload_mesh(
        &mut self,
        handle: MeshHandle,
        mesh: &Mesh,
    ) {
        unsafe {
            let gpu_mesh = OpenGLMesh::new(&self.gl, mesh).expect("Failed to generate mesh");
            self.meshes.insert(handle, gpu_mesh);

        }
    }
    pub unsafe fn _upload_texture(
        &mut self,
        handle: TextureHandle,
        texture: &Texture,
    ) {
        unsafe {
            let gpu_texture = OpenGLTexture::new(&self.gl, texture);
            self.textures.insert(handle, gpu_texture);
        }
    }

    fn prepare(&mut self, scene: &Scene) {
        self.render_data.clear();

        let root_id = scene.find_node("Root")
            .expect("Scene root not found")
            .id;

        SceneTraversal::traverse(scene, root_id, &mut |node, world_transform| {
            for component in &node.components {
                match component {
                    Component::Mesh { instance, shader,.. } => {
                        self.render_data.meshes.push(PreparedMesh {
                            mesh: instance.mesh,
                            material: instance.material,
                            shader: *shader,
                            model: world_transform,
                        });
                    }

                    Component::Camera { camera, name } => {
                        if &scene.active_camera == name{

                            self.render_data.camera = Some(PreparedCamera {
                                view: camera.view_matrix(world_transform),
                                position: world_transform.transform_point3(Vec3::ZERO),
                                projection: camera.projection_matrix(),
                            });
                        }
                    }

                    Component::Light { light, .. } => {
                        self.render_data.lights.push(PreparedLight {
                            light: *light,
                            world_transform,
                        });
                    }
                }
            }
        });
    }

    unsafe fn _begin_frame(&self) {
        unsafe {
            self.gl.clear_color(0.1, 0.1, 0.1, 1.0);

            self.gl.clear(
                glow::COLOR_BUFFER_BIT | glow::DEPTH_BUFFER_BIT,
            );
        }
    }
    unsafe fn bind_material_texture(
        &self,
        shader: &OpenGLShader,
        texture_info: Option<&MaterialTexture>,
        uniform_name: &str,
        has_uniform_name: &str,
        unit: u32,
    ) {
        unsafe {
            shader.set_int(
                &self.gl,
                uniform_name,
                unit as i32,
            );

            if let Some(info) = texture_info {
                shader.set_int(
                    &self.gl,
                    has_uniform_name,
                    1,
                );

                let texture = self.textures
                    .get(&info.texture)
                    .expect("Material texture not uploaded to GPU");

                texture.bind(&self.gl, unit);
            } else {
                shader.set_int(
                    &self.gl,
                    has_uniform_name,
                    0,
                );
            }
        }
    }
    unsafe fn upload_material(
        &self,
        shader: &OpenGLShader,
        material: &Material,
    ) {
        unsafe {
            // Material properties
            shader.set_vec4(
                &self.gl,
                "baseColorFactor",
                material.base_color,
            );

            shader.set_float(
                &self.gl,
                "metallicFactor",
                material.metallic,
            );

            shader.set_float(
                &self.gl,
                "roughnessFactor",
                material.roughness,
            );

            shader.set_vec3(
                &self.gl,
                "emissiveFactor",
                material.emissive_factor,
            );

            shader.set_float(
                &self.gl,
                "normalScale",
                material.normal_scale,
            );

            shader.set_float(
                &self.gl,
                "occlusionStrength",
                material.occlusion_strength,
            );

            shader.set_float(
                &self.gl,
                "alphaCutoff",
                material.alpha_cutoff,
            );

            let alpha_mode = match material.alpha_mode {
                AlphaMode::Opaque => 0,
                AlphaMode::Mask => 1,
                AlphaMode::Blend => 2,
            };

            shader.set_int(&self.gl, "alphaMode", alpha_mode);

            // Material textures
            self.bind_material_texture(
                shader,
                material.base_color_texture.as_ref(),
                "baseColorTexture",
                "hasBaseColorTexture",
                0,
            );

            self.bind_material_texture(
                shader,
                material.metallic_roughness_texture.as_ref(),
                "metallicRoughnessTexture",
                "hasMetallicRoughnessTexture",
                1,
            );

            self.bind_material_texture(
                shader,
                material.normal_texture.as_ref(),
                "normalTexture",
                "hasNormalTexture",
                2,
            );

            self.bind_material_texture(
                shader,
                material.occlusion_texture.as_ref(),
                "occlusionTexture",
                "hasOcclusionTexture",
                3,
            );

            self.bind_material_texture(
                shader,
                material.emissive_texture.as_ref(),
                "emissiveTexture",
                "hasEmissiveTexture",
                4,
            );
        }
    }
    unsafe fn upload_environment(&self, shader: &OpenGLShader) {
        const ENVIRONMENT_TEXTURE_UNIT: u32 = 5;

        unsafe {
            shader.set_int(&self.gl, "environmentMap", ENVIRONMENT_TEXTURE_UNIT as i32);

            if let Some(handle) = self.environment {
                let texture = self.textures
                    .get(&handle)
                    .expect("Environment texture not uploaded to GPU");

                shader.set_int(&self.gl, "hasEnvironmentMap", 1);
                shader.set_float(&self.gl, "environmentMaxMip", texture.max_mip as f32);
                texture.bind(&self.gl, ENVIRONMENT_TEXTURE_UNIT);
            } else {
                shader.set_int(&self.gl, "hasEnvironmentMap", 0);
                shader.set_float(&self.gl, "environmentMaxMip", 0.0);
            }
        }
    }
    unsafe fn configure_rasterization(&self, material: &Material, model: Mat4) {
        unsafe {
            if material.double_sided {
                self.gl.disable(glow::CULL_FACE);
                return;
            }

            // glTF defines counter-clockwise triangles as front-facing. A
            // transform with a negative determinant mirrors that winding.
            self.gl.enable(glow::CULL_FACE);
            self.gl.cull_face(glow::BACK);
            self.gl.front_face(if model.determinant() < 0.0 {
                glow::CW
            } else {
                glow::CCW
            });
        }
    }
       unsafe fn render_skybox(&self, camera: &PreparedCamera) {
        const ENVIRONMENT_TEXTURE_UNIT: u32 = 5;

        let Some(handle) = self.environment else {
            return;
        };

        unsafe {
            let texture = self.textures
                .get(&handle)
                .expect("Environment texture not uploaded to GPU");

            self.skybox_shader.bind(&self.gl);
            self.skybox_shader.set_int(
                &self.gl,
                "environmentMap",
                ENVIRONMENT_TEXTURE_UNIT as i32,
            );
            self.skybox_shader.set_mat4(
                &self.gl,
                "inverseProjection",
                &camera.projection.inverse(),
            );
            self.skybox_shader.set_mat4(
                &self.gl,
                "inverseView",
                &camera.view.inverse(),
            );
            texture.bind(&self.gl, ENVIRONMENT_TEXTURE_UNIT);

            self.gl.disable(glow::CULL_FACE);
            self.gl.depth_mask(false);
            self.gl.depth_func(glow::LEQUAL);
            self.gl.bind_vertex_array(Some(self.skybox_vao));
            self.gl.draw_arrays(glow::TRIANGLES, 0, 3);
            self.gl.bind_vertex_array(None);
            self.gl.depth_func(glow::LESS);
            self.gl.depth_mask(true);
        }
    }
   unsafe fn _render(&mut self, scene: &Scene, assets: &AssetManager) {
    self.prepare(scene);

    let camera = self.render_data.camera.as_ref().unwrap();
    unsafe {
            self.render_skybox(camera);
        }
    for object in self.render_data.meshes.iter() {
        let material = assets
            .get_material(object.material)
            .unwrap();

        let mesh = self.meshes
            .get(&object.mesh)
            .unwrap();

        let shader = self.shaders
            .get(&object.shader)
            .unwrap();

        unsafe {
            shader.bind(&self.gl);

            // Camera and transform
            shader.set_mat4(&self.gl, "model", &object.model);
            shader.set_mat4(&self.gl, "view", &camera.view);
            shader.set_mat4(&self.gl, "projection", &camera.projection);
            shader.set_vec3(&self.gl, "viewPos", camera.position);

            LightUniforms::upload(
                &self.gl,
                shader,
                &self.render_data.lights,
            );

            self.configure_rasterization(material, object.model);
            self.upload_material(shader, material);
            self.upload_environment(shader);

            mesh.draw(&self.gl);

        }
    }

    unsafe {
        self.gl.depth_mask(true);
        self.gl.disable(glow::BLEND);
    }
}

    pub fn end_frame(&self) {

    }

    unsafe fn _destroy(&mut self) {
        unsafe {
            for shader in self.shaders.values() {
                shader.destroy(&self.gl);
            }

            for mesh in self.meshes.values() {
                mesh.destroy(&self.gl);
            }

            for texture in self.textures.values() {
                texture.destroy(&self.gl);
            }

            self.shaders.clear();
            self.meshes.clear();
            self.textures.clear();
        }
    }

}

impl Renderer for OpenGLRendererBackend {
    fn begin_frame(&mut self) {
        unsafe {
            self._begin_frame();
        }
    }
    fn render(&mut self, scene: &Scene, assets: &AssetManager) {
        unsafe  {
            self._render(scene, assets);
        }
    }
    fn destroy(&mut self) {
        unsafe  {
            self._destroy();
        }
    }
    fn upload_mesh(&mut self, handle: MeshHandle, mesh: &Mesh) {
        unsafe {
            self._upload_mesh(handle, mesh);
        }
    }

    fn upload_texture(&mut self, handle: TextureHandle, texture: &Texture){
        unsafe {
            self._upload_texture(handle,texture);
        }
    }

    fn set_environment(&mut self, texture: Option<TextureHandle>) {
        self.environment = texture;
    }

    fn upload_shader(&mut self,  id: ShaderId, source: &ShaderSource){
        unsafe {
            self._upload_shader(id, source);
        }
    }
}
