use crate::{Resource, Scene, SystemParam, SystemParamError};

use std::ops::{Deref, DerefMut};

pub struct ResMut<'a, R: Resource> {
    value: &'a mut R,
}

impl<'a, R: Resource> ResMut<'a, R> {
    pub(crate) fn new(value: &'a mut R) -> Self {
        Self { value }
    }
}

impl<R: Resource> Deref for ResMut<'_, R> {
    type Target = R;

    fn deref(&self) -> &Self::Target {
        self.value
    }
}

impl<R: Resource> DerefMut for ResMut<'_, R> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.value
    }
}

impl<R: Resource> SystemParam for ResMut<'_, R> {
    type Item<'w> = ResMut<'w, R>;

    #[track_caller]
    fn fetch(scene: &Scene) -> Result<Self::Item<'_>, SystemParamError> {
        let value = scene
            .get_res_mut::<R>()?
            .ok_or(SystemParamError::ResourceNotFound {
                resource: std::any::type_name::<R>(),
                location: std::panic::Location::caller(),
            })?;

        Ok(ResMut::new(value))
    }
}
