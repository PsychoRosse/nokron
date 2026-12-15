use crate::{
    PostRenderStage, PostUpdateStage, PreRenderStage, PreUpdateStage, RenderStage, Stage, StageId,
    StageLabel, Startup, StartupStage, System, SystemParamError, UnsafeScene, UpdateStage,
};

use std::{any::TypeId, collections::HashMap};

#[derive(Default)]
pub struct Scheduler {
    stages: Vec<Stage>,
    indices: HashMap<TypeId, usize>,
    startup_index: Option<usize>,
    startup_run: bool,
}

impl Scheduler {
    pub fn has_default_stages(&mut self) {
        self.has_stage(StartupStage);

        self.has_stage(PreUpdateStage)
            .has_stage(UpdateStage)
            .has_stage(PostUpdateStage);

        self.has_stage(PreRenderStage)
            .has_stage(RenderStage)
            .has_stage(PostRenderStage);
    }

    pub fn has_stage<L: StageLabel>(&mut self, _: StageId<L>) -> &mut Self {
        self.ensure_stage::<L>();
        self
    }

    pub fn has_system<L, Marker, S>(&mut self, _: StageId<L>, system: Box<dyn System>) -> &mut Self
    where
        L: StageLabel,
    {
        let index = self.ensure_stage::<L>();

        self.stages[index].add_system(system);

        self
    }

    pub fn startup(&mut self, scene: UnsafeScene) -> Result<(), SystemParamError> {
        if self.startup_run {
            return Ok(());
        }

        let Some(index) = self.startup_index else {
            return Ok(());
        };

        self.stages[index].run(scene)?;

        self.startup_run = true;

        Ok(())
    }

    pub fn run(&mut self, scene: UnsafeScene) -> Result<(), SystemParamError> {
        for (index, stage) in self.stages.iter_mut().enumerate() {
            if Some(index) == self.startup_index {
                continue;
            }

            stage.run(scene)?;
        }

        Ok(())
    }

    fn ensure_stage<L: StageLabel>(&mut self) -> usize {
        let type_id = TypeId::of::<L>();

        *self.indices.entry(type_id).or_insert_with(|| {
            let index = self.stages.len();

            self.stages.push(Stage::default());

            if type_id == TypeId::of::<Startup>() {
                self.startup_index = Some(index);
            }

            index
        })
    }
}
