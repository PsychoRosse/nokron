use crate::{
    Component, ComponentRegistryError, Entity, Event, EventBuffer, EventRegistryError, IntoSystem,
    Plugin, PluginRegistry, PostRenderStage, PostUpdateStage, PreRenderStage, PreUpdateStage,
    RenderStage, Resource, ResourceRegistryError, SceneCell, SceneError, Scheduler, SparseSet,
    StageId, StageLabel, StartupStage, System, SystemParamError, UpdateStage,
};

#[derive(Default)]
pub struct Scene {
    cell: SceneCell,
    scheduler: Scheduler,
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
        self.cell.events_update()?;
        self.scheduler.run(self)?;

        Ok(())
    }

    pub fn spawn(&self) -> Result<Entity, SceneError> {
        Ok(self.cell.spawn()?)
    }

    pub fn despawn(&self, entity: Entity) -> Result<(), SceneError> {
        self.cell.despawn(entity)?;

        Ok(())
    }

    pub fn is_alive(&self, entity: Entity) -> bool {
        self.cell.is_alive(entity)
    }

    pub fn len(&self) -> usize {
        self.cell.len()
    }

    pub fn is_empty(&self) -> bool {
        self.cell.is_empty()
    }
}

impl Scene {
    pub fn insert_component<C: Component>(
        &self,
        entity: Entity,
        component: C,
    ) -> Result<Option<C>, SceneError> {
        if !self.cell.is_alive(entity) {
            return Ok(None);
        }

        Ok(self.cell.insert_component(entity, component)?)
    }

    pub fn remove_component<C: Component>(&self, entity: Entity) -> Result<Option<C>, SceneError> {
        Ok(self.cell.remove_component::<C>(entity)?)
    }

    pub fn register_component<C: Component>(&self) {
        self.cell.register_component::<C>();
    }

    pub fn find_component<C: Component>(&self) -> Result<&SparseSet<C>, ComponentRegistryError> {
        self.cell.find_component::<C>()
    }

    pub fn find_component_mut<C: Component>(
        &self,
    ) -> Result<&mut SparseSet<C>, ComponentRegistryError> {
        self.cell.find_component_mut::<C>()
    }
}

impl Scene {
    pub fn insert_res<R: Resource>(&self, resource: R) -> Result<Option<R>, SceneError> {
        Ok(self.cell.insert_res(resource)?)
    }

    pub fn get_res<R: Resource>(&self) -> Result<Option<&R>, ResourceRegistryError> {
        self.cell.get_res::<R>()
    }

    pub fn get_res_mut<R: Resource>(&self) -> Result<Option<&mut R>, ResourceRegistryError> {
        self.cell.get_res_mut::<R>()
    }

    pub fn remove_res<R: Resource>(&self) -> Result<Option<R>, SceneError> {
        Ok(self.cell.remove_res::<R>()?)
    }
}

impl Scene {
    pub fn register_event<E: Event>(&self) -> &Self {
        self.cell.register_event::<E>();
        self
    }

    pub fn get_event<E: Event>(&self) -> Result<Option<&EventBuffer<E>>, EventRegistryError> {
        self.cell.get_event::<E>()
    }

    pub fn get_event_mut<E: Event>(
        &self,
    ) -> Result<Option<&mut EventBuffer<E>>, EventRegistryError> {
        self.cell.get_event_mut::<E>()
    }

    pub fn get_mut_event_now<E: Event>(&mut self) -> Option<&EventBuffer<E>> {
        self.cell.get_mut_event_now::<E>()
    }
}
