use crate::{Resource, ResourceRegistryError};

use std::{
    any::{TypeId, type_name},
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

        let old = self.resources.insert(type_id, Box::new(resource));

        match old {
            Some(old) => {
                let old = old.into_any().downcast::<R>().map_err(|_| {
                    ResourceRegistryError::TypeMismatch {
                        resource: type_name::<R>(),
                        location: Location::caller(),
                    }
                })?;

                Ok(Some(*old))
            }
            None => Ok(None),
        }
    }

    #[track_caller]
    pub fn get<R: Resource>(&self) -> Result<Option<&R>, ResourceRegistryError> {
        let Some(resource) = self.resources.get(&TypeId::of::<R>()) else {
            return Ok(None);
        };

        let resource =
            resource
                .as_any()
                .downcast_ref::<R>()
                .ok_or(ResourceRegistryError::TypeMismatch {
                    resource: type_name::<R>(),
                    location: Location::caller(),
                })?;

        Ok(Some(resource))
    }

    #[track_caller]
    pub fn get_mut<R: Resource>(&mut self) -> Result<Option<&mut R>, ResourceRegistryError> {
        let Some(resource) = self.resources.get_mut(&TypeId::of::<R>()) else {
            return Ok(None);
        };

        let resource = resource.as_any_mut().downcast_mut::<R>().ok_or(
            ResourceRegistryError::TypeMismatch {
                resource: type_name::<R>(),
                location: Location::caller(),
            },
        )?;

        Ok(Some(resource))
    }

    #[track_caller]
    pub fn remove<R: Resource>(&mut self) -> Result<Option<R>, ResourceRegistryError> {
        let Some(resource) = self.resources.remove(&TypeId::of::<R>()) else {
            return Ok(None);
        };

        let resource = resource.into_any().downcast::<R>().map_err(|_| {
            ResourceRegistryError::TypeMismatch {
                resource: type_name::<R>(),
                location: Location::caller(),
            }
        })?;

        Ok(Some(*resource))
    }

    pub fn contains<R: Resource>(&self) -> bool {
        self.resources.contains_key(&TypeId::of::<R>())
    }
}
