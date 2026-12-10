use crate::{Event, EventBufferError, EventStorage};

use std::{
    any::{Any, type_name},
    cell::{Ref, RefCell},
    mem::swap,
    panic::Location,
};

pub struct EventBuffer<E: Event> {
    current: RefCell<Vec<E>>,
    previous: RefCell<Vec<E>>,
}

impl<E: Event> Default for EventBuffer<E> {
    fn default() -> Self {
        Self {
            current: RefCell::new(Vec::new()),
            previous: RefCell::new(Vec::new()),
        }
    }
}

impl<E: Event> EventBuffer<E> {
    #[track_caller]
    pub fn send(&self, event: E) -> Result<(), EventBufferError> {
        self.current
            .try_borrow_mut()
            .map_err(|source| EventBufferError::BorrowMut {
                event: type_name::<E>(),
                location: Location::caller(),
                source,
            })?
            .push(event);

        Ok(())
    }

    #[track_caller]
    pub fn iter(&self) -> Result<Ref<'_, [E]>, EventBufferError> {
        Ok(Ref::map(
            self.previous
                .try_borrow()
                .map_err(|source| EventBufferError::Borrow {
                    event: type_name::<E>(),
                    location: Location::caller(),
                    source,
                })?,
            |events| events.as_slice(),
        ))
    }

    #[track_caller]
    pub fn len(&self) -> Result<usize, EventBufferError> {
        Ok(self
            .previous
            .try_borrow()
            .map_err(|source| EventBufferError::Borrow {
                event: type_name::<E>(),
                location: Location::caller(),
                source,
            })?
            .len())
    }

    #[track_caller]
    pub fn is_empty(&self) -> Result<bool, EventBufferError> {
        Ok(self
            .previous
            .try_borrow()
            .map_err(|source| EventBufferError::Borrow {
                event: type_name::<E>(),
                location: Location::caller(),
                source,
            })?
            .is_empty())
    }
}

impl<E: Event> EventStorage for EventBuffer<E> {
    fn as_any(&self) -> &dyn Any {
        self
    }

    #[track_caller]
    fn update(&self) -> Result<(), EventBufferError> {
        let mut current =
            self.current
                .try_borrow_mut()
                .map_err(|source| EventBufferError::BorrowMut {
                    event: type_name::<E>(),
                    location: Location::caller(),
                    source,
                })?;

        let mut previous =
            self.previous
                .try_borrow_mut()
                .map_err(|source| EventBufferError::BorrowMut {
                    event: type_name::<E>(),
                    location: Location::caller(),
                    source,
                })?;

        swap(&mut *current, &mut *previous);

        current.clear();

        Ok(())
    }
}
