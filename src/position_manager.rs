use crate::{position::Position, tree_manager::{TreeManager, ROOT_ID}};

pub struct PositionManager {
    pub current_pos: Position,
}
impl PositionManager {
    pub fn new(initial_pos: Position) -> Self {
        Self {
            current_pos: initial_pos,
        }
    }
    pub fn move_to_position(&mut self, tree: &TreeManager, direction: Direction) {
        let flat_list = tree.item_to_flat_list(ROOT_ID);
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
