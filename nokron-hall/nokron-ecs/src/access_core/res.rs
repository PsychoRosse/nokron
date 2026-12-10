use crate::{Resource, Scene, SystemParam, SystemParamError};

use std::{any::type_name, cell::Ref, ops::Deref, panic::Location};

pub struct Res<'a, R: Resource> {
    value: Ref<'a, R>,
}

impl<'a, R: Resource> Res<'a, R> {
    pub(crate) fn new(value: Ref<'a, R>) -> Self {
        Self { value }
    }
}

impl<R: Resource> Deref for Res<'_, R> {
    type Target = R;

    fn deref(&self) -> &Self::Target {
        &self.value
    }
}

impl<R: Resource> SystemParam for Res<'_, R> {
    type Item<'w> = Res<'w, R>;

    #[track_caller]
    fn fetch(scene: &Scene) -> Result<Self::Item<'_>, SystemParamError> {
        let location = Location::caller();

        let value = scene
            .get_res::<R>()?
            .ok_or(SystemParamError::ResourceNotFound {
                resource: type_name::<R>(),
                location,
            })?;

        Ok(Res::new(value))
    }
}
