use crate::{CameraUniform, RawGraphicsDevice};

use {math::Mat4, std::slice::from_ref};

use wgpu::util::DeviceExt;

#[derive(Debug)]
pub struct RawGpuCamera {
    buffer: wgpu::Buffer,
    bind_group: wgpu::BindGroup,
}

impl RawGpuCamera {
    pub(crate) fn new(device: &wgpu::Device, layout: &wgpu::BindGroupLayout, mat4: Mat4) -> Self {
        let buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Camera Uniform Buffer"),
            contents: bytemuck::bytes_of(&CameraUniform::from_mat4(mat4)),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Camera Bind Group"),
            layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: buffer.as_entire_binding(),
            }],
        });

        Self { buffer, bind_group }
    }
}

impl RawGpuCamera {
    pub fn buffer(&self) -> &wgpu::Buffer {
        &self.buffer
    }

    pub fn bind_group(&self) -> &wgpu::BindGroup {
        &self.bind_group
    }

    pub fn update(&self, device: &RawGraphicsDevice, view_projection: Mat4) {
        device.write_buffer(
            &self.buffer,
            from_ref(&CameraUniform::from_mat4(view_projection)),
        );
    }
}
