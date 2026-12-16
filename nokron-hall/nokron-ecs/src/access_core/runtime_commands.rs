use crate::{Bundle, Entity, SceneError, SystemParam, SystemParamError, UnsafeScene};

pub struct RuntimeCommands<'w> {
    scene: UnsafeScene<'w>,
}

impl<'w> RuntimeCommands<'w> {
    pub(crate) fn new(scene: UnsafeScene<'w>) -> Self {
        Self { scene }
    }
}

impl<'w> RuntimeCommands<'w> {
    pub fn spawn<B: Bundle>(&mut self, bundle: B) -> Result<Entity, SceneError> {
        self.scene.spawn(bundle)
    }

    pub fn despawn(&mut self, entity: Entity) -> Result<(), SceneError> {
        self.scene.despawn(entity)
    }
}

impl SystemParam for RuntimeCommands<'_> {
    type Item<'w> = RuntimeCommands<'w>;

    fn fetch<'w>(scene: UnsafeScene<'w>) -> Result<Self::Item<'w>, SystemParamError> {
        Ok(RuntimeCommands::new(scene))
    }
}
