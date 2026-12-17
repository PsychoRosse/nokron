use math::Extent;

#[derive(Debug)]
pub(crate) struct RawSurface {
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
}

impl RawSurface {
    pub fn new(surface: wgpu::Surface<'static>, config: wgpu::SurfaceConfiguration) -> Self {
        Self { surface, config }
    }
}

impl RawSurface {
    pub fn size(&self) -> Extent {
        Extent::clamped(self.config.width, self.config.height)
    }

    pub fn resize(&mut self, size: Extent, device: &wgpu::Device) {
        self.config.width = size.width();
        self.config.height = size.height();

        self.surface.configure(device, &self.config);
    }

    pub fn reconfigure(&self, device: &wgpu::Device) {
        self.surface.configure(device, &self.config);
    }

    pub fn current_texture(&self) -> wgpu::CurrentSurfaceTexture {
        self.surface.get_current_texture()
    }
}

impl RawSurface {
    pub fn surface(&self) -> &wgpu::Surface<'_> {
        &self.surface
    }

    pub fn config(&self) -> &wgpu::SurfaceConfiguration {
        &self.config
    }
}
