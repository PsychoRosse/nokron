use {
    bytemuck::{Pod, Zeroable},
    math::Mat4,
};

#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
pub struct CameraUniform {
    view_projection: [[f32; 4]; 4],
}

impl CameraUniform {
    pub fn from_mat4(matrix: Mat4) -> Self {
        Self {
            view_projection: matrix.to_cols_array_2d(),
        }
    }
}
