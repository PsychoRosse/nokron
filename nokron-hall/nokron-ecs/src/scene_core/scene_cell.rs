use crate::{
    Component, ComponentRegistry, ComponentRegistryError, Entity, EntityAllocator, Event,
    EventBuffer, EventRegistry, EventRegistryError, Resource, ResourceRegistry,
    ResourceRegistryError, SceneError, SparseSet,
};

use std::cell::UnsafeCell;

#[derive(Default)]
pub struct SceneCell {
    entities: UnsafeCell<EntityAllocator>,
    components: UnsafeCell<ComponentRegistry>,
    resources: UnsafeCell<ResourceRegistry>,
    events: UnsafeCell<EventRegistry>,
}

impl SceneCell {
    pub fn spawn(&self) -> Result<Entity, SceneError> {
        unsafe { Ok((*self.entities.get()).spawn()?) }
    }

    pub fn despawn(&self, entity: Entity) -> Result<(), SceneError> {
        unsafe {
            (*self.entities.get()).despawn(entity)?;
            (*self.components.get()).remove_entity(entity);
        }

        Ok(())
    }

    pub fn is_alive(&self, entity: Entity) -> bool {
        unsafe { (*self.entities.get()).is_alive(entity) }
    }

    pub fn len(&self) -> usize {
        unsafe { (*self.entities.get()).len() }
    }

    pub fn is_empty(&self) -> bool {
        unsafe { (*self.entities.get()).is_empty() }
    }
}

impl SceneCell {
    pub fn insert_component<C: Component>(
        &self,
        entity: Entity,
        component: C,
    ) -> Result<Option<C>, SceneError> {
        unsafe {
            if !(*self.entities.get()).is_alive(entity) {
                return Ok(None);
            }

            Ok((*self.components.get()).insert(entity, component)?)
        }
    }

    pub fn remove_component<C: Component>(&self, entity: Entity) -> Result<Option<C>, SceneError> {
        unsafe { Ok((*self.components.get()).remove::<C>(entity)?) }
    }

    pub fn register_component<C: Component>(&self) {
        unsafe {
            (*self.components.get()).register::<C>();
        }
    }

    pub fn find_component<C: Component>(&self) -> Result<&SparseSet<C>, ComponentRegistryError> {
        unsafe { (*self.components.get()).find::<C>() }
    }

    pub fn find_component_mut<C: Component>(
        &self,
    ) -> Result<&mut SparseSet<C>, ComponentRegistryError> {
        unsafe { (*self.components.get()).find_mut::<C>() }
    }
}

impl SceneCell {
    pub fn insert_res<R: Resource>(&self, resource: R) -> Result<Option<R>, SceneError> {
        unsafe { Ok((*self.resources.get()).insert(resource)?) }
    }

    pub fn get_res<R: Resource>(&self) -> Result<Option<&R>, ResourceRegistryError> {
        unsafe { (*self.resources.get()).get::<R>() }
    }

    pub fn get_res_mut<R: Resource>(&self) -> Result<Option<&mut R>, ResourceRegistryError> {
        unsafe { (*self.resources.get()).get_mut::<R>() }
    }

    pub fn remove_res<R: Resource>(&self) -> Result<Option<R>, SceneError> {
        unsafe { Ok((*self.resources.get()).remove::<R>()?) }
    }
}

impl SceneCell {
    pub fn register_event<E: Event>(&self) {
        unsafe {
            (*self.events.get()).register::<E>();
        }
    }

    pub fn get_event<E: Event>(&self) -> Result<Option<&EventBuffer<E>>, EventRegistryError> {
        unsafe { (*self.events.get()).get::<E>() }
    }

    pub fn get_event_mut<E: Event>(
        &self,
    ) -> Result<Option<&mut EventBuffer<E>>, EventRegistryError> {
        unsafe { (*self.events.get()).get_mut::<E>() }
    }

    pub fn get_event_now<E: Event>(&self) -> Option<&EventBuffer<E>> {
        unsafe { (*self.events.get()).get::<E>().unwrap() }
    }

    pub fn events_update(&self) -> Result<(), EventRegistryError> {
        unsafe { (*self.events.get()).update() }
    }
}
