use crate::{RawAdapter, RawDevice, RawInstance, RawSurface};

pub struct Orchestrator {
    instance: RawInstance,
    surface: RawSurface,
    adapter: RawAdapter,
    device: RawDevice,
}
