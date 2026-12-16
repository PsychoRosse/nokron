use crate::{
    Bundle, Component, Entity, Event, EventBuffer, Resource, Scene, SceneError, SparseSet,
};

use std::{marker::PhantomData, ptr::NonNull};

#[derive(Clone, Copy)]
pub struct UnsafeScene<'s> {
    scene: NonNull<Scene>,
    marker: PhantomData<&'s mut Scene>,
}

impl<'s> UnsafeScene<'s> {
    pub fn spawn<B: Bundle>(self, bundle: B) -> Result<Entity, SceneError> {
        unsafe { (*self.scene.as_ptr()).spawn(bundle) }
    }

    pub fn despawn(self, entity: Entity) -> Result<(), SceneError> {
        unsafe { (*self.scene.as_ptr()).despawn(entity) }
    }

    pub fn insert_component<C: Component>(self, entity: Entity, component: C) -> Option<C> {
        unsafe { (*self.scene.as_ptr()).insert_component(entity, component) }
    }

    pub fn remove_component<C: Component>(self, entity: Entity) -> Option<C> {
        unsafe { (*self.scene.as_ptr()).remove_component::<C>(entity) }
    }

    pub fn find_component<C: Component>(self) -> Option<&'s SparseSet<C>> {
        unsafe { (*self.scene.as_ptr()).find_component::<C>() }
    }

    pub fn find_component_mut<C: Component>(self) -> Option<&'s mut SparseSet<C>> {
        unsafe { (*self.scene.as_ptr()).find_component_mut::<C>() }
    }
}

impl<'s> UnsafeScene<'s> {
    pub fn insert_res<R: Resource>(self, resource: R) -> Option<R> {
        unsafe { (*self.scene.as_ptr()).insert_res(resource) }
    }

    pub fn get_res<R: Resource>(self) -> Option<&'s R> {
        unsafe { (*self.scene.as_ptr()).get_res::<R>() }
    }

    pub fn get_res_mut<R: Resource>(self) -> Option<&'s mut R> {
        unsafe { (*self.scene.as_ptr()).get_res_mut::<R>() }
    }

    pub fn remove_res<R: Resource>(self) -> Option<R> {
        unsafe { (*self.scene.as_ptr()).remove_res::<R>() }
    }
}

impl<'s> UnsafeScene<'s> {
    pub fn reg_event<E: Event>(self) {
        unsafe {
            (*self.scene.as_ptr()).reg_event::<E>();
        }
    }

    pub fn get_event<E: Event>(self) -> Option<&'s EventBuffer<E>> {
        unsafe { (*self.scene.as_ptr()).get_event::<E>() }
    }

    pub fn get_event_mut<E: Event>(self) -> Option<&'s mut EventBuffer<E>> {
        unsafe { (*self.scene.as_ptr()).get_event_mut::<E>() }
    }

    pub fn events_update(self) {
        unsafe {
            (*self.scene.as_ptr()).events_update();
        }
    }
}

impl<'s> UnsafeScene<'s> {
    pub fn from_scene(scene: &'s mut Scene) -> Self {
        Self {
            scene: NonNull::from(scene),
            marker: PhantomData,
        }
    }
}
