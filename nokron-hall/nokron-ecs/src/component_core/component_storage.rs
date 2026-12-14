use crate::Entity;

use std::any::Any;

pub trait ComponentStorage: Any + Send + Sync {
    fn as_any(&self) -> &dyn Any;

    fn as_any_mut(&mut self) -> &mut dyn Any;

    fn remove(&mut self, entity: Entity) -> bool;
}
