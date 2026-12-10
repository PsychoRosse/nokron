use crate::{Scene, System, SystemParamError};

use std::cell::RefCell;

#[derive(Default)]
pub struct SystemRegistry {
    systems: RefCell<Vec<Box<dyn System>>>,
}

impl SystemRegistry {
    pub fn add<S: System>(&mut self, system: S) {
        self.systems.get_mut().push(Box::new(system));
    }

    pub fn run(&self, scene: &Scene) -> Result<(), SystemParamError> {
        let mut systems = self.systems.borrow_mut();

        for system in systems.iter_mut() {
            system.run(scene)?;
        }

        Ok(())
    }
}
