use crate::{Color, DrawPassDescriptor, RawOrchestrator, RenderQueue};

use ecs::{Plugin, Registry, RenderStage, Res};

pub struct RenderPlugin;

impl Plugin for RenderPlugin {
    fn build(&self, registry: &mut Registry) {
        registry
            .has_res(RenderQueue::default())
            .has_system(RenderStage, render_update);
    }
}

fn render_update(orchest: Res<RawOrchestrator>) {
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
