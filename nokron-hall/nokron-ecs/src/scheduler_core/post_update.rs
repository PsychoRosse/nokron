use crate::{StageId, StageLabel};

pub struct PostUpdate;

impl StageLabel for PostUpdate {}

#[allow(non_upper_case_globals)]
pub const PostUpdateStage: StageId<PostUpdate> = StageId::new();
