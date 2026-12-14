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
        self.scene.has_default_stages();

        WindowApplication::new(attributes, self).run()?;

        Ok(())
    }
}

impl Nokron {
    pub fn has_plugin<P: Plugin>(mut self, plugin: P) -> Self {
        self.plugins.has_plugin(plugin, &mut self.scene);
        self
    }

    pub fn has_default_stages(mut self) -> Self {
        self.scheduler.has_default_stages();
        self
    }

    pub fn has_system<L, Marker, S>(mut self, stage: StageId<L>, system: S) -> Self
    where
        L: StageLabel,
        S: IntoSystem<Marker>,
    {
        self.scene.has_system(stage, system);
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
        let cell = UnsafeScene::from(&mut self.scene);

        match event {
            WindowEvent::RedrawRequested => {
                self.scene.events_update();
                self.scheduler.run(cell).unwrap();
            }
            WindowEvent::KeyboardInput(input) => {
                self.scene
                    .get_mut_event_now::<KeyboardEvent>()
                    .map(|event| event.send(input));
            }
            WindowEvent::SurfaceResized(size) => {
                self.scene
                    .get_mut_event_now::<WindowResizedEvent>()
                    .map(|event| event.send(size));
            }
            _ => {}
        }

        Ok(())
    }
}
