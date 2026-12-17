use crate::{
    Material, Mesh, RawBindGroupLayouts, RawGpuCamera, RawGpuMaterial, RawGpuMesh, RawGpuModel,
    Shader,
};

use math::Mat4;

#[derive(Debug)]
pub struct RawGraphicsDevice {
    device: wgpu::Device,
    queue: wgpu::Queue,
}

impl RawGraphicsDevice {
    pub(crate) fn new(device: wgpu::Device, queue: wgpu::Queue) -> Self {
        Self { device, queue }
    }
}

impl RawGraphicsDevice {
    pub(crate) fn get(&self) -> &wgpu::Device {
        &self.device
    }

    pub(crate) fn create_encoder(&self) -> wgpu::CommandEncoder {
        self.device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor::default())
    }

    pub(crate) fn present(&self, texture: wgpu::SurfaceTexture, encoder: wgpu::CommandEncoder) {
        self.queue.submit(std::iter::once(encoder.finish()));
        self.queue.present(texture);
    }

    pub(crate) fn write_buffer<T: bytemuck::Pod + bytemuck::Zeroable>(
        &self,
        buffer: &wgpu::Buffer,
        data: &[T],
    ) {
        self.queue
            .write_buffer(buffer, 0, bytemuck::cast_slice(data));
    }

    pub(crate) fn create_gpu_mesh(&self, mesh: &Mesh) -> RawGpuMesh {
        RawGpuMesh::new(&self.device, mesh)
    }

    pub(crate) fn create_gpu_model(
        &self,
        model: Mat4,
        object_bind_group_layout: &wgpu::BindGroupLayout,
    ) -> RawGpuModel {
        RawGpuModel::new(&self.device, object_bind_group_layout, model)
    }

    pub(crate) fn create_gpu_material(
        &self,
        config: &wgpu::SurfaceConfiguration,
        layouts: &RawBindGroupLayouts,
        material: &Material,
        shader: &Shader,
    ) -> RawGpuMaterial {
        RawGpuMaterial::new(&self.device, config, layouts, material, shader)
    }

    pub(crate) fn create_gpu_camera(
        &self,
        mat4: Mat4,
        camera_bind_group_layout: &wgpu::BindGroupLayout,
    ) -> RawGpuCamera {
        RawGpuCamera::new(&self.device, camera_bind_group_layout, mat4)
    }
}
