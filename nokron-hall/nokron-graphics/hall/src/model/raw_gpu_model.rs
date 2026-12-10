use crate::{ModelUniform, RawGraphicsDevice};

use {math::Mat4, std::slice::from_ref};

use wgpu::util::DeviceExt;

#[derive(Debug)]
pub struct RawGpuModel {
    buffer: wgpu::Buffer,
    bind_group: wgpu::BindGroup,
}

impl RawGpuModel {
    pub(crate) fn new(device: &wgpu::Device, layout: &wgpu::BindGroupLayout, model: Mat4) -> Self {
        let buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Model Buffer"),
            contents: bytemuck::bytes_of(&ModelUniform::from_mat4(model)),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Model Bind Group"),
            layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: buffer.as_entire_binding(),
            }],
        });

        Self { buffer, bind_group }
    }
}

impl RawGpuModel {
    pub(crate) fn _buffer(&self) -> &wgpu::Buffer {
        &self.buffer
    }

    pub(crate) fn bind_group(&self) -> &wgpu::BindGroup {
        &self.bind_group
    }

    pub fn update(&mut self, device: &RawGraphicsDevice, model: Mat4) {
        device.write_buffer(&self.buffer, from_ref(&ModelUniform::from_mat4(model)));
    }
}
