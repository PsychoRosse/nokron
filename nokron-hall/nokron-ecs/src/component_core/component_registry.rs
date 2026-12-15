use crate::{Component, ComponentStorage, Entity, SparseSet};

use std::{any::TypeId, collections::HashMap};

#[derive(Default)]
pub struct ComponentRegistry {
    storages: HashMap<TypeId, Box<dyn ComponentStorage>>,
}

impl ComponentRegistry {
    pub fn insert<C: Component>(&mut self, entity: Entity, component: C) -> Option<C> {
        self.storage_mut_or_insert::<C>()
            .as_mut()
            .as_any_mut()
            .downcast_mut::<SparseSet<C>>()?
            .insert(entity, component)
    }

    pub fn get<C: Component>(&self, entity: Entity) -> Option<&C> {
        self.storages
            .get(&TypeId::of::<C>())?
            .as_any()
            .downcast_ref::<SparseSet<C>>()?
            .get(entity)
    }

    pub fn get_mut<C: Component>(&mut self, entity: Entity) -> Option<&mut C> {
        self.storages
            .get_mut(&TypeId::of::<C>())?
            .as_mut()
            .as_any_mut()
            .downcast_mut::<SparseSet<C>>()?
            .get_mut(entity)
    }

    pub fn find<C: Component>(&self) -> Option<&SparseSet<C>> {
        self.storages
            .get(&TypeId::of::<C>())?
            .as_any()
            .downcast_ref::<SparseSet<C>>()
    }

    pub fn find_mut<C: Component>(&mut self) -> Option<&mut SparseSet<C>> {
        self.storages
            .get_mut(&TypeId::of::<C>())?
            .as_mut()
            .as_any_mut()
            .downcast_mut::<SparseSet<C>>()
    }

    pub fn remove<C: Component>(&mut self, entity: Entity) -> Option<C> {
        self.storages
            .get_mut(&TypeId::of::<C>())?
            .as_mut()
            .as_any_mut()
            .downcast_mut::<SparseSet<C>>()?
            .remove(entity)
    }

    pub fn remove_entity(&mut self, entity: Entity) -> bool {
        let mut removed = false;

        for storage in self.storages.values_mut() {
            removed |= storage.remove(entity);
        }

        removed
    }

    pub fn contains<C: Component>(&self, entity: Entity) -> bool {
        self.get::<C>(entity).is_some()
    }

    pub fn register<C: Component>(&mut self) -> &mut Self {
        self.storage_mut_or_insert::<C>();
        self
    }

    fn storage_mut_or_insert<C: Component>(&mut self) -> &mut Box<dyn ComponentStorage> {
        self.storages
            .entry(TypeId::of::<C>())
            .or_insert_with(|| Box::new(SparseSet::<C>::default()))
    }
}
