use crate::Scene;

pub trait Plugin: 'static {
    fn build(&self, scene: &mut Scene);
}
