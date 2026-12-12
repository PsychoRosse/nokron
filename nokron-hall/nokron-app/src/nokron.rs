use window::{
    Application, ApplicationError, EventLoopError, WindowApplication, WindowAttributes,
    WindowEvent, WindowFrontend, WindowHandle, WindowId,
};

use {
    ecs::{Plugin, Scene},
    graphics::RawOrchestrator,
};

#[derive(Default)]
pub struct Nokron {
    scene: Scene,
}

impl Nokron {
    pub fn run_from(self, attributes: WindowAttributes) -> Result<(), EventLoopError> {
        WindowApplication::new(attributes, self).run()?;

        Ok(())
    }
}

impl Nokron {
    pub fn has_plugin<P: Plugin>(mut self, plugin: P) -> Self {
        self.scene.has_plugin(plugin);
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

        self.scene.has_res(orchestrator);
        
        self.scene.build().unwrap_or_default();
        self.scene.startup().unwrap_or_default();

        Ok(())
    }

    fn event(&mut self, event: WindowEvent, _: WindowId) -> Result<(), ApplicationError> {
        match event {
            WindowEvent::RedrawRequested => {
                self.scene.run().unwrap_or_default();
            }
            _ => {}
        }

        Ok(())
    }
}
