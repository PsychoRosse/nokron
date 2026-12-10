#![allow(clippy::missing_errors_doc)]

use crate::{Component, ComponentRegistryError, ComponentStorage, Entity, SparseSet};

use std::{
    any::{TypeId, type_name},
    cell::{Ref, RefCell, RefMut},
    collections::HashMap,
    panic::Location,
};

#[derive(Default)]
pub struct ComponentRegistry {
    storages: HashMap<TypeId, RefCell<Box<dyn ComponentStorage>>>,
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
            .get_mut()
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
    pub fn get<C: Component>(
        &self,
        entity: Entity,
    ) -> Result<Option<Ref<'_, C>>, ComponentRegistryError> {
        let Some(storage) = self.storage::<C>() else {
            return Ok(None);
        };

        let storage = storage
            .try_borrow()
            .map_err(|source| ComponentRegistryError::Borrow {
                component: type_name::<C>(),
                location: Location::caller(),
                source,
            })?;

        let storage = Ref::filter_map(storage, |storage| {
            storage.as_ref().as_any().downcast_ref::<SparseSet<C>>()
        })
        .map_err(|_| ComponentRegistryError::TypeMismatch {
            component: type_name::<C>(),
            location: Location::caller(),
        })?;

        Ok(Ref::filter_map(storage, |storage| storage.get(entity)).ok())
    }

    #[track_caller]
    pub fn get_mut<C: Component>(
        &self,
        entity: Entity,
    ) -> Result<Option<RefMut<'_, C>>, ComponentRegistryError> {
        let Some(storage) = self.storage::<C>() else {
            return Ok(None);
        };

        let storage =
            storage
                .try_borrow_mut()
                .map_err(|source| ComponentRegistryError::BorrowMut {
                    component: type_name::<C>(),
                    location: Location::caller(),
                    source,
                })?;

        let storage = RefMut::filter_map(storage, |storage| {
            storage.as_mut().as_any_mut().downcast_mut::<SparseSet<C>>()
        })
        .map_err(|_| ComponentRegistryError::TypeMismatch {
            component: type_name::<C>(),
            location: Location::caller(),
        })?;

        Ok(RefMut::filter_map(storage, |storage| storage.get_mut(entity)).ok())
    }

    #[track_caller]
    pub fn find<C: Component>(&self) -> Result<Ref<'_, SparseSet<C>>, ComponentRegistryError> {
        let storage = self
            .storage::<C>()
            .ok_or(ComponentRegistryError::NotRegistered {
                component: type_name::<C>(),
                location: Location::caller(),
            })?;

        let storage = storage
            .try_borrow()
            .map_err(|source| ComponentRegistryError::Borrow {
                component: type_name::<C>(),
                location: Location::caller(),
                source,
            })?;

        Ref::filter_map(storage, |storage| {
            storage.as_ref().as_any().downcast_ref::<SparseSet<C>>()
        })
        .map_err(|_| ComponentRegistryError::TypeMismatch {
            component: type_name::<C>(),
            location: Location::caller(),
        })
    }

    #[track_caller]
    pub fn find_mut<C: Component>(
        &self,
    ) -> Result<RefMut<'_, SparseSet<C>>, ComponentRegistryError> {
        let storage = self
            .storage::<C>()
            .ok_or(ComponentRegistryError::NotRegistered {
                component: type_name::<C>(),
                location: Location::caller(),
            })?;

        let storage =
            storage
                .try_borrow_mut()
                .map_err(|source| ComponentRegistryError::BorrowMut {
                    component: type_name::<C>(),
                    location: Location::caller(),
                    source,
                })?;

        RefMut::filter_map(storage, |storage| {
            storage.as_mut().as_any_mut().downcast_mut::<SparseSet<C>>()
        })
        .map_err(|_| ComponentRegistryError::TypeMismatch {
            component: type_name::<C>(),
            location: Location::caller(),
        })
    }

    #[track_caller]
    pub fn remove<C: Component>(
        &self,
        entity: Entity,
    ) -> Result<Option<C>, ComponentRegistryError> {
        let Some(storage) = self.storage::<C>() else {
            return Ok(None);
        };

        let mut storage =
            storage
                .try_borrow_mut()
                .map_err(|source| ComponentRegistryError::BorrowMut {
                    component: type_name::<C>(),
                    location: Location::caller(),
                    source,
                })?;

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
            removed |= storage.get_mut().as_mut().remove(entity);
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
}

impl ComponentRegistry {
    fn storage<C: Component>(&self) -> Option<&RefCell<Box<dyn ComponentStorage>>> {
        self.storages.get(&TypeId::of::<C>())
    }

    fn storage_mut_or_insert<C: Component>(&mut self) -> &mut RefCell<Box<dyn ComponentStorage>> {
        self.storages
            .entry(TypeId::of::<C>())
            .or_insert_with(|| RefCell::new(Box::new(SparseSet::<C>::default())))
    }
}
