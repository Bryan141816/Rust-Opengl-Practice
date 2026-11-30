use glow::HasContext;
use crate::engine::texture::{Texture, TextureFormat};

pub struct OpenGLTexture {
    pub id: glow::NativeTexture,

    /// Highest mip level index, used by the environment shader.
    pub max_mip: i32,
}

impl OpenGLTexture {
   pub unsafe fn new(
        gl: &glow::Context,
        texture: &Texture,
    ) -> Self {
        unsafe {
            let id = gl
                .create_texture()
                .expect("Failed to create OpenGL texture");

            gl.bind_texture(glow::TEXTURE_2D, Some(id));

            let (internal_format, format, data_type) = match texture.format {
                TextureFormat::Rgba8 => {
                    (glow::RGBA as i32, glow::RGBA, glow::UNSIGNED_BYTE)
                }
                TextureFormat::Rgba32F => {
                    (glow::RGBA32F as i32, glow::RGBA, glow::FLOAT)
                }
            };

            gl.tex_image_2d(
                glow::TEXTURE_2D,
                0,
                internal_format,
                texture.width as i32,
                texture.height as i32,
                0,
                format,
                data_type,
                glow::PixelUnpackData::Slice(Some(&texture.data)),
            );

            gl.generate_mipmap(glow::TEXTURE_2D);

            // Texture wrapping
            gl.tex_parameter_i32(
                glow::TEXTURE_2D,
                glow::TEXTURE_WRAP_S,
                glow::REPEAT as i32,
            );

            gl.tex_parameter_i32(
                glow::TEXTURE_2D,
                glow::TEXTURE_WRAP_T,
                glow::REPEAT as i32,
            );

            // Texture filtering
            gl.tex_parameter_i32(
                glow::TEXTURE_2D,
                glow::TEXTURE_MIN_FILTER,
                glow::LINEAR_MIPMAP_LINEAR as i32,
            );

            gl.tex_parameter_i32(
                glow::TEXTURE_2D,
                glow::TEXTURE_MAG_FILTER,
                glow::LINEAR as i32,
            );

            gl.bind_texture(glow::TEXTURE_2D, None);

            let max_dimension = texture.width.max(texture.height).max(1);
            let max_mip = (max_dimension as f32).log2().floor() as i32;

            Self {
                id,
                max_mip,
            }
        }
    }
    pub unsafe fn bind(&self, gl:&glow::Context, slot: u32){
        unsafe {
            gl.active_texture(glow::TEXTURE0 + slot);
            gl.bind_texture(glow::TEXTURE_2D, Some(self.id));
        }
    }

    pub unsafe fn destroy(&self, gl: &glow::Context) {
        unsafe {
            gl.delete_texture(self.id);
        }
    }
}
