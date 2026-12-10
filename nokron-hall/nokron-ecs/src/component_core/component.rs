use std::any::Any;

pub trait Component: Any + Send + Sync {}

impl<C: Any + Send + Sync> Component for C {}
