use crate::{Resource, SystemParam, SystemParamError, UnsafeScene};

use std::{
    any::type_name,
    ops::{Deref, DerefMut},
    panic::Location,
};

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
    fn fetch<'w>(scene: UnsafeScene<'w>) -> Result<ResMut<'w, R>, SystemParamError> {
        let value = scene
            .get_res_mut::<R>()
            .ok_or(SystemParamError::ResourceNotFound {
                resource: type_name::<R>(),
                location: Location::caller(),
            })?;

        Ok(ResMut::new(value))
    }
}
