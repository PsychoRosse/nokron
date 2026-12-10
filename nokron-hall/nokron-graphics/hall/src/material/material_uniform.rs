use crate::Material;

use bytemuck::{Pod, Zeroable};

#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
pub struct MaterialUniform {
    color: [f32; 4],
}

impl MaterialUniform {
    pub fn from_material(material: &Material) -> Self {
        Self {
            color: material.color_value(),
        }
    }
}
