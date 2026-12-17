use crate::MultiSampleTexture;

use math::Extent;

#[derive(Debug)]
pub struct DepthBufferTexture {
    _texture: wgpu::Texture,
    view: wgpu::TextureView,
    size: Extent,
}

impl DepthBufferTexture {
    pub(crate) const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
}

impl DepthBufferTexture {
    pub(crate) fn new(device: &wgpu::Device, size: Extent) -> Self {
        let _texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Depth Buffer Texture"),
            size: wgpu::Extent3d {
                width: size.width(),
                height: size.height(),
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: MultiSampleTexture::DEFAULT_SAMPLE_COUNT,
            dimension: wgpu::TextureDimension::D2,
            format: Self::FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        });

        let view = _texture.create_view(&wgpu::TextureViewDescriptor::default());

        Self {
            _texture,
            view,
            size,
        }
    }
}

impl DepthBufferTexture {
    pub(crate) fn _texture(&self) -> &wgpu::Texture {
        &self._texture
    }

    pub(crate) fn view(&self) -> &wgpu::TextureView {
        &self.view
    }

    pub(crate) fn resize(&mut self, device: &wgpu::Device, size: Extent) {
        if self.size == size {
            return;
        }

        *self = Self::new(device, size);
    }
}
