use crossterm::{
    QueueableCommand,
    style::Print,
    terminal::{Clear, ClearType},
};
use std::io::stdout;

use crate::{
    item::{Item, ItemId},
    position::Position,
    tree::{ROOT_ID, Tree},
};

pub struct Manager {
    tree: Tree,
    current_pos: Position,
}
impl Manager {
    pub fn new(initial_pos: Position) -> Self {
        Self {
            tree: Tree::new(),
            current_pos: initial_pos,
        }
    }
    pub fn add_item(&mut self, item: Item, parent_id: ItemId) {
        self.tree.add_item(item, parent_id);
    }
    pub fn redraw(&self) {
        let _ = stdout()
            .queue(Clear(ClearType::All))
            .unwrap()
            .queue(Print(self.tree.item_to_string(ROOT_ID, &self.current_pos)));
    }
    pub fn move_to_position(&mut self, direction: Direction) {
        let flat_list = self.tree.item_to_flat_list(ROOT_ID);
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
}

pub enum Direction {
    Prev,
    Next,
}
