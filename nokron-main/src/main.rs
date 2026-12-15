use {
    app::Nokron,
    graphics::RenderPlugin,
    window::{EventLoopError, WindowAttributes, WindowPlugin},
};

fn main() -> Result<(), EventLoopError> {
    Nokron::default()
        .has_default_stages()
        .has_plugin(WindowPlugin)
        .has_plugin(RenderPlugin)
        .run_from(WindowAttributes::default())
}
