use crate::{Component, ComponentStorage, Entity, SparseSet};

use std::{any::TypeId, collections::HashMap};

#[derive(Default)]
pub struct ComponentRegistry {
    storages: HashMap<TypeId, Box<dyn ComponentStorage>>,
}

impl ComponentRegistry {
    pub fn insert<C: Component>(&mut self, entity: Entity, component: C) -> Option<C> {
        let storage = self
            .storage_mut_or_insert::<C>()
            .as_mut()
            .as_any_mut()
            .downcast_mut::<SparseSet<C>>()
            .expect("Сomponent storage type mismatch");

        storage.insert(entity, component)
    }

    pub fn get<C: Component>(&self, entity: Entity) -> Option<&C> {
        let storage = self.storages.get(&TypeId::of::<C>())?;

        let storage = storage
            .as_any()
            .downcast_ref::<SparseSet<C>>()
            .expect("Сomponent storage type mismatch");

        storage.get(entity)
    }

    pub fn get_mut<C: Component>(&mut self, entity: Entity) -> Option<&mut C> {
        let storage = self.storages.get_mut(&TypeId::of::<C>())?;

        let storage = storage
            .as_mut()
            .as_any_mut()
            .downcast_mut::<SparseSet<C>>()
            .expect("Сomponent storage type mismatch");

        storage.get_mut(entity)
    }

    pub fn find<C: Component>(&self) -> Option<&SparseSet<C>> {
        let storage = self.storages.get(&TypeId::of::<C>())?;

        Some(
            storage
                .as_any()
                .downcast_ref::<SparseSet<C>>()
                .expect("Component storage type mismatch"),
        )
    }

    pub fn find_mut<C: Component>(&mut self) -> Option<&mut SparseSet<C>> {
        let storage = self.storages.get_mut(&TypeId::of::<C>())?;

        Some(
            storage
                .as_mut()
                .as_any_mut()
                .downcast_mut::<SparseSet<C>>()
                .expect("Component storage type mismatch"),
        )
    }

    pub fn remove<C: Component>(&mut self, entity: Entity) -> Option<C> {
        let storage = self.storages.get_mut(&TypeId::of::<C>())?;

        let storage = storage
            .as_mut()
            .as_any_mut()
            .downcast_mut::<SparseSet<C>>()
            .expect("Component storage type mismatch");

        storage.remove(entity)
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

    pub fn len(&self) -> usize {
        self.storages.len()
    }

    pub fn is_empty(&self) -> bool {
        self.storages.is_empty()
    }

    fn storage_mut_or_insert<C: Component>(&mut self) -> &mut Box<dyn ComponentStorage> {
        self.storages
            .entry(TypeId::of::<C>())
            .or_insert_with(|| Box::new(SparseSet::<C>::default()))
    }
}
