#[derive(Debug)]
pub(crate) struct RawInstance {
    instance: wgpu::Instance,
}

impl RawInstance {
    pub fn new(instance: wgpu::Instance) -> Self {
        Self { instance }
    }
}
