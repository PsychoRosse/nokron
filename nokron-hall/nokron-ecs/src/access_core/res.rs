use crate::{Resource, SystemParam, SystemParamError, UnsafeScene};

use std::{any::type_name, ops::Deref, panic::Location};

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
    fn fetch<'w>(scene: UnsafeScene<'w>) -> Result<Res<'w, R>, SystemParamError> {
        let value = scene
            .get_res::<R>()
            .ok_or(SystemParamError::ResourceNotFound {
                resource: type_name::<R>(),
                location: Location::caller(),
            })?;

        Ok(Res::new(value))
    }
}
