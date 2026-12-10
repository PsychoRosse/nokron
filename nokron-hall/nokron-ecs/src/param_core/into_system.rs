use crate::{FunctionSystem, System, SystemParamFunction};

pub trait IntoSystem<Marker> {
    type System: System;

    fn into_system(self) -> Self::System;
}

impl<F, Marker: 'static> IntoSystem<Marker> for F
where
    F: SystemParamFunction<Marker> + 'static,
{
    type System = FunctionSystem<F, Marker>;

    #[inline]
    fn into_system(self) -> Self::System {
        FunctionSystem::new(self)
    }
}
