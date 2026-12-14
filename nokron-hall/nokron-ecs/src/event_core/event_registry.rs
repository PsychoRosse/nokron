use crate::{Event, EventBuffer, EventRegistryError, EventStorage};

use std::{
    any::{TypeId, type_name},
    collections::HashMap,
    panic::Location,
};

#[derive(Default)]
pub struct EventRegistry {
    storages: HashMap<TypeId, Box<dyn EventStorage>>,
}

impl EventRegistry {
    #[track_caller]
    pub fn update(&mut self) -> Result<(), EventRegistryError> {
        for storage in self.storages.values_mut() {
            storage.update();
        }

        Ok(())
    }

    pub fn register<E: Event>(&mut self) {
        self.storages
            .entry(TypeId::of::<E>())
            .or_insert_with(|| Box::new(EventBuffer::<E>::default()));
    }

    #[track_caller]
    pub fn get<E: Event>(&self) -> Result<Option<&EventBuffer<E>>, EventRegistryError> {
        let Some(storage) = self.storages.get(&TypeId::of::<E>()) else {
            return Ok(None);
        };

        let storage = storage.as_any().downcast_ref::<EventBuffer<E>>().ok_or(
            EventRegistryError::TypeMismatch {
                event: type_name::<E>(),
                location: Location::caller(),
            },
        )?;

        Ok(Some(storage))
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
