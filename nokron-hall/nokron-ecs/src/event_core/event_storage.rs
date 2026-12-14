use std::any::Any;

pub trait EventStorage: Any + Send + Sync {
    fn as_any(&self) -> &dyn Any;

    fn as_sny_mut(&mut self) -> &mut dyn Any;

    fn update(&mut self);
}
