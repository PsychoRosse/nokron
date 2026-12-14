use std::marker::PhantomData;

pub struct FunctionSystem<F, Marker> {
    pub(crate) function: F,
    marker: PhantomData<fn() -> Marker>,
}

impl<F, Marker> FunctionSystem<F, Marker> {
    pub(crate) fn new(function: F) -> Self {
        Self {
            function,
            marker: PhantomData,
        }
    }
}
