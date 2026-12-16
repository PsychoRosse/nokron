use crate::{ComponentRegistry, Entity};

pub trait Bundle {
    fn insert(self, entity: Entity, components: &mut ComponentRegistry);
}
