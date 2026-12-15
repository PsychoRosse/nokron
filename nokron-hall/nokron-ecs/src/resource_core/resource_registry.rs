use crate::Resource;

use std::{any::TypeId, collections::HashMap};

#[derive(Default)]
pub struct ResourceRegistry {
    resources: HashMap<TypeId, Box<dyn Resource>>,
}

impl ResourceRegistry {
    pub fn insert<R: Resource>(&mut self, resource: R) -> Option<R> {
        self.resources
            .insert(TypeId::of::<R>(), Box::new(resource))
            .and_then(|old| old.into_any().downcast::<R>().ok().map(|old| *old))
    }

    pub fn get<R: Resource>(&self) -> Option<&R> {
        self.resources
            .get(&TypeId::of::<R>())?
            .as_ref()
            .as_any()
            .downcast_ref::<R>()
    }

    pub fn get_mut<R: Resource>(&mut self) -> Option<&mut R> {
        self.resources
            .get_mut(&TypeId::of::<R>())?
            .as_mut()
            .as_any_mut()
            .downcast_mut::<R>()
    }

    pub fn remove<R: Resource>(&mut self) -> Option<R> {
        Some(
            *self
                .resources
                .remove(&TypeId::of::<R>())?
                .into_any()
                .downcast::<R>()
                .ok()?,
        )
    }

    pub fn contains<R: Resource>(&self) -> bool {
        self.resources.contains_key(&TypeId::of::<R>())
    }
}
