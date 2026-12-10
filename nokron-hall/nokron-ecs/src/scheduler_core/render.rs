use crate::{StageId, StageLabel};

pub struct Render;

impl StageLabel for Render {}

#[allow(non_upper_case_globals)]
pub const RenderStage: StageId<Render> = StageId::new();
