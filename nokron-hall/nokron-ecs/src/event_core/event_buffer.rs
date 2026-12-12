use crate::{Event, EventStorage};

use std::{any::Any, cell::UnsafeCell, mem::swap};

pub struct EventBuffer<E: Event> {
    current: UnsafeCell<Vec<E>>,
    previous: UnsafeCell<Vec<E>>,
}

impl<E: Event> Default for EventBuffer<E> {
    fn default() -> Self {
        Self {
            current: UnsafeCell::new(Vec::new()),
            previous: UnsafeCell::new(Vec::new()),
        }
    }
}

impl<E: Event> EventBuffer<E> {
    pub fn send(&self, event: E) {
        unsafe {
            (*self.current.get()).push(event);
        }
    }

    pub fn iter(&self) -> std::slice::Iter<'_, E> {
        unsafe { (&*self.previous.get()).iter() }
    }

    pub fn len(&self) -> usize {
        unsafe { (&*self.previous.get()).len() }
    }

    pub fn is_empty(&self) -> bool {
        unsafe { (&*self.previous.get()).is_empty() }
    }
}

impl<E: Event> EventStorage for EventBuffer<E> {
    fn as_any(&self) -> &dyn Any {
        self
    }

    fn update(&self) {
        unsafe {
            let current = &mut *self.current.get();
            let previous = &mut *self.previous.get();

            swap(current, previous);
            current.clear();
        }
    }
}
