use window::{
    Application, ApplicationError, EventLoopError, WindowApplication, WindowAttributes,
    WindowEvent, WindowFrontend, WindowHandle, WindowId,
};

fn main() -> Result<(), EventLoopError> {
    DumApp::default().run()
}

#[derive(Default)]
struct DumApp {
    orchest: Option<dum::RawOrchestrator>,
}

impl DumApp {
    pub fn run(self) -> Result<(), EventLoopError> {
        WindowApplication::new(WindowAttributes::default(), self).run()
    }
}

impl Application for DumApp {
    fn start(
        &mut self,
        window: &impl WindowFrontend,
        handle: &impl WindowHandle,
    ) -> Result<(), ApplicationError> {
        let target = handle.target().unwrap();

        let mut orchest =
            dum::RawOrchestrator::block_on_new(target.raw_window(), target.raw_display()).unwrap();

        orchest.resize(window.size());

        self.orchest = Some(orchest);

        Ok(())
    }

    fn event(&mut self, event: WindowEvent, _: WindowId) -> Result<(), ApplicationError> {
        let Some(orchest) = &mut self.orchest else {
            return Ok(());
        };

        match event {
            WindowEvent::SurfaceResized(extent) => {
                orchest.resize(extent.size());
            }
            WindowEvent::RedrawRequested => {
                if let Ok(mut frame) = orchest.begin_frame() {
                    frame.render_pass(
                        dum::DrawPassDescriptor {
                            color: dum::Color::BLACK,
                        },
                        |_pass| {},
                    );

                    orchest.end_frame(frame);
                }
            }
            _ => {}
        }

        Ok(())
    }
}
