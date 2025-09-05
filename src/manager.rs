use crossterm::{
    QueueableCommand,
    style::Print,
    terminal::{Clear, ClearType},
};
use std::io::stdout;

use crate::{
    item::{Item, ItemId},
    navigation::{Breadcrumbs, Position},
    tree::{ROOT_ID, Tree},
};

pub struct Manager {
    tree: Tree,
    current_pos: Position,
    breadcrumbs: Breadcrumbs,
}
impl Manager {
    pub fn new(initial_pos: Position, breadcrumbs: Breadcrumbs) -> Self {
        Self {
            tree: Tree::new(),
            current_pos: initial_pos,
            breadcrumbs,
        }
    }
    pub fn add_item(&mut self, item: Item, item_id: ItemId, parent_id: ItemId) {
        self.tree.add_item(item, item_id, parent_id);
    }
    pub fn redraw(&self) {
        let _ = stdout().queue(Clear(ClearType::All)).unwrap().queue(Print(
            self.tree
                .item_to_string(self.breadcrumbs.tip(), &self.current_pos),
        ));
    }
    pub fn move_to_position(&mut self, direction: Direction) {
        let flat_list = self.tree.item_to_flat_list(self.breadcrumbs.tip());
        let curr_item_index = flat_list
            .iter()
            .position(|&item_id| item_id == self.current_pos.item_id)
            .unwrap() as i8;
        let other_item_index = match direction {
            Direction::Prev => curr_item_index - 1,
            Direction::Next => curr_item_index + 1,
        };
        if (other_item_index < 0) | (other_item_index >= flat_list.len() as i8) {
            return;
        }
        let other_item_id = *flat_list.get(other_item_index as usize).unwrap();
        if other_item_id == ROOT_ID {
            return;
        }
        self.current_pos = Position::new(other_item_id);
    }
    pub fn zoom_in(&mut self) {
        if self.current_pos.item_id != self.breadcrumbs.tip() {
            self.breadcrumbs.push(self.current_pos.item_id);
        }
    }
    pub fn zoom_out(&mut self) {
        let new_item_id = self.breadcrumbs.pop();
        if new_item_id.is_some() {
            self.current_pos = Position::new(new_item_id.unwrap());
        }
    }
}

pub enum Direction {
    Prev,
    Next,
}
