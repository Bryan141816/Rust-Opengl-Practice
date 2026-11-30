use image::GenericImageView;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TextureHandle(pub u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextureFormat {
    Rgba8,
    Rgba32F,
}

pub struct Texture {
    pub width: u32,
    pub height: u32,
    pub data: Vec<u8>,
    pub format: TextureFormat,
}

impl Texture {
    pub fn load(path: &str) -> Result<Self, String> {
        let image = image::open(path)
            .map_err(|e| format!("Failed to load texture '{}': {}", path, e))?;

        let (width, height) = image.dimensions();

        let image = image.flipv().to_rgba8();

        Ok(Self {
            width,
            height,
            data: image.into_raw(),
            format: TextureFormat::Rgba8,
        })
    }

    /// Load an equirectangular environment map.
    ///
    /// Unlike [`Texture::load`], the image is not flipped vertically. The
    /// environment shader maps `v = 0` to the top row of the image.
    ///
    /// HDR images are stored as RGBA32F, while LDR images are stored as RGBA8.
    pub fn load_environment(path: &str) -> Result<Self, String> {
        let image = image::open(path)
            .map_err(|e| format!("Failed to load environment '{}': {}", path, e))?;

        let (width, height) = image.dimensions();

        let is_hdr = matches!(
            &image,
            image::DynamicImage::ImageRgb32F(_)
                | image::DynamicImage::ImageRgba32F(_)
        );

        if is_hdr {
            let image = image.to_rgba32f();
            let data = bytemuck::cast_slice(image.as_raw()).to_vec();

            Ok(Self {
                width,
                height,
                data,
                format: TextureFormat::Rgba32F,
            })
        } else {
            let image = image.to_rgba8();

            Ok(Self {
                width,
                height,
                data: image.into_raw(),
                format: TextureFormat::Rgba8,
            })
        }
    }
}
