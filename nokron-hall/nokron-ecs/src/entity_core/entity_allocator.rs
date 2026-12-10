use crate::{Entity, EntityAllocatorError, EntitySlot};

use std::panic::Location;

#[derive(Default)]
pub struct EntityAllocator {
    generations: Vec<EntitySlot>,
    free: Vec<u32>,
    alive_count: usize,
}

impl EntityAllocator {
    #[track_caller]
    pub fn spawn(&mut self) -> Result<Entity, EntityAllocatorError> {
        if let Some(index) = self.free.pop() {
            let slot = &mut self.generations[index as usize];

            slot.alive = true;
            self.alive_count += 1;

            return Ok(Entity::new(index, slot.generation));
        }

        let index = u32::try_from(self.generations.len()).map_err(|_| {
            EntityAllocatorError::CapacityExhausted {
                location: Location::caller(),
            }
        })?;

        self.generations.push(EntitySlot {
            generation: 0,
            alive: true,
        });

        self.alive_count += 1;

        Ok(Entity::new(index, 0))
    }

    #[track_caller]
    pub fn despawn(&mut self, entity: Entity) -> Result<(), EntityAllocatorError> {
        let Some(slot) = self.generations.get_mut(entity.index() as usize) else {
            return Err(EntityAllocatorError::EntityNotAlive {
                entity,
                location: Location::caller(),
            });
        };

        if !slot.alive || slot.generation != entity.generation() {
            return Err(EntityAllocatorError::EntityNotAlive {
                entity,
                location: Location::caller(),
            });
        }

        slot.alive = false;
        self.alive_count -= 1;

        if let Some(generation) = slot.generation.checked_add(1) {
            slot.generation = generation;
            self.free.push(entity.index());
        }

        Ok(())
    }

    pub fn is_alive(&self, entity: Entity) -> bool {
        self.generations
            .get(entity.index() as usize)
            .is_some_and(|slot| slot.alive && slot.generation == entity.generation())
    }

    pub fn len(&self) -> usize {
        self.alive_count
    }

    pub fn is_empty(&self) -> bool {
        self.alive_count == 0
    }
}
