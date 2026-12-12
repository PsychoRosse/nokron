use crate::StageLabel;

use shipyard::{Workload, World, scheduler::IntoWorkloadSystem};

use std::{
    any::{TypeId, type_name},
    collections::HashMap,
};

#[derive(Default)]
pub struct WorkloadRegistry {
    workloads: HashMap<TypeId, Workload>,
}

impl WorkloadRegistry {
    pub fn add_system<L, B, R, S>(&mut self, _: L, system: S)
    where
        L: StageLabel,
        S: IntoWorkloadSystem<B, R>,
    {
        let id = TypeId::of::<L>();

        let workload = self
            .workloads
            .remove(&id)
            .unwrap_or_else(|| Workload::new(type_name::<L>()));

        self.workloads.insert(id, workload.with_system(system));
    }

    pub fn build(&mut self, world: &World) -> Result<(), shipyard::error::AddWorkload> {
        for (_, workload) in self.workloads.drain() {
            workload.add_to_world(world)?;
        }

        Ok(())
    }
}
