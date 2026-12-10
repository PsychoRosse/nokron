use crate::SystemParam;

pub trait SystemParamFunction<Marker> {
    type Param: SystemParam;

    fn run(&mut self, params: <Self::Param as SystemParam>::Item<'_>);
}

impl<F> SystemParamFunction<fn() -> ()> for F
where
    F: FnMut(),
{
    type Param = ();

    fn run<'w>(&mut self, (): ()) {
        self();
    }
}
