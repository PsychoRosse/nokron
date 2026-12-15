use crate::{Event, EventStorage};

use std::{any::Any, mem::swap, slice::Iter};

pub struct EventBuffer<E: Event> {
    current: Vec<E>,
    previous: Vec<E>,
}

impl<E: Event> Default for EventBuffer<E> {
    fn default() -> Self {
        Self {
            current: Vec::new(),
            previous: Vec::new(),
        }
    }
}

impl<E: Event> EventBuffer<E> {
    pub fn send(&mut self, event: E) {
        self.current.push(event);
    }

    pub fn iter(&self) -> Iter<'_, E> {
        self.previous.iter()
    }

    pub fn len(&self) -> usize {
        self.previous.len()
    }

    pub fn is_empty(&self) -> bool {
        self.previous.is_empty()
    }
}

impl<E: Event> EventStorage for EventBuffer<E> {
    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }

    fn into_any(self: Box<Self>) -> Box<dyn Any> {
        self
    }

    fn update(&mut self) {
        swap(&mut self.current, &mut self.previous);
        self.current.clear();
    }
}
