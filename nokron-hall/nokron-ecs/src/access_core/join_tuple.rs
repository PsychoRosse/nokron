use crate::Entity;

pub unsafe trait JoinTuple {
    type Pointers;
    type Item<'a>
    where
        Self: 'a;

    fn into_pointers(self) -> Self::Pointers;

    unsafe fn entities(pointers: &Self::Pointers) -> (*const Entity, usize);

    unsafe fn get<'a>(pointers: &mut Self::Pointers, entity: Entity) -> Option<Self::Item<'a>>
    where
        Self: 'a;
}
