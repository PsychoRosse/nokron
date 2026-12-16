use crate::{
    Application, EventLoopError, WindowApplicationError, WindowAttributes, WindowBackend,
    WindowError, WindowEvent, WindowFrontend, WindowId, WinitEventConverter,
};

use winit::{application, event, event_loop, window};

#[derive(Debug)]
pub struct WindowApplication<A: Application> {
    application: A,
    window: Option<WindowBackend>,
    attributes: WindowAttributes,
    error: Option<WindowApplicationError>,
}

impl<A: Application> WindowApplication<A> {
    pub fn new(attributes: WindowAttributes, application: A) -> Self {
        Self {
            application,
            window: None,
            attributes,
            error: None,
        }
    }
}

impl<A: Application> WindowApplication<A> {
    pub fn run(self) -> Result<(), WindowApplicationError> {
        let event_loop = event_loop::EventLoop::new()
            .map_err(|_| WindowApplicationError::EventLoop(EventLoopError::EventLoopCreation))?;

        event_loop
            .run_app(self)
            .map_err(|_| WindowApplicationError::EventLoop(EventLoopError::EventLoopRun))?;

        Ok(())
    }

    fn exit_with_error(
        &mut self,
        event_loop: &dyn event_loop::ActiveEventLoop,
        error: WindowApplicationError,
    ) {
        if self.error.is_none() {
            self.error = Some(error);
        }

        event_loop.exit();
    }
}

impl<A: Application> application::ApplicationHandler for WindowApplication<A> {
    fn window_event(
        &mut self,
        event_loop: &dyn event_loop::ActiveEventLoop,
        window_id: window::WindowId,
        window_event: event::WindowEvent,
    ) {
        let Some(window) = &self.window else { return };

        let Some(event) = WinitEventConverter::from(window_event) else {
            return;
        };

        if let Err(error) = self
            .application
            .event(event, WindowId::new(window_id.into_raw()))
        {
            self.exit_with_error(event_loop, WindowApplicationError::Application(error));
            return;
        }

        if let WindowEvent::CloseRequested = event {
            event_loop.exit();
            return;
        }

        window.redraw();
    }

    fn about_to_wait(&mut self, event_loop: &dyn event_loop::ActiveEventLoop) {
        if let Err(error) = self.application.tick() {
            self.exit_with_error(event_loop, WindowApplicationError::Application(error));
        }
    }

    fn can_create_surfaces(&mut self, event_loop: &dyn event_loop::ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }

        let window = match event_loop
            .create_window(WindowAttributes::from_winit_attributes(&self.attributes))
        {
            Ok(window) => window,
            Err(_) => {
                self.exit_with_error(
                    event_loop,
                    WindowApplicationError::Window(WindowError::WindowCreation),
                );
                return;
            }
        };

        let window = WindowBackend::from_box_winit_to_arc(window);

        if let Err(error) = self.application.start(&window, &window) {
            self.exit_with_error(event_loop, WindowApplicationError::Application(error));
            return;
        }

        self.window = Some(window)
    }

    fn resumed(&mut self, _: &dyn event_loop::ActiveEventLoop) {}
}
