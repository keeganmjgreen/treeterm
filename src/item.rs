pub type ItemId = i32;

pub struct Item {
    pub content: String,
    pub expanded: bool,
}
impl Item {
    pub fn new(content: &str) -> Self {
        Self {
            content: String::from(content),
            expanded: true,
        }
    }
}
