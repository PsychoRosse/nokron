use crate::{DepthBufferTexture, MultiSampleTexture};

use math::Extent;

#[derive(Debug)]
pub struct RenderTarget {
    depth: DepthBufferTexture,
    msaa: MultiSampleTexture,
}

impl RenderTarget {
    pub fn new(depth: DepthBufferTexture, msaa: MultiSampleTexture) -> Self {
        Self { depth, msaa }
    }
}

impl RenderTarget {
    pub fn resize(&mut self, device: &wgpu::Device, size: Extent) {
        self.depth.resize(device, size);
        self.msaa.resize(device, size);
    }

    pub fn depth(&self) -> &DepthBufferTexture {
        &self.depth
    }

    pub fn msaa(&self) -> &MultiSampleTexture {
        &self.msaa
    }
}
