use {shipyard::Unique, std::mem::swap};

use crate::Event;

#[derive(Unique)]
pub struct EventBuffer<E: Event> {
    read: Vec<E>,
    write: Vec<E>,
}

impl<E: Event> Default for EventBuffer<E> {
    fn default() -> Self {
        Self {
            read: Vec::new(),
            write: Vec::new(),
        }
    }
}

impl<E: Event> EventBuffer<E> {
    pub fn read(&self) -> &[E] {
        &self.read
    }

    pub fn send(&mut self, event: E) {
        self.write.push(event);
    }

    pub fn update(&mut self) {
        swap(&mut self.read, &mut self.write);
        self.write.clear();
    }
}
