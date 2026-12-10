use crate::{Material, Mesh, Shader};

#[derive(Debug, Clone)]
pub struct MeshRenderer {
    mesh: Mesh,
    material: Material,
    shader: Shader,
}

impl MeshRenderer {
    pub fn new(mesh: Mesh, material: Material, shader: Shader) -> Self {
        Self {
            mesh,
            material,
            shader,
        }
    }
}

impl MeshRenderer {
    pub fn mesh(&self) -> &Mesh {
        &self.mesh
    }

    pub fn material(&self) -> &Material {
        &self.material
    }

    pub fn shader(&self) -> &Shader {
        &self.shader
    }
}
