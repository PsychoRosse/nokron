use nokron_window::{Application, WindowApplication, WindowApplicationError, WindowAttributes};

fn main() -> Result<(), WindowApplicationError> {
    GlumyApp::new().run_from(WindowAttributes::default())
}

#[derive(Default)]
struct GlumyApp;

impl GlumyApp {
    pub fn new() -> Self {
        Self
    }
}

impl GlumyApp {
    pub fn run_from(self, attributes: WindowAttributes) -> Result<(), WindowApplicationError> {
        WindowApplication::new(attributes, self).run()
    }
}

impl Application for GlumyApp {}
