use crate::{Color, DrawPassDescriptor, RawOrchestrator};

use ecs::{Plugin, RenderStage, Scene, UniqueView};

pub struct RenderPlugin;

impl Plugin for RenderPlugin {
    fn build(&self, scene: &mut Scene) {
        scene.has_system(RenderStage, render_system);
    }
}

fn render_system(orchest: UniqueView<RawOrchestrator>) {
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
