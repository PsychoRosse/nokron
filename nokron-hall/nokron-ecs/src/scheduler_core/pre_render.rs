use crate::{StageId, StageLabel};

pub struct PreRender;

impl StageLabel for PreRender {}

#[allow(non_upper_case_globals)]
pub const PreRenderStage: StageId<PreRender> = StageId::new();
