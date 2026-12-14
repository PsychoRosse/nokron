use crate::{Event, EventBuffer, EventStorage, Resource};

use std::{any::TypeId, collections::HashMap};

#[derive(Default)]
pub struct EventRegistry {
    storages: HashMap<TypeId, Box<dyn EventStorage>>,
}

impl EventRegistry {
    pub fn update(&mut self) {
        for storage in self.storages.values_mut() {
            storage.update();
        }
    }

    pub fn register<E: Event>(&mut self) {
        self.storages
            .entry(TypeId::of::<E>())
            .or_insert_with(|| Box::new(EventBuffer::<E>::default()));
    }

    pub fn get<E: Event>(&self) -> Option<&EventBuffer<E>> {
        let storage = self.storages.get(&TypeId::of::<E>())?;

        Some(
            storage
                .as_any()
                .downcast_ref::<EventBuffer<E>>()
                .expect("Event storage type mismatch"),
        )
    }

    pub fn get_mut<E: Event>(&mut self) -> Option<&mut EventBuffer<E>> {
        let storage = self.storages.get_mut(&TypeId::of::<E>())?;

        Some(
            storage
                .as_any_mut()
                .downcast_mut::<EventBuffer<E>>()
                .expect("Event storage type mismatch"),
        )
    }

    pub fn contains<E: Event>(&self) -> bool {
        self.storages.contains_key(&TypeId::of::<E>())
    }

    pub fn len(&self) -> usize {
        self.storages.len()
    }

    pub fn is_empty(&self) -> bool {
        self.storages.is_empty()
    }
}
