pub type ItemId = i32;

#[derive(Clone)]
pub struct Item {
    pub content: String,
    pub folded: bool,
}
impl Item {
    pub fn new(content: &str, folded: bool) -> Self {
        Self {
            content: String::from(content),
            folded: folded,
        }
    }
}
