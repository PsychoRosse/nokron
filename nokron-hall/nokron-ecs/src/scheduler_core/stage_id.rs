use crate::StageLabel;

use std::marker::PhantomData;

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct StageId<T: StageLabel> {
    marker: PhantomData<fn() -> T>,
}

impl<T: StageLabel> StageId<T> {
    pub const fn new() -> Self {
        Self {
            marker: PhantomData,
        }
    }
}
