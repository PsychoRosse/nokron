use crate::{
    Event, IntoSystem, Plugin, PluginRegistry, Resource, Scene, Scheduler, StageId, StageLabel,
    System,
};

pub struct Registry<'r> {
    scene: &'r mut Scene,
    scheduler: &'r mut Scheduler,
    plugins: &'r mut PluginRegistry,
}

impl<'r> Registry<'r> {
    pub fn new(
        scene: &'r mut Scene,
        scheduler: &'r mut Scheduler,
        plugins: &'r mut PluginRegistry,
    ) -> Self {
        Self {
            scene,
            scheduler,
            plugins,
        }
    }
}

impl Registry<'_> {
    pub fn has_res<R: Resource>(&mut self, resource: R) -> &mut Self {
        self.scene.insert_res(resource);
        self
    }

    pub fn has_system<L, Marker, S>(&mut self, stage: StageId<L>, system: S) -> &mut Self
    where
        L: StageLabel,
        S: IntoSystem<Marker>,
    {
        let mut system = system.into_system();

        system.init(self.scene);

        self.scheduler.has_system(stage, Box::new(system));

        self
    }

    pub fn has_plugin<P: Plugin>(&mut self, plugin: P) -> &mut Self {
        if self.plugins.is_registered::<P>() {
            return self;
        }

        self.plugins.register::<P>();

        plugin.build(self);

        self
    }

    pub fn reg_event<E: Event>(&mut self) -> &mut Self {
        self.scene.register_event::<E>();
        self
    }
}
