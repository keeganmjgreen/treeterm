use std::collections::VecDeque;

use crate::{item::ItemId, tree::ROOT_ID};

pub struct Position {
    pub item_id: ItemId,
}
impl Position {
    pub fn new(item_id: ItemId) -> Self {
        Self { item_id }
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
