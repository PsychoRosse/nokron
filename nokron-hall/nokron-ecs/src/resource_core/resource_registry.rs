use crate::{Resource, ResourceRegistryError};

use std::{
    any::{TypeId, type_name},
    cell::{Ref, RefCell, RefMut},
    collections::HashMap,
    panic::Location,
};

#[derive(Default)]
pub struct ResourceRegistry {
    resources: HashMap<TypeId, Box<dyn Resource>>,
}

impl ResourceRegistry {
    #[track_caller]
    pub fn insert<R: Resource>(&mut self, resource: R) -> Result<Option<R>, ResourceRegistryError> {
        let type_id = TypeId::of::<R>();

        if let Some(old) = self.resources.get(&type_id)
            && !old.as_any().is::<RefCell<R>>()
        {
            return Err(ResourceRegistryError::TypeMismatch {
                resource: type_name::<R>(),
                location: Location::caller(),
            });
        }

        let old = self
            .resources
            .insert(type_id, Box::new(RefCell::new(resource)));

        match old {
            Some(old) => {
                let old = old.into_any().downcast::<RefCell<R>>().map_err(|_| {
                    ResourceRegistryError::TypeMismatch {
                        resource: type_name::<R>(),
                        location: Location::caller(),
                    }
                })?;

                Ok(Some(old.into_inner()))
            }
            None => Ok(None),
        }
    }

    #[track_caller]
    pub fn get<R: Resource>(&self) -> Result<Option<Ref<'_, R>>, ResourceRegistryError> {
        let Some(resource) = self.resources.get(&TypeId::of::<R>()) else {
            return Ok(None);
        };

        let resource = resource
            .as_ref()
            .as_any()
            .downcast_ref::<RefCell<R>>()
            .ok_or(ResourceRegistryError::TypeMismatch {
                resource: type_name::<R>(),
                location: Location::caller(),
            })?;

        let borrow = resource
            .try_borrow()
            .map_err(|source| ResourceRegistryError::Borrow {
                resource: type_name::<R>(),
                location: Location::caller(),
                source,
            })?;

        Ok(Some(Ref::map(borrow, |resource| resource)))
    }

    #[track_caller]
    pub fn get_mut<R: Resource>(&self) -> Result<Option<RefMut<'_, R>>, ResourceRegistryError> {
        let Some(resource) = self.resources.get(&TypeId::of::<R>()) else {
            return Ok(None);
        };

        let resource = resource
            .as_ref()
            .as_any()
            .downcast_ref::<RefCell<R>>()
            .ok_or(ResourceRegistryError::TypeMismatch {
                resource: type_name::<R>(),
                location: Location::caller(),
            })?;

        let borrow =
            resource
                .try_borrow_mut()
                .map_err(|source| ResourceRegistryError::BorrowMut {
                    resource: type_name::<R>(),
                    location: Location::caller(),
                    source,
                })?;

        Ok(Some(RefMut::map(borrow, |resource| resource)))
    }

    #[track_caller]
    pub fn remove<R: Resource>(&mut self) -> Result<Option<R>, ResourceRegistryError> {
        let Some(resource) = self.resources.remove(&TypeId::of::<R>()) else {
            return Ok(None);
        };

        Ok(Some(
            resource
                .into_any()
                .downcast::<RefCell<R>>()
                .map_err(|_| ResourceRegistryError::TypeMismatch {
                    resource: type_name::<R>(),
                    location: Location::caller(),
                })?
                .into_inner(),
        ))
    }

    pub fn contains<R: Resource>(&self) -> bool {
        self.resources.contains_key(&TypeId::of::<R>())
    }
}
