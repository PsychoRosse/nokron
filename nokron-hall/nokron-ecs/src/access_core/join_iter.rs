use crate::{Entity, JoinTuple};

use std::marker::PhantomData;

pub struct JoinIter<'a, T: JoinTuple + 'a> {
    pointers: T::Pointers,
    entities: *const Entity,
    len: usize,
    index: usize,
    marker: PhantomData<(&'a mut (), T)>,
}

impl<'a, T: JoinTuple + 'a> JoinIter<'a, T> {
    pub(crate) fn new(accesses: T) -> Self {
        let pointers = accesses.into_pointers();

        let (entities, len) = unsafe { T::entities(&pointers) };

        Self {
            pointers,
            entities,
            len,
            index: 0,
            marker: PhantomData,
        }
    }
}

impl<'a, T: JoinTuple + 'a> Iterator for JoinIter<'a, T> {
    type Item = (Entity, T::Item<'a>);

    fn next(&mut self) -> Option<Self::Item> {
        while self.index < self.len {
            let entity = unsafe { *self.entities.add(self.index) };

            self.index += 1;

            let Some(item) = (unsafe { T::get(&mut self.pointers, entity) }) else {
                continue;
            };

            return Some((entity, item));
        }

        None
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (0, Some(self.len - self.index))
    }
}
