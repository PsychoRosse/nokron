use crate::{Event, Scene, SystemParam, SystemParamError};

use std::{any::type_name, cell::Ref, panic::Location, slice::Iter};

pub struct Listener<'w, E: Event> {
    events: Ref<'w, [E]>,
}
impl<'w, E: Event> Listener<'w, E> {
    pub(crate) fn new(events: Ref<'w, [E]>) -> Self {
        Self { events }
    }
}

impl<E: Event> Listener<'_, E> {
    pub fn iter(&self) -> Iter<'_, E> {
        self.events.iter()
    }

    pub fn len(&self) -> usize {
        self.events.len()
    }

    pub fn is_empty(&self) -> bool {
        self.events.is_empty()
    }
}

impl<E: Event> SystemParam for Listener<'_, E> {
    type Item<'w> = Listener<'w, E>;

    fn init(scene: &mut Scene) {
        scene.register_event::<E>();
    }

    #[track_caller]
    fn fetch(scene: &Scene) -> Result<Self::Item<'_>, SystemParamError> {
        let location = Location::caller();

        let buffer = scene
            .get_event::<E>()?
            .ok_or(SystemParamError::EventNotRegistered {
                event: type_name::<E>(),
                location,
            })?;

        let events = buffer.iter()?;

        Ok(Listener::new(events))
    }
}
