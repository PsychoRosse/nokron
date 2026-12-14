use crate::{System, SystemParamError, UnsafeScene};

#[derive(Default)]
pub struct Stage {
    systems: Vec<Box<dyn System>>,
}

impl Stage {
    pub fn add_system(&mut self, system: Box<dyn System>) -> &mut Self {
        self.systems.push(system);
        self
    }

    pub fn run(&mut self, scene: UnsafeScene) -> Result<(), SystemParamError> {
        for system in &mut self.systems {
            system.run(scene)?;
        }

        Ok(())
    }

    pub fn len(&self) -> usize {
        self.systems.len()
    }

    pub fn is_empty(&self) -> bool {
        self.systems.is_empty()
    }

    pub fn clear(&mut self) {
        self.systems.clear();
    }
}
