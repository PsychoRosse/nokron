use crate::{StageId, StageLabel};

pub struct PreUpdate;

impl StageLabel for PreUpdate {}

#[allow(non_upper_case_globals)]
pub const PreUpdateStage: StageId<PreUpdate> = StageId::new();
