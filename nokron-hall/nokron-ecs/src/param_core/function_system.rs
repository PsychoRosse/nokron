pub struct FunctionSystem<F, Marker> {
    pub(crate) function: F,
    marker: std::marker::PhantomData<fn() -> Marker>,
}

impl<F, Marker> FunctionSystem<F, Marker> {
    pub(crate) fn new(function: F) -> Self {
        Self {
            function,
            marker: std::marker::PhantomData,
        }
    }
}
