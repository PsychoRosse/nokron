use crate::{Event, EventBuffer, EventStorage};

use std::{any::TypeId, collections::HashMap};

#[derive(Default)]
pub struct EventRegistry {
    events: HashMap<TypeId, Box<dyn EventStorage>>,
}

impl EventRegistry {
    pub fn update(&mut self) {
        for storage in self.events.values_mut() {
            storage.update();
        }
    }

    pub fn register<E: Event>(&mut self) {
        self.events
            .entry(TypeId::of::<E>())
            .or_insert_with(|| Box::new(EventBuffer::<E>::default()));
    }

    pub fn get<E: Event>(&self) -> Option<&EventBuffer<E>> {
        self.events
            .get(&TypeId::of::<E>())?
            .as_ref()
            .as_any()
            .downcast_ref::<EventBuffer<E>>()
    }

    pub fn get_mut<E: Event>(&mut self) -> Option<&mut EventBuffer<E>> {
        self.events
            .get_mut(&TypeId::of::<E>())?
            .as_mut()
            .as_any_mut()
            .downcast_mut::<EventBuffer<E>>()
    }

    pub fn contains<E: Event>(&self) -> bool {
        self.events.contains_key(&TypeId::of::<E>())
    }

    pub fn remove<E: Event>(&mut self) -> Option<EventBuffer<E>> {
        Some(
            *self
                .events
                .remove(&TypeId::of::<E>())?
                .into_any()
                .downcast::<EventBuffer<E>>()
                .ok()?,
        )
    }
}
