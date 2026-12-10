use crate::Space;

use math::{Mat4, Quat, Vec3};

#[derive(Debug, Clone, Copy)]
pub struct Transform {
    pub position: Vec3,
    pub rotation: Quat,
    pub scale: Vec3,
}

impl Default for Transform {
    fn default() -> Self {
        Self {
            position: Vec3::ZERO,
            rotation: Quat::IDENTITY,
            scale: Vec3::ONE,
        }
    }
}

impl Transform {
    pub fn new(position: Vec3, rotation: Quat, scale: Vec3) -> Self {
        Self {
            position,
            rotation,
            scale,
        }
    }
}

impl Transform {
    pub fn from_position(position: Vec3) -> Self {
        Self::new(position, Quat::IDENTITY, Vec3::ONE)
    }

    pub fn from_rotation(rotation: Quat) -> Self {
        Self::new(Vec3::ZERO, rotation, Vec3::ONE)
    }

    pub fn from_scale(scale: Vec3) -> Self {
        Self::new(Vec3::ZERO, Quat::IDENTITY, scale)
    }

    pub fn matrix(&self) -> Mat4 {
        Mat4::unchecked_from_scale_rotation_translation(self.scale, self.rotation, self.position)
    }

    pub fn inverse_matrix(&self) -> Mat4 {
        self.matrix().unchecked_inverse()
    }

    pub fn set_position(&mut self, position: Vec3) {
        self.position = position;
    }

    pub fn set_rotation(&mut self, rotation: Quat) {
        self.rotation = rotation;
    }

    pub fn set_scale(&mut self, scale: Vec3) {
        self.scale = scale;
    }

    pub fn position(&self) -> Vec3 {
        self.position
    }

    pub fn rotation(&self) -> Quat {
        self.rotation
    }

    pub fn scale(&self) -> Vec3 {
        self.scale
    }

    pub fn set_position_and_rotation(&mut self, position: Vec3, rotation: Quat) {
        self.position = position;
        self.rotation = rotation;
    }

    pub fn forward(&self) -> Vec3 {
        self.rotation.unchecked_mul_vec3(Vec3::FORWARD)
    }

    pub fn backward(&self) -> Vec3 {
        self.rotation.unchecked_mul_vec3(Vec3::BACKWARD)
    }

    pub fn right(&self) -> Vec3 {
        self.rotation.unchecked_mul_vec3(Vec3::RIGHT)
    }

    pub fn left(&self) -> Vec3 {
        self.rotation.unchecked_mul_vec3(Vec3::LEFT)
    }

    pub fn up(&self) -> Vec3 {
        self.rotation.unchecked_mul_vec3(Vec3::UP)
    }

    pub fn down(&self) -> Vec3 {
        self.rotation.unchecked_mul_vec3(Vec3::DOWN)
    }

    pub fn translate(&mut self, translation: Vec3, space: Space) {
        match space {
            Space::Global => self.position = self.position.unchecked_add(translation),
            Space::Local => {
                self.position = self
                    .position
                    .unchecked_add(self.rotation.unchecked_mul_vec3(translation))
            }
        }
    }

    pub fn rotate(&mut self, axis: Vec3, angle: f32, space: Space) {
        match space {
            Space::Global => {
                self.rotation = Quat::unchecked_from_axis_angle(axis.unchecked_normalize(), angle)
                    * self.rotation
            }
            Space::Local => {
                self.rotation *= Quat::unchecked_from_axis_angle(axis.unchecked_normalize(), angle)
            }
        }
    }
}
