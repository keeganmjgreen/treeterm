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

pub struct ScreenPosition {
    pub item_id: ItemId,
    pub line: usize,
    pub col: usize,
    pub n_lines: usize,
}
impl ScreenPosition {
    pub fn new(item_id: ItemId, line: usize, col: usize, n_lines: usize) -> Self {
        Self {
            item_id,
            line,
            col,
            n_lines,
        }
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
