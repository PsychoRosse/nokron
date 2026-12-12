use crate::{
    ButtonStatus, Input, KeyStatus, KeyboardEvent, MouseEvent, MousePositionEvent, MouseWheelEvent,
    Time,
};

use {
    ecs::{EventBuffer, Plugin, PostUpdateStage, PreUpdateStage, Scene, UniqueView, UniqueViewMut},
    math::{MouseDelta, MouseScroll, MouseScrollDelta},
};

pub struct InputPlugin;

impl Plugin for InputPlugin {
    fn build(&self, scene: &mut Scene) {
        scene.has_res(Input::default());

        scene
            .has_system(PreUpdateStage, pre_input_system)
            .has_system(PreUpdateStage, update_input_time)
            .has_system(PostUpdateStage, post_input_system);
    }
}

fn pre_input_system(
    mut input: UniqueViewMut<Input>,
    keyboard: UniqueView<EventBuffer<KeyboardEvent>>,
    mouse: UniqueView<EventBuffer<MouseEvent>>,
    position: UniqueView<EventBuffer<MousePositionEvent>>,
    wheel: UniqueView<EventBuffer<MouseWheelEvent>>,
) {
    for event in keyboard.read() {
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

    for event in mouse.read() {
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

    for event in position.read() {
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

    for event in wheel.read() {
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

fn post_input_system(mut input: UniqueViewMut<Input>) {
    input.keyboard.clear();
    input.mouse.clear();

    input.mouse_delta = MouseDelta::default();
    input.mouse_wheel_delta = MouseScrollDelta::default();
}

fn update_input_time(mut input: UniqueViewMut<Input>, time: UniqueView<Time>) {
    input.keyboard.update(time.delta());
    input.mouse.update(time.delta());
}
