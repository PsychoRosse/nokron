use crate::Entity;

pub trait JoinAccess {
    type Pointer: Copy;
    type Item<'a>
    where
        Self: 'a;

    fn into_pointer(self) -> Self::Pointer;

    fn entities(pointer: Self::Pointer) -> (*const Entity, usize);

    fn get<'a>(pointer: Self::Pointer, entity: Entity) -> Option<Self::Item<'a>>
    where
        Self: 'a;
}
