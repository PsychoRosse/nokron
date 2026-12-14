use crate::Resource;

use std::{any::TypeId, collections::HashMap};

#[derive(Default)]
pub struct ResourceRegistry {
    resources: HashMap<TypeId, Box<dyn Resource>>,
}

impl ResourceRegistry {
    pub fn insert<R: Resource>(&mut self, resource: R) -> Option<R> {
        let type_id = TypeId::of::<R>();

        self.resources
            .insert(type_id, Box::new(resource))
            .map(|old| {
                *old.into_any()
                    .downcast::<R>()
                    .expect("Resource type mismatch")
            })
    }

    pub fn get<R: Resource>(&self) -> Option<&R> {
        self.resources
            .get(&TypeId::of::<R>())?
            .as_ref()
            .as_any()
            .downcast_ref::<R>()
            .or_else(|| panic!("Resource type mismatch"))
    }

    pub fn get_mut<R: Resource>(&mut self) -> Option<&mut R> {
        self.resources
            .get_mut(&TypeId::of::<R>())?
            .as_mut()
            .as_any_mut()
            .downcast_mut::<R>()
            .or_else(|| panic!("Resource type mismatch"))
    }

    pub fn remove<R: Resource>(&mut self) -> Option<R> {
        self.resources.remove(&TypeId::of::<R>()).map(|resource| {
            *resource
                .into_any()
                .downcast::<R>()
                .expect("Resource type mismatch")
        })
    }

    pub fn contains<R: Resource>(&self) -> bool {
        self.resources.contains_key(&TypeId::of::<R>())
    }

    pub fn len(&self) -> usize {
        self.resources.len()
    }

    pub fn is_empty(&self) -> bool {
        self.resources.is_empty()
    }
}
