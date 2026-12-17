use crate::{
    Material, MaterialUniform, RawBindGroupLayouts, RawGraphicsDevice, RawRenderPipeline, Shader,
};

use {bytemuck::bytes_of, std::slice::from_ref};

use wgpu::util::DeviceExt;

#[derive(Debug)]
pub struct RawGpuMaterial {
    buffer: wgpu::Buffer,
    bind_group: wgpu::BindGroup,
    pipeline: RawRenderPipeline,
}

impl RawGpuMaterial {
    pub fn new(
        device: &wgpu::Device,
        config: &wgpu::SurfaceConfiguration,
        layouts: &RawBindGroupLayouts,
        material: &Material,
        shader: &Shader,
    ) -> Self {
        let pipeline =
            RawRenderPipeline::new(device, config, layouts, shader.vertex(), shader.fragment());

        let buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Material Buffer"),
            contents: bytes_of(&MaterialUniform::from_material(material)),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Material Bind Group"),
            layout: layouts.material(),
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: buffer.as_entire_binding(),
            }],
        });

        Self {
            buffer,
            bind_group,
            pipeline,
        }
    }
}

impl RawGpuMaterial {
    pub fn buffer(&self) -> &wgpu::Buffer {
        &self.buffer
    }

    pub const fn bind_group(&self) -> &wgpu::BindGroup {
        &self.bind_group
    }

    pub fn pipeline(&self) -> &RawRenderPipeline {
        &self.pipeline
    }

    pub fn update(&self, device: &RawGraphicsDevice, material: &Material) {
        device.write_buffer(
            &self.buffer,
            from_ref(&MaterialUniform::from_material(material)),
        );
    }
}
