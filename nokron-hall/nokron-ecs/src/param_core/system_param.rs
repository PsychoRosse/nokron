use crate::{Scene, SystemParamError};

pub trait SystemParam {
    type Item<'w>;

    fn init(_: &mut Scene) {}

    fn fetch(scene: &Scene) -> Result<Self::Item<'_>, SystemParamError>;
}

impl SystemParam for () {
    type Item<'w> = ();

    fn fetch(_: &Scene) -> Result<(), SystemParamError> {
        Ok(())
    }
}
