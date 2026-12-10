use crate::{Component, Entity, JoinAccess, Scene, SparseSet, SystemParam, SystemParamError};

use std::{cell::Ref, ptr::from_ref};

pub struct Find<'a, C: Component> {
    storage: Ref<'a, SparseSet<C>>,
}

impl<'a, C: Component> Find<'a, C> {
    pub(crate) fn new(storage: Ref<'a, SparseSet<C>>) -> Self {
        Self { storage }
    }
}

impl<C: Component> Find<'_, C> {
    pub(crate) fn as_ptr(&self) -> *const SparseSet<C> {
        from_ref(&*self.storage)
    }

    pub fn get(&self, entity: Entity) -> Option<&C> {
        self.storage.get(entity)
    }

    pub fn contains(&self, entity: Entity) -> bool {
        self.storage.contains(entity)
    }

    pub fn iter(&self) -> impl Iterator<Item = (Entity, &C)> {
        self.storage.iter()
    }

    pub fn len(&self) -> usize {
        self.storage.len()
    }

    pub fn is_empty(&self) -> bool {
        self.storage.is_empty()
    }
}

impl<C: Component> SystemParam for Find<'_, C> {
    type Item<'w> = Find<'w, C>;

    fn init(scene: &mut Scene) {
        scene.register_component::<C>();
    }

    #[track_caller]
    fn fetch(scene: &Scene) -> Result<Self::Item<'_>, SystemParamError> {
        Ok(Find::new(scene.find_component::<C>()?))
    }
}

unsafe impl<C: Component> JoinAccess for &Find<'_, C> {
    type Pointer = *const SparseSet<C>;
    type Item<'a>
        = &'a C
    where
        Self: 'a;

    fn into_pointer(self) -> Self::Pointer {
        self.as_ptr()
    }

    unsafe fn entities(pointer: Self::Pointer) -> (*const Entity, usize) {
        unsafe { (&*pointer).entities_ptr_len() }
    }

    unsafe fn get<'a>(pointer: Self::Pointer, entity: Entity) -> Option<Self::Item<'a>>
    where
        Self: 'a,
    {
        unsafe { (&*pointer).get(entity) }
    }
}
