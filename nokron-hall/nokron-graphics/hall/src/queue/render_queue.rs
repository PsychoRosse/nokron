use crate::RenderItem;

use std::slice::Iter;

#[derive(Default)]
pub struct RenderQueue {
    items: Vec<RenderItem>,
}

impl RenderQueue {
    pub fn push(&mut self, item: RenderItem) {
        self.items.push(item);
    }

    pub fn iter(&self) -> Iter<'_, RenderItem> {
        self.items.iter()
    }

    pub fn clear(&mut self) {
        self.items.clear();
    }
}
