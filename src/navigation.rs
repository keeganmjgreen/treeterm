use std::collections::VecDeque;

use crate::{item::ItemId, tree::ROOT_ID};

pub struct AbsPosition {
    pub item_id: ItemId,
    pub char: usize,
}
impl AbsPosition {
    pub fn new(item_id: ItemId, char: usize) -> Self {
        Self { item_id, char }
    }
}

#[derive(Clone)]
pub struct ScreenPosition {
    pub item_id: ItemId,
    pub line: usize,
    pub col: usize,
}
impl ScreenPosition {
    pub fn new(item_id: ItemId, line: usize, col: usize) -> Self {
        Self { item_id, line, col }
    }
    pub fn vertically_eq(&self, other: &ScreenPosition) -> bool {
        return (self.item_id == other.item_id) & (self.line == other.line);
    }
}

pub struct Breadcrumbs {
    deque: VecDeque<ItemId>,
}
impl Breadcrumbs {
    pub fn new() -> Self {
        let mut breadcrumbs = Self {
            deque: VecDeque::new(),
        };
        breadcrumbs.push(ROOT_ID);
        return breadcrumbs;
    }
    pub fn push(&mut self, item_id: ItemId) {
        self.deque.push_back(item_id);
    }
    pub fn pop(&mut self) -> Option<ItemId> {
        if self.tip() == ROOT_ID {
            return None;
        }
        return self.deque.pop_back();
    }
    pub fn tip(&self) -> ItemId {
        return *self.deque.back().unwrap();
    }
}
