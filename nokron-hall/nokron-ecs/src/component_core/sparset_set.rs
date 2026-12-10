use crate::{Component, ComponentStorage, Entity};

use std::any::Any;

pub struct SparseSet<C> {
    sparse: Vec<usize>,
    dense: Vec<Entity>,
    components: Vec<C>,
}

impl<C> Default for SparseSet<C> {
    fn default() -> Self {
        Self {
            sparse: Vec::new(),
            dense: Vec::new(),
            components: Vec::new(),
        }
    }
}

impl<C> SparseSet<C> {
    const EMPTY: usize = usize::MAX;
}

impl<C> SparseSet<C> {
    pub fn insert(&mut self, entity: Entity, component: C) -> Option<C> {
        let index = entity.index() as usize;

        if index >= self.sparse.len() {
            self.sparse.resize(index + 1, Self::EMPTY);
        }

        let dense_index = self.sparse[index];

        if dense_index != Self::EMPTY {
            let existing = self.dense[dense_index];

            if existing == entity {
                return Some(std::mem::replace(
                    &mut self.components[dense_index],
                    component,
                ));
            }

            self.remove_at(dense_index);
        }

        let dense_index = self.dense.len();

        self.sparse[index] = dense_index;
        self.dense.push(entity);
        self.components.push(component);

        None
    }

    pub fn get(&self, entity: Entity) -> Option<&C> {
        let index = entity.index() as usize;
        let dense_index = *self.sparse.get(index)?;

        if dense_index == Self::EMPTY || self.dense[dense_index] != entity {
            return None;
        }

        self.components.get(dense_index)
    }

    pub fn get_mut(&mut self, entity: Entity) -> Option<&mut C> {
        let index = entity.index() as usize;
        let dense_index = *self.sparse.get(index)?;

        if dense_index == Self::EMPTY || self.dense[dense_index] != entity {
            return None;
        }

        self.components.get_mut(dense_index)
    }

    pub fn remove(&mut self, entity: Entity) -> Option<C> {
        let index = entity.index() as usize;
        let dense_index = *self.sparse.get(index)?;

        if dense_index == Self::EMPTY || self.dense[dense_index] != entity {
            return None;
        }

        Some(self.remove_at(dense_index))
    }

    pub fn iter(&self) -> impl Iterator<Item = (Entity, &C)> {
        self.dense.iter().copied().zip(self.components.iter())
    }

    pub fn iter_mut(&mut self) -> impl Iterator<Item = (Entity, &mut C)> {
        self.dense.iter().copied().zip(self.components.iter_mut())
    }

    pub fn contains(&self, entity: Entity) -> bool {
        self.get(entity).is_some()
    }

    pub fn len(&self) -> usize {
        self.components.len()
    }

    pub fn is_empty(&self) -> bool {
        self.components.is_empty()
    }

    pub(crate) fn entities_ptr_len(&self) -> (*const Entity, usize) {
        (self.dense.as_ptr(), self.dense.len())
    }

    fn remove_at(&mut self, dense_index: usize) -> C {
        let removed = self.dense.swap_remove(dense_index);
        let component = self.components.swap_remove(dense_index);

        self.sparse[removed.index() as usize] = Self::EMPTY;

        if dense_index < self.dense.len() {
            let moved = self.dense[dense_index];
            self.sparse[moved.index() as usize] = dense_index;
        }

        component
    }
}

impl<C: Component> ComponentStorage for SparseSet<C> {
    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }

    fn remove(&mut self, entity: Entity) -> bool {
        self.remove(entity).is_some()
    }
}
