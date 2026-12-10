use crate::{StageId, StageLabel};

pub struct Startup;

impl StageLabel for Startup {}

#[allow(non_upper_case_globals)]
pub const StartupStage: StageId<Startup> = StageId::new();
