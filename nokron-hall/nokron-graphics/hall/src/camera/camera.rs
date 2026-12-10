use crate::Projection;

use math::{Extent, Mat4};

#[derive(Default, Debug, Clone, Copy)]
pub struct Camera {
    projection: Projection,
}

impl Camera {
    pub fn from_projection(projection: Projection) -> Self {
        Self { projection }
    }
}

impl Camera {
    pub fn set_aspect_from_surface(&mut self, size: Extent) {
        let aspect = size.aspect_ratio();

        match &mut self.projection {
            Projection::Perspective(projection) => projection.set_aspect_ratio(aspect),
        }
    }
}

impl Camera {
    pub fn view_projection_matrix(&self, view: Mat4) -> Mat4 {
        self.projection.projection_matrix() * view
    }

    pub fn projection_matrix(&self) -> Mat4 {
        self.projection.projection_matrix()
    }

    pub fn projection(&self) -> Projection {
        self.projection
    }
}
