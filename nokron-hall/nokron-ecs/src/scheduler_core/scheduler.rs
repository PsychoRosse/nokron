use crate::{Scene, Stage, StageId, StageLabel, Startup, System, SystemParamError};

use std::{
    any::TypeId,
    cell::{Cell, UnsafeCell},
    collections::HashMap,
};

#[derive(Default)]
pub struct Scheduler {
    stages: UnsafeCell<Vec<Stage>>,
    indices: HashMap<TypeId, usize>,
    startup_index: Option<usize>,
    startup_run: Cell<bool>,
}

impl Scheduler {
    pub fn has_stage<L: StageLabel>(&mut self, _: StageId<L>) -> &mut Self {
        self.ensure_stage::<L>();
        self
    }

    pub fn has_system<L: StageLabel>(
        &mut self,
        _: StageId<L>,
        system: Box<dyn System>,
    ) -> &mut Self {
        let index = self.ensure_stage::<L>();

        self.stages.get_mut()[index].add_system(system);

        self
    }

    pub fn startup(&self, scene: &Scene) -> Result<(), SystemParamError> {
        if self.startup_run.get() {
            return Ok(());
        }

        let Some(index) = self.startup_index else {
            return Ok(());
        };

        let stages = unsafe { &mut *self.stages.get() };

        stages[index].run(scene)?;

        self.startup_run.set(true);

        Ok(())
    }

    pub fn run(&self, scene: &Scene) -> Result<(), SystemParamError> {
        let stages = unsafe { &mut *self.stages.get() };

        for (index, stage) in stages.iter_mut().enumerate() {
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
            let stages = self.stages.get_mut();
            let index = stages.len();

            stages.push(Stage::default());

            if type_id == TypeId::of::<Startup>() {
                self.startup_index = Some(index);
            }

            index
        })
    }
}
