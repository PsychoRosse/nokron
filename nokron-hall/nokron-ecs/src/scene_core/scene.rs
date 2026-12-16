use crate::{
    Bundle, Component, ComponentRegistry, Entity, EntityAllocator, Event, EventBuffer,
    EventRegistry, Resource, ResourceRegistry, SceneError, SparseSet,
};

#[derive(Default)]
pub struct Scene {
    entities: EntityAllocator,
    components: ComponentRegistry,
    resources: ResourceRegistry,
    events: EventRegistry,
}

impl Scene {
    pub fn spawn<B: Bundle>(&mut self, bundle: B) -> Result<Entity, SceneError> {
        let entity = self.entities.spawn()?;

        bundle.insert(entity, &mut self.components);

        Ok(entity)
    }

    pub fn despawn(&mut self, entity: Entity) -> Result<(), SceneError> {
        self.entities.despawn(entity)?;
        self.components.remove_entity(entity);

        Ok(())
    }

    pub fn is_alive(&self, entity: Entity) -> bool {
        self.entities.is_alive(entity)
    }

    pub fn len(&self) -> usize {
        self.entities.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entities.is_empty()
    }
}

impl Scene {
    pub fn insert_component<C: Component>(&mut self, entity: Entity, component: C) -> Option<C> {
        if !self.entities.is_alive(entity) {
            return None;
        }

        self.components.insert(entity, component)
    }

    pub fn remove_component<C: Component>(&mut self, entity: Entity) -> Option<C> {
        self.components.remove::<C>(entity)
    }

    pub fn register_component<C: Component>(&mut self) {
        self.components.register::<C>();
    }

    pub fn find_component<C: Component>(&self) -> Option<&SparseSet<C>> {
        self.components.find::<C>()
    }

    pub fn find_component_mut<C: Component>(&mut self) -> Option<&mut SparseSet<C>> {
        self.components.find_mut::<C>()
    }
}

impl Scene {
    pub fn insert_res<R: Resource>(&mut self, resource: R) -> Option<R> {
        self.resources.insert(resource)
    }

    pub fn get_res<R: Resource>(&self) -> Option<&R> {
        self.resources.get::<R>()
    }

    pub fn get_res_mut<R: Resource>(&mut self) -> Option<&mut R> {
        self.resources.get_mut::<R>()
    }

    pub fn remove_res<R: Resource>(&mut self) -> Option<R> {
        self.resources.remove::<R>()
    }
}

impl Scene {
    pub fn reg_event<E: Event>(&mut self) -> &mut Self {
        self.events.register::<E>();
        self
    }

    pub fn get_event<E: Event>(&self) -> Option<&EventBuffer<E>> {
        self.events.get::<E>()
    }

    pub fn get_event_mut<E: Event>(&mut self) -> Option<&mut EventBuffer<E>> {
        self.events.get_mut::<E>()
    }

    pub fn events_update(&mut self) {
        self.events.update();
    }
}
