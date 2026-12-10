use {
    app::Nokron,
    window::{EventLoopError, WindowAttributes, WindowPlugin},
};

fn main() -> Result<(), EventLoopError> {
    Nokron::default()
        .has_plugin(WindowPlugin)
        .run_from(WindowAttributes::default())
}
