use crate::{Resource, Scene, SystemParam, SystemParamError};

use std::ops::Deref;

pub struct Res<'a, R: Resource> {
    value: &'a R,
}

impl<'a, R: Resource> Res<'a, R> {
    pub(crate) fn new(value: &'a R) -> Self {
        Self { value }
    }
}

impl<R: Resource> Deref for Res<'_, R> {
    type Target = R;

    fn deref(&self) -> &Self::Target {
        self.value
    }
}

impl<R: Resource> SystemParam for Res<'_, R> {
    type Item<'w> = Res<'w, R>;

    #[track_caller]
    fn fetch(scene: &Scene) -> Result<Self::Item<'_>, SystemParamError> {
        let value = scene
            .get_res::<R>()?
            .ok_or(SystemParamError::ResourceNotFound {
                resource: std::any::type_name::<R>(),
                location: std::panic::Location::caller(),
            })?;

        Ok(Res::new(value))
    }
}
