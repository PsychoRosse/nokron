use crate::{
    Component, ComponentRegistry, Entity, EntityAllocator, Event, EventBuffer, EventRegistry,
    IntoSystem, Plugin, PluginRegistry, PostRenderStage, PostUpdateStage, PreRenderStage,
    PreUpdateStage, RenderStage, Resource, ResourceRegistry, SceneError, Scheduler, SparseSet,
    StageId, StageLabel, StartupStage, System, SystemParamError, UnsafeScene, UpdateStage,
};

#[derive(Default)]
pub struct Scene {
    scheduler: Scheduler,
    plugins: PluginRegistry,
    entities: EntityAllocator,
    components: ComponentRegistry,
    resources: ResourceRegistry,
    events: EventRegistry,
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

    pub fn startup(&self) -> Result<(), SystemParamError> {
        self.scheduler.startup(UnsafeScene::from(self))
    }

    pub fn run(&self) -> Result<(), SceneError> {
        self.events.update();
        self.scheduler.run(UnsafeScene::from(self))?;

        Ok(())
    }
}

impl Scene {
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
    pub fn register_event<E: Event>(&mut self) -> &mut Self {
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
