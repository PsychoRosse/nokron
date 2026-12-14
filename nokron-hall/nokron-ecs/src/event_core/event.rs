use std::any::Any;

pub trait Event: Any + Send + Sync {}

impl<E: Any + Send + Sync> Event for E {}
