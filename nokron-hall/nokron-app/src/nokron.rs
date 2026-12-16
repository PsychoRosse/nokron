use window::{
    Application, ApplicationError, KeyboardEvent, WindowApplication, WindowApplicationError,
    WindowAttributes, WindowEvent, WindowFrontend, WindowHandle, WindowId, WindowResizedEvent,
};

use {
    ecs::{Plugin, PluginRegistry, Registry, Scene, Scheduler, UnsafeScene},
    graphics::RawOrchestrator,
};

#[derive(Default)]
pub struct Nokron {
    scene: Scene,
    scheduler: Scheduler,
    plugins: PluginRegistry,
}

impl Nokron {
    pub fn run_from(mut self, attributes: WindowAttributes) -> Result<(), WindowApplicationError> {
        self.scheduler.has_default_stages();

        WindowApplication::new(attributes, self).run()?;

        Ok(())
    }
}

impl Nokron {
    pub fn has_plugin<P: Plugin>(mut self, plugin: P) -> Self {
        let mut registry = Registry::new(&mut self.scene, &mut self.scheduler, &mut self.plugins);

        registry.has_plugin(plugin);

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

        self.scene.insert_res(orchestrator);

        self.scheduler
            .startup(UnsafeScene::from_scene(&mut self.scene))
            .unwrap_or_else(|error| {
                panic!("System startup failed:\n\t{error}");
            });

        Ok(())
    }

    fn event(&mut self, event: WindowEvent, _: WindowId) -> Result<(), ApplicationError> {
        let cell = UnsafeScene::from_scene(&mut self.scene);

        match event {
            WindowEvent::RedrawRequested => {
                cell.events_update();

                self.scheduler.run(cell).unwrap_or_else(|error| {
                    panic!("System execution failed:\n\t{error}");
                });
            }
            WindowEvent::KeyboardInput(state) => {
                if let Some(input) = self.scene.get_event_mut::<KeyboardEvent>() {
                    input.send(state);
                }
            }
            WindowEvent::SurfaceResized(size) => {
                if let Some(window) = self.scene.get_event_mut::<WindowResizedEvent>() {
                    window.send(size);
                }
            }
            _ => {}
        }

        Ok(())
    }
}
