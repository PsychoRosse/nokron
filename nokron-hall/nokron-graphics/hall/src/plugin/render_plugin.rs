use crate::{Color, DrawPassDescriptor, RawOrchestrator};

use ecs::{Plugin, Registry, RenderStage, Res};

pub struct RenderPlugin;

impl Plugin for RenderPlugin {
    fn build(&self, scene: &mut Registry) {
        scene.has_system(RenderStage, render_system);
    }
}

fn render_system(orchest: Res<RawOrchestrator>) {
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
