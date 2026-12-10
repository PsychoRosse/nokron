#[derive(Debug, Clone, Copy)]
pub struct WindowId {
    id: usize,
}

impl WindowId {
    pub fn new(id: usize) -> Self {
        Self { id }
    }
}

impl WindowId {
    pub fn get(&self) -> usize {
        self.id
    }
}
