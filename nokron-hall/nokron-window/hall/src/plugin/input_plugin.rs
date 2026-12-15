use ecs::{PluginRegistry, Scheduler};

use crate::{
    ButtonStatus, Input, KeyStatus, KeyboardEvent, MouseEvent, MousePositionEvent, MouseWheelEvent,
    Time,
};

use {
    ecs::{Listener, Plugin, PostUpdateStage, PreUpdateStage, Res, ResMut, Scene},
    math::{MouseDelta, MouseScroll, MouseScrollDelta},
};

pub struct InputPlugin;

impl Plugin for InputPlugin {
    fn build(&self, scene: &mut Scene, scheduler: &mut Scheduler, _: &mut PluginRegistry) {
        scene.insert_res(Input::default()).unwrap_or_default();

        scheduler
            .has_system(PreUpdateStage, scene, pre_input_system)
            .has_system(PreUpdateStage, scene, update_input_time)
            .has_system(PostUpdateStage, scene, post_input_system);
    }
}

fn pre_input_system(
    mut input: ResMut<Input>,
    keyboard: Listener<KeyboardEvent>,
    mouse: Listener<MouseEvent>,
    position: Listener<MousePositionEvent>,
    wheel: Listener<MouseWheelEvent>,
) {
    for event in keyboard.iter() {
        let key = event.key();

        match event.state() {
            KeyStatus::Pressed => {
                input.keyboard.press(key);
            }
            KeyStatus::Released => {
                input.keyboard.release(key);
            }
        }
    }

    for event in mouse.iter() {
        let button = event.button();

        match event.state() {
            ButtonStatus::Pressed => {
                input.mouse.press(button);
            }
            ButtonStatus::Released => {
                input.mouse.release(button);
            }
        }
    }

    for event in position.iter() {
        if let Some(pervious) = input.mouse_position {
            let current = MouseDelta::new(
                event.position().x() - pervious.x(),
                event.position().y() - pervious.y(),
            )
            .unwrap_or_default();

            input.mouse_delta.checked_add(current).unwrap_or_default();
        }

        input.mouse_position = Some(event.position());
    }

    for event in wheel.iter() {
        match event.scroll() {
            MouseScroll::Lines(lines) => {
                let current = MouseScrollDelta::new(
                    lines.x() * MouseScrollDelta::DEFAULT_MULTIPLIER,
                    lines.y() * MouseScrollDelta::DEFAULT_MULTIPLIER,
                )
                .unwrap_or_default();

                input
                    .mouse_wheel_delta
                    .checked_add(current)
                    .unwrap_or_default();
            }
            MouseScroll::Pixels(pixels) => {
                let current = MouseScrollDelta::new(pixels.x(), pixels.y()).unwrap_or_default();

                input
                    .mouse_wheel_delta
                    .checked_add(current)
                    .unwrap_or_default();
            }
        }
    }
}

fn post_input_system(mut input: ResMut<Input>) {
    input.keyboard.clear();
    input.mouse.clear();

    input.mouse_delta = MouseDelta::default();
    input.mouse_wheel_delta = MouseScrollDelta::default();
}

fn update_input_time(mut input: ResMut<Input>, time: Res<Time>) {
    input.keyboard.update(time.delta());
    input.mouse.update(time.delta());
}
