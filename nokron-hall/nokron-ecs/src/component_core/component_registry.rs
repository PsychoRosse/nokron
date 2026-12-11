use crate::{Component, ComponentRegistryError, ComponentStorage, Entity, SparseSet};

use std::{
    any::{TypeId, type_name},
    collections::HashMap,
    panic::Location,
};

#[derive(Default)]
pub struct ComponentRegistry {
    storages: HashMap<TypeId, Box<dyn ComponentStorage>>,
}

impl ComponentRegistry {
    #[track_caller]
    pub fn insert<C: Component>(
        &mut self,
        entity: Entity,
        component: C,
    ) -> Result<Option<C>, ComponentRegistryError> {
        let storage = self
            .storage_mut_or_insert::<C>()
            .as_mut()
            .as_any_mut()
            .downcast_mut::<SparseSet<C>>()
            .ok_or(ComponentRegistryError::TypeMismatch {
                component: type_name::<C>(),
                location: Location::caller(),
            })?;

        Ok(storage.insert(entity, component))
    }

    #[track_caller]
    pub fn get<C: Component>(&self, entity: Entity) -> Result<Option<&C>, ComponentRegistryError> {
        let Some(storage) = self.storages.get(&TypeId::of::<C>()) else {
            return Ok(None);
        };

        let storage = storage.as_any().downcast_ref::<SparseSet<C>>().ok_or(
            ComponentRegistryError::TypeMismatch {
                component: type_name::<C>(),
                location: Location::caller(),
            },
        )?;

        Ok(storage.get(entity))
    }

    #[track_caller]
    pub fn get_mut<C: Component>(
        &mut self,
        entity: Entity,
    ) -> Result<Option<&mut C>, ComponentRegistryError> {
        let Some(storage) = self.storages.get_mut(&TypeId::of::<C>()) else {
            return Ok(None);
        };

        let storage = storage
            .as_mut()
            .as_any_mut()
            .downcast_mut::<SparseSet<C>>()
            .ok_or(ComponentRegistryError::TypeMismatch {
                component: type_name::<C>(),
                location: Location::caller(),
            })?;

        Ok(storage.get_mut(entity))
    }

    #[track_caller]
    pub fn find<C: Component>(&self) -> Result<&SparseSet<C>, ComponentRegistryError> {
        let storage =
            self.storages
                .get(&TypeId::of::<C>())
                .ok_or(ComponentRegistryError::NotRegistered {
                    component: type_name::<C>(),
                    location: Location::caller(),
                })?;

        storage.as_any().downcast_ref::<SparseSet<C>>().ok_or(
            ComponentRegistryError::TypeMismatch {
                component: type_name::<C>(),
                location: Location::caller(),
            },
        )
    }

    #[track_caller]
    pub fn find_mut<C: Component>(&mut self) -> Result<&mut SparseSet<C>, ComponentRegistryError> {
        let storage = self.storages.get_mut(&TypeId::of::<C>()).ok_or(
            ComponentRegistryError::NotRegistered {
                component: type_name::<C>(),
                location: Location::caller(),
            },
        )?;

        storage
            .as_mut()
            .as_any_mut()
            .downcast_mut::<SparseSet<C>>()
            .ok_or(ComponentRegistryError::TypeMismatch {
                component: type_name::<C>(),
                location: Location::caller(),
            })
    }

    #[track_caller]
    pub fn remove<C: Component>(
        &mut self,
        entity: Entity,
    ) -> Result<Option<C>, ComponentRegistryError> {
        let Some(storage) = self.storages.get_mut(&TypeId::of::<C>()) else {
            return Ok(None);
        };

        let storage = storage
            .as_mut()
            .as_any_mut()
            .downcast_mut::<SparseSet<C>>()
            .ok_or(ComponentRegistryError::TypeMismatch {
                component: type_name::<C>(),
                location: Location::caller(),
            })?;

        Ok(storage.remove(entity))
    }

    pub fn remove_entity(&mut self, entity: Entity) -> bool {
        let mut removed = false;

        for storage in self.storages.values_mut() {
            removed |= storage.remove(entity);
        }

        removed
    }

    pub fn contains<C: Component>(&self, entity: Entity) -> Result<bool, ComponentRegistryError> {
        Ok(self.get::<C>(entity)?.is_some())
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
