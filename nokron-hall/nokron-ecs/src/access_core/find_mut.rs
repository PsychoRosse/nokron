use crate::{Component, Entity, JoinAccess, Scene, SparseSet, SystemParam, SystemParamError};

use std::{cell::RefMut, ptr::from_mut};

pub struct FindMut<'a, C: Component> {
    storage: RefMut<'a, SparseSet<C>>,
}

impl<'a, C: Component> FindMut<'a, C> {
    pub(crate) fn new(storage: RefMut<'a, SparseSet<C>>) -> Self {
        Self { storage }
    }
}

impl<C: Component> FindMut<'_, C> {
    pub(crate) fn as_mut_ptr(&mut self) -> *mut SparseSet<C> {
        from_mut(&mut *self.storage)
    }

    pub fn get(&self, entity: Entity) -> Option<&C> {
        self.storage.get(entity)
    }

    pub fn get_mut(&mut self, entity: Entity) -> Option<&mut C> {
        self.storage.get_mut(entity)
    }

    pub fn contains(&self, entity: Entity) -> bool {
        self.storage.contains(entity)
    }

    pub fn iter(&self) -> impl Iterator<Item = (Entity, &C)> {
        self.storage.iter()
    }

    pub fn iter_mut(&mut self) -> impl Iterator<Item = (Entity, &mut C)> {
        self.storage.iter_mut()
    }

    pub fn len(&self) -> usize {
        self.storage.len()
    }

    pub fn is_empty(&self) -> bool {
        self.storage.is_empty()
    }
}

impl<C: Component> SystemParam for FindMut<'_, C> {
    type Item<'w> = FindMut<'w, C>;

    fn init(scene: &mut Scene) {
        scene.register_component::<C>();
    }

    #[track_caller]
    fn fetch(scene: &Scene) -> Result<Self::Item<'_>, SystemParamError> {
        Ok(FindMut::new(scene.find_component_mut::<C>()?))
    }
}

unsafe impl<C: Component> JoinAccess for &mut FindMut<'_, C> {
    type Pointer = *mut SparseSet<C>;
    type Item<'a>
        = &'a mut C
    where
        Self: 'a;

    fn into_pointer(self) -> Self::Pointer {
        self.as_mut_ptr()
    }

    unsafe fn entities(pointer: Self::Pointer) -> (*const Entity, usize) {
        unsafe { (&*pointer).entities_ptr_len() }
    }

    unsafe fn get<'a>(pointer: Self::Pointer, entity: Entity) -> Option<Self::Item<'a>>
    where
        Self: 'a,
    {
        unsafe { (&mut *pointer).get_mut(entity) }
    }
}
