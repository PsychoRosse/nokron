use crate::{Resource, Scene, SystemParam, SystemParamError};

use std::{
    any::type_name,
    cell::RefMut,
    ops::{Deref, DerefMut},
    panic::Location,
};

pub struct ResMut<'a, R: Resource> {
    value: RefMut<'a, R>,
}

impl<'a, R: Resource> ResMut<'a, R> {
    pub(crate) fn new(value: RefMut<'a, R>) -> Self {
        Self { value }
    }
}

impl<R: Resource> Deref for ResMut<'_, R> {
    type Target = R;

    fn deref(&self) -> &Self::Target {
        &self.value
    }
}

impl<R: Resource> DerefMut for ResMut<'_, R> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.value
    }
}

impl<R: Resource> SystemParam for ResMut<'_, R> {
    type Item<'w> = ResMut<'w, R>;

    #[track_caller]
    fn fetch(scene: &Scene) -> Result<Self::Item<'_>, SystemParamError> {
        let location = Location::caller();

        let value = scene
            .get_res_mut::<R>()?
            .ok_or(SystemParamError::ResourceNotFound {
                resource: type_name::<R>(),
                location,
            })?;

        Ok(ResMut::new(value))
    }
}
