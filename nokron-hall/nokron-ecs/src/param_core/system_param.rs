use crate::{Scene, SystemParamError, UnsafeScene};

pub trait SystemParam {
    type Item<'w>;

    fn init(_: &mut Scene) {}

    fn fetch<'w>(scene: UnsafeScene<'w>) -> Result<Self::Item<'w>, SystemParamError>;
}

impl SystemParam for () {
    type Item<'w> = ();

    fn fetch(_: UnsafeScene) -> Result<(), SystemParamError> {
        Ok(())
    }
}
