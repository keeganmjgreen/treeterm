use crate::item::ItemId;

pub struct Position {
    pub item_id: ItemId,
}
impl Position {
    pub fn new(item_id: ItemId) -> Self {
        Self { item_id }
    }
}
