use crate::{DepthBufferTexture, MultiSampleTexture};

use math::Extent;

#[derive(Debug)]
pub struct RenderTarget {
    depth: DepthBufferTexture,
    msaa: MultiSampleTexture,
}

impl RenderTarget {
    pub(crate) fn new(depth: DepthBufferTexture, msaa: MultiSampleTexture) -> Self {
        Self { depth, msaa }
    }
}

impl RenderTarget {
    pub(crate) fn resize(&mut self, device: &wgpu::Device, size: Extent) {
        self.depth.resize(device, size);
        self.msaa.resize(device, size);
    }

    pub(crate) fn depth(&self) -> &DepthBufferTexture {
        &self.depth
    }

    pub(crate) fn msaa(&self) -> &MultiSampleTexture {
        &self.msaa
    }
}
