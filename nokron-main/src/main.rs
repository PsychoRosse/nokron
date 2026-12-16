use {
    app::Nokron,
    graphics::RenderPlugin,
    window::{WindowApplicationError, WindowAttributes, WindowPlugin},
};

fn main() -> Result<(), WindowApplicationError> {
    Nokron::default()
        .has_plugin(WindowPlugin)
        .has_plugin(RenderPlugin)
        .run_from(WindowAttributes::default())
}
