use ecs::Registry;
use window::{
    Application, ApplicationError, EventLoopError, KeyboardEvent, WindowApplication,
    WindowAttributes, WindowEvent, WindowFrontend, WindowHandle, WindowId, WindowResizedEvent,
};

use {
    ecs::{IntoSystem, Plugin, PluginRegistry, Scene, Scheduler, StageId, StageLabel, UnsafeScene},
    graphics::RawOrchestrator,
};

#[derive(Default)]
pub struct Nokron {
    scene: Scene,
    scheduler: Scheduler,
    plugins: PluginRegistry,
}

impl Nokron {
    pub fn run_from(mut self, attributes: WindowAttributes) -> Result<(), EventLoopError> {
        self.scheduler.has_default_stages();

        WindowApplication::new(attributes, self).run()?;

        Ok(())
    }
}

impl Nokron {
    pub fn has_plugin<P: Plugin>(mut self, plugin: P) -> Self {
        let registry = &mut Registry::new(&mut self.scene, &mut self.scheduler, &mut self.plugins);

        self.plugins.has_plugin(plugin, registry);

        self
    }

    pub fn has_default_stages(mut self) -> Self {
        self.scheduler.has_default_stages();
        self
    }
}

impl Application for Nokron {
    fn start(
        &mut self,
        window: &impl WindowFrontend,
        handle: &impl WindowHandle,
    ) -> Result<(), ApplicationError> {
        let target = handle
            .target()
            .map_err(|_| ApplicationError::TargetHandleCreate)?;

        let mut orchestrator =
            RawOrchestrator::block_on_new(target.raw_window(), target.raw_display())
                .map_err(|_| ApplicationError::OrchestratorCreate)?;

        orchestrator.resize(window.size());

        self.scene.insert_res(orchestrator).unwrap_or_default();

        self.scheduler
            .startup(UnsafeScene::from(&mut self.scene))
            .unwrap_or_default();

        Ok(())
    }

    fn event(&mut self, event: WindowEvent, _: WindowId) -> Result<(), ApplicationError> {
        match event {
            WindowEvent::RedrawRequested => {
                let cell = UnsafeScene::from(&mut self.scene);

                self.scene.events_update();

                self.scheduler.run(cell).unwrap();
            }
            WindowEvent::KeyboardInput(input) => {
                self.scene
                    .get_event_mut::<KeyboardEvent>()
                    .map(|event| event.send(input));
            }
            WindowEvent::SurfaceResized(size) => {
                self.scene
                    .get_event_mut::<WindowResizedEvent>()
                    .map(|event| event.send(size));
            }
            _ => {}
        }

        Ok(())
    }
}
