use crate::Entity;

pub unsafe trait JoinAccess {
    type Pointer: Copy;
    type Item<'a>
    where
        Self: 'a;

    fn into_pointer(self) -> Self::Pointer;

    unsafe fn entities(pointer: Self::Pointer) -> (*const Entity, usize);

    unsafe fn get<'a>(pointer: Self::Pointer, entity: Entity) -> Option<Self::Item<'a>>
    where
        Self: 'a;
}
