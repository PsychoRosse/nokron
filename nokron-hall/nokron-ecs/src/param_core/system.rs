use crate::{
    FunctionSystem, Scene, SystemParam, SystemParamError, SystemParamFunction, UnsafeScene,
};

pub trait System: 'static {
    fn init(&mut self, scene: &mut Scene);

    fn run(&mut self, scene: UnsafeScene) -> Result<(), SystemParamError>;
}

impl<F, Marker: 'static> System for FunctionSystem<F, Marker>
where
    F: SystemParamFunction<Marker> + 'static,
{
    fn init(&mut self, scene: &mut Scene) {
        <<F as SystemParamFunction<Marker>>::Param as SystemParam>::init(scene);
    }

    fn run(&mut self, scene: UnsafeScene) -> Result<(), SystemParamError> {
        let params = <<F as SystemParamFunction<Marker>>::Param as SystemParam>::fetch(scene)?;

        self.function.run(params);

        Ok(())
    }
}
