pub type ItemId = i32;

pub struct Item {
    pub id: ItemId,
    pub content: String,
    pub expanded: bool,
}
impl Item {
    pub fn new(id: ItemId, content: &str) -> Self {
        Self {
            id: id,
            content: String::from(content),
            expanded: true,
        }
    }
}
