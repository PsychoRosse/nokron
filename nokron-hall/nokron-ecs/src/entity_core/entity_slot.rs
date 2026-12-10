#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EntitySlot {
    pub generation: u32,
    pub alive: bool,
}
