use crate::{
    Event, EventBuffer, Plugin, PluginRegistry, PostUpdateStage, PreUpdateStage, RenderStage,
    StageLabel, StartupStage, UpdateStage, WorkloadRegistry,
};

use shipyard::{
    Unique, World,
    error::{AddWorkload, RunWorkload},
    scheduler::IntoWorkloadSystem,
};

use std::any::type_name;

#[derive(Default)]
pub struct Scene {
    world: World,
    workloads: WorkloadRegistry,
    plugins: PluginRegistry,
    startup_ran: bool,
}

impl Scene {
    pub fn has_plugin<P: Plugin>(&mut self, plugin: P) -> &mut Self {
        if self.plugins.register::<P>() {
            plugin.build(self);
        }

        self
    }

    pub fn has_res<U: Unique>(&mut self, resource: U) {
        self.world.add_unique(resource);
    }

    pub fn has_system<L, B, R, S>(&mut self, stage: L, system: S) -> &mut Self
    where
        L: StageLabel,
        S: IntoWorkloadSystem<B, R>,
    {
        self.workloads.add_system(stage, system);
        self
    }

    pub fn register_event<E: Event>(&mut self) -> &mut Self {
        self.world.add_unique(EventBuffer::<E>::default());
        self
    }

    pub fn build(&mut self) -> Result<(), AddWorkload> {
        self.workloads.build(&self.world)
    }

    pub fn run(&self) -> Result<(), RunWorkload> {
        self.run_stage::<PreUpdateStage>()?;
        self.run_stage::<UpdateStage>()?;
        self.run_stage::<PostUpdateStage>()?;
        self.run_stage::<RenderStage>()?;

        Ok(())
    }

    pub fn startup(&mut self) -> Result<(), RunWorkload> {
        if self.startup_ran {
            return Ok(());
        }

        self.run_stage::<StartupStage>()?;
        
        self.startup_ran = true;

        Ok(())
    }

    fn run_stage<L: StageLabel>(&self) -> Result<(), RunWorkload> {
        let name = type_name::<L>();

        if self.world.contains_workload(name) {
            self.world.run_workload(name)?;
        }

        Ok(())
    }
}
