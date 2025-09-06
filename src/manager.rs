use crossterm::{
    QueueableCommand,
    style::Print,
    terminal::{Clear, ClearType, size},
};
use std::{cmp::max, io::stdout};
use textwrap::{fill, indent};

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
    pub fn new(tree: Tree, initial_pos: Position, breadcrumbs: Breadcrumbs) -> Self {
        Self {
            tree,
            curr_screen_pos: initial_pos,
            breadcrumbs,
        }
    }
    pub fn add_item(&mut self, item: Item, item_id: ItemId, parent_id: ItemId) {
        self.tree.add_item(item, item_id, parent_id);
    }
    pub fn item_to_flat_list(&self, item_id: ItemId) -> Vec<ItemId> {
        let child_ids = self.tree.get_child_ids(item_id);
        let mut flat_list = Vec::new();
        flat_list.insert(0, item_id);
        if (item_id == ROOT_ID) || !self.tree.get_item(item_id).folded {
            let child_flat_lists = child_ids
                .iter()
                .map(|&child_id| self.item_to_flat_list(child_id));
            let children_flat_list: Vec<_> = child_flat_lists.flatten().collect();
            flat_list.extend(children_flat_list);
        }
        return flat_list;
    }
    pub fn item_to_string(&self, item_id: ItemId, current_pos: &Position) -> String {
        if item_id == ROOT_ID {
            let ancestor_ids = self.tree.get_child_ids(item_id);
            let ancestor_strings: Vec<_> = ancestor_ids
                .iter()
                .map(|&ancestor_id| self._item_to_string(ancestor_id, 1, &current_pos))
                .collect();
            return ancestor_strings.join("");
        } else {
            return self._item_to_string(item_id, 0, current_pos);
        }
    }
    fn _item_to_string(&self, item_id: ItemId, indent_level: i8, current_pos: &Position) -> String {
        let item = self.tree.get_item(item_id);
        let child_ids = self.tree.get_child_ids(item_id);
        let bullet = if (indent_level == 0) & (item_id != ROOT_ID) {
            "^"
        } else if (child_ids.len() > 0) & item.folded {
            "+"
        } else {
            "-"
        };
        let arrow = if item_id == current_pos.item_id {
            ">"
        } else {
            " "
        };
        let mut line_strings: Vec<_> = fill(
            &item.content,
            (size().unwrap().0 as i8 - 3 * max(indent_level, 1)) as usize,
        )
        .split("\n")
        .map(String::from)
        .collect();
        line_strings[0].insert_str(0, format!("{bullet}{arrow} ").as_str());
        for line in line_strings[1..].iter_mut() {
            line.insert_str(0, "   ");
        }
        let lines_string = indent(
            line_strings.join("\r\n").as_str(),
            "   ".repeat(max(indent_level - 1, 0) as usize).as_str(),
        );
        let children_string: String;
        if !item.folded {
            let child_strings: Vec<_> = child_ids
                .iter()
                .map(|&child_id| self._item_to_string(child_id, indent_level + 1, current_pos))
                .collect();
            children_string = child_strings.join("");
        } else {
            children_string = String::new();
        }
        return format!("{lines_string}\r\n{children_string}");
    }
    pub fn redraw(&self) {
        let _ = stdout().queue(Clear(ClearType::All)).unwrap().queue(Print(
            self.item_to_string(self.breadcrumbs.tip(), &self.current_pos),
        ));
    }
    pub fn move_to_position(&mut self, direction: Direction) {
        let flat_list = self.item_to_flat_list(self.breadcrumbs.tip());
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
            self.unfold();
        }
    }
    pub fn zoom_out(&mut self) {
        let new_item_id = self.breadcrumbs.pop();
        if new_item_id.is_some() {
            self.current_pos = Position::new(new_item_id.unwrap());
        }
    }
    pub fn fold(&mut self) {
        let curr_item_id = self.current_pos.item_id;
        let mut curr_item = self.tree.get_item(curr_item_id);
        if curr_item.folded | (self.tree.get_child_ids(curr_item_id).len() == 0) {
            let parent_id = self.tree.get_parent_id(curr_item_id);
            if parent_id == ROOT_ID {
                return;
            }
            self.current_pos = Position::new(parent_id);
            self.fold();
        } else {
            curr_item.folded = true;
            self.tree.set_item(curr_item_id, curr_item);
        }
    }
    pub fn unfold(&mut self) {
        let curr_item_id = self.current_pos.item_id;
        let mut curr_item = self.tree.get_item(curr_item_id);
        if !curr_item.folded {
            return;
        }
        curr_item.folded = false;
        self.tree.set_item(curr_item_id, curr_item);
    }
}

pub enum Direction {
    Prev,
    Next,
}
