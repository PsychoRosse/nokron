use crate::StageLabel;

use std::marker::PhantomData;

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct StageId<L: StageLabel> {
    marker: PhantomData<fn() -> L>,
}

impl<L: StageLabel> StageId<L> {
    pub const fn new() -> Self {
        Self {
            marker: PhantomData,
        }
    }
}
