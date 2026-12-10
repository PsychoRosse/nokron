use crate::{
    Component, ComponentRegistry, ComponentRegistryError, Entity, EntityAllocator, Event,
    EventBuffer, EventRegistry, EventRegistryError, IntoSystem, Plugin, PluginRegistry,
    PostRenderStage, PostUpdateStage, PreRenderStage, PreUpdateStage, RenderStage, Resource,
    ResourceRegistry, ResourceRegistryError, SceneError, Scheduler, SparseSet, StageId, StageLabel,
    StartupStage, System, SystemParamError, UpdateStage,
};

use std::cell::{Ref, RefMut};

#[derive(Default)]
pub struct Scene {
    scheduler: Scheduler,
    entities: EntityAllocator,
    components: ComponentRegistry,
    resources: ResourceRegistry,
    events: EventRegistry,
    plugins: PluginRegistry,
}

impl Scene {
    pub fn has_plugin<P: Plugin>(&mut self, plugin: P) -> &mut Self {
        if !self.plugins.register::<P>() {
            return self;
        }

        plugin.build(self);

        self
    }

    pub fn has_default_stages(&mut self) {
        self.scheduler.has_stage(StartupStage);

        self.scheduler
            .has_stage(PreUpdateStage)
            .has_stage(UpdateStage)
            .has_stage(PostUpdateStage);

        self.scheduler
            .has_stage(PreRenderStage)
            .has_stage(RenderStage)
            .has_stage(PostRenderStage);
    }

    pub fn has_system<L, Marker, S>(&mut self, stage: StageId<L>, system: S) -> &mut Self
    where
        L: StageLabel,
        S: IntoSystem<Marker>,
    {
        let mut system = system.into_system();

        system.init(self);

        self.scheduler.has_system(stage, Box::new(system));

        self
    }

    pub fn startup(&mut self) -> Result<(), SystemParamError> {
        self.scheduler.startup(self)
    }

    pub fn run(&self) -> Result<(), SceneError> {
        self.events.update()?;
        self.scheduler.run(self)?;

        Ok(())
    }

    pub fn spawn(&mut self) -> Result<Entity, SceneError> {
        Ok(self.entities.spawn()?)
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
    pub fn insert_component<C: Component>(
        &mut self,
        entity: Entity,
        component: C,
    ) -> Result<Option<C>, SceneError> {
        if !self.entities.is_alive(entity) {
            return Ok(None);
        }

        Ok(self.components.insert(entity, component)?)
    }

    pub fn remove_component<C: Component>(&self, entity: Entity) -> Result<Option<C>, SceneError> {
        Ok(self.components.remove::<C>(entity)?)
    }

    pub fn register_component<C: Component>(&mut self) {
        self.components.register::<C>();
    }

    pub fn find_component<C: Component>(
        &self,
    ) -> Result<Ref<'_, SparseSet<C>>, ComponentRegistryError> {
        self.components.find::<C>()
    }

    pub fn find_component_mut<C: Component>(
        &self,
    ) -> Result<RefMut<'_, SparseSet<C>>, ComponentRegistryError> {
        self.components.find_mut::<C>()
    }
}

impl Scene {
    pub fn insert_res<R: Resource>(&mut self, resource: R) -> Result<Option<R>, SceneError> {
        Ok(self.resources.insert(resource)?)
    }

    pub fn get_res<R: Resource>(&self) -> Result<Option<Ref<'_, R>>, ResourceRegistryError> {
        self.resources.get::<R>()
    }

    pub fn get_res_mut<R: Resource>(&self) -> Result<Option<RefMut<'_, R>>, ResourceRegistryError> {
        self.resources.get_mut::<R>()
    }

    pub fn remove_res<R: Resource>(&mut self) -> Result<Option<R>, SceneError> {
        Ok(self.resources.remove::<R>()?)
    }
}

impl Scene {
    pub fn register_event<E: Event>(&mut self) -> &mut Self {
        self.events.register::<E>();
        self
    }

    pub fn get_event<E: Event>(&self) -> Result<Option<&EventBuffer<E>>, EventRegistryError> {
        self.events.get::<E>()
    }

    pub fn get_event_now<E: Event>(&self) -> Option<&EventBuffer<E>> {
        self.events.get::<E>().unwrap()
    }
}
