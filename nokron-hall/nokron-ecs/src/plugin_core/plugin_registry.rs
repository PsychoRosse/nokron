use crate::{Plugin, Scene};

use std::{any::TypeId, collections::HashSet};

#[derive(Default)]
pub struct PluginRegistry {
    plugins: HashSet<TypeId>,
}

impl PluginRegistry {
    pub fn has_plugin<P: Plugin>(&mut self, plugin: P, scene: &mut Scene) -> &mut Self {
        if !self.register::<P>() {
            return self;
        }

        plugin.build(scene);

        self
    }

    pub fn register<P: Plugin>(&mut self) -> bool {
        self.plugins.insert(TypeId::of::<P>())
    }

    pub fn is_registered<P: Plugin>(&self) -> bool {
        self.plugins.contains(&TypeId::of::<P>())
    }
}
