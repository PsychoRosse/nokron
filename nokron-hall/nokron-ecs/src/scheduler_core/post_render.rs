use crate::{StageId, StageLabel};

pub struct PostRender;

impl StageLabel for PostRender {}

#[allow(non_upper_case_globals)]
pub const PostRenderStage: StageId<PostRender> = StageId::new();
