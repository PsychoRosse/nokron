use crate::{ActionMap, Axis, Button, DeviceState, Key};

use {
    ecs::Unique,
    math::{MouseDelta, MousePosition, MouseScrollDelta},
    std::time::Duration,
};

#[derive(Unique, Default, Debug)]
pub struct Input {
    pub(crate) action_map: ActionMap,
    pub(crate) keyboard: DeviceState<Key>,
    pub(crate) mouse: DeviceState<Button>,
    pub(crate) mouse_delta: MouseDelta,
    pub(crate) mouse_wheel_delta: MouseScrollDelta,
    pub(crate) mouse_position: Option<MousePosition>,
}

impl Input {
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            action_map: ActionMap::default(),
            keyboard: DeviceState::with_capacity(capacity),
            mouse: DeviceState::with_capacity(capacity),
            mouse_delta: MouseDelta::default(),
            mouse_wheel_delta: MouseScrollDelta::default(),
            mouse_position: None,
        }
    }
}

impl Input {
    pub fn key_held_for(&self, key: Key, seconds: f32) -> bool {
        if !seconds.is_finite() || seconds < 0.0 {
            return false;
        }

        self.keyboard
            .is_held_for(key, Duration::from_secs_f32(seconds))
    }

    pub fn chord_pressed(&self, keys: &[Key]) -> bool {
        self.keyboard.contains_all(keys)
    }

    pub fn chord_just_pressed(&self, keys: &[Key]) -> bool {
        self.keyboard.contains_all(keys)
            && keys.iter().any(|key| self.keyboard.is_just_pressed(*key))
    }

    pub fn axis(&self, axis: Axis) -> f32 {
        self.action_map.axis(axis, self)
    }

    pub fn key_pressed(&self, key: Key) -> bool {
        self.keyboard.is_pressed(key)
    }

    pub fn key_just_pressed(&self, key: Key) -> bool {
        self.keyboard.is_just_pressed(key)
    }

    pub fn key_just_released(&self, key: Key) -> bool {
        self.keyboard.is_just_released(key)
    }

    pub fn button_pressed(&self, button: Button) -> bool {
        self.mouse.is_pressed(button)
    }

    pub fn button_just_pressed(&self, button: Button) -> bool {
        self.mouse.is_just_pressed(button)
    }

    pub fn button_just_released(&self, button: Button) -> bool {
        self.mouse.is_just_released(button)
    }
}
