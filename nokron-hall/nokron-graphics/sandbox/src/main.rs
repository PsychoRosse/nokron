use window::{
    Application, ApplicationError, WindowApplication, WindowApplicationError, WindowAttributes,
    WindowEvent, WindowFrontend, WindowHandle, WindowId,
};

use nokron_graphics::{Color, DrawPassDescriptor, RawOrchestrator};

fn main() -> Result<(), WindowApplicationError> {
    DumApp::default().run()
}

#[derive(Default)]
struct DumApp {
    orchest: Option<RawOrchestrator>,
}

impl DumApp {
    pub fn run(self) -> Result<(), WindowApplicationError> {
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
            RawOrchestrator::block_on_new(target.raw_window(), target.raw_display()).unwrap();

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
                        DrawPassDescriptor {
                            color: Color::BLACK,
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
