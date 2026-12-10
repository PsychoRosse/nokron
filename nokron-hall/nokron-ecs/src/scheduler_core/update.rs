use crate::{StageId, StageLabel};

pub struct Update;

impl StageLabel for Update {}

#[allow(non_upper_case_globals)]
pub const UpdateStage: StageId<Update> = StageId::new();
