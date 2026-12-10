use crate::{RawGpuMaterial, RawGpuMesh, RawGpuModel, RawRenderPipeline};

#[derive(Debug)]
pub struct RenderItem {
    mesh: RawGpuMesh,
    model: RawGpuModel,
    material: RawGpuMaterial,
}

impl RenderItem {
    pub fn new(mesh: RawGpuMesh, model: RawGpuModel, material: RawGpuMaterial) -> Self {
        Self {
            mesh,
            model,
            material,
        }
    }
}

impl RenderItem {
    pub fn mesh(&self) -> &RawGpuMesh {
        &self.mesh
    }

    pub fn model(&self) -> &RawGpuModel {
        &self.model
    }

    pub fn material(&self) -> &RawGpuMaterial {
        &self.material
    }

    pub fn pipeline(&self) -> &RawRenderPipeline {
        self.material.pipeline()
    }
}
