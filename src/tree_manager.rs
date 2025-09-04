use std::collections::HashMap;

use crate::item::{Item, ItemId};

use crate::position::Position;

pub const ROOT_ID: ItemId = 0;

pub struct TreeManager {
    parent_relationships: HashMap<ItemId, ItemId>,
    child_relationships: HashMap<ItemId, Vec<ItemId>>,
    items: HashMap<ItemId, Item>,
}
impl TreeManager {
    pub fn new() -> Self {
        let mut tree_mgr = Self {
            items: HashMap::new(),
            parent_relationships: HashMap::new(),
            child_relationships: HashMap::new(),
        };
        tree_mgr.child_relationships.insert(ROOT_ID, Vec::new());
        return tree_mgr;
    }
    pub fn add_item(&mut self, item: Item, parent_id: ItemId) {
        self.parent_relationships.insert(item.id, parent_id);
        self.child_relationships
            .get_mut(&parent_id)
            .unwrap()
            .push(item.id);
        self.child_relationships.insert(item.id, Vec::new());
        self.items.insert(item.id, item);
    }
    pub fn item_to_flat_list(&self, item_id: ItemId) -> Vec<ItemId> {
        let child_ids = self.child_relationships.get(&item_id).unwrap();
        let child_flat_lists = child_ids
            .iter()
            .filter(|&child_id| self.items.get(child_id).unwrap().expanded)
            .map(|&child_id| self.item_to_flat_list(child_id));
        let mut flat_list: Vec<_> = child_flat_lists.flatten().collect();
        flat_list.insert(0, item_id);
        return flat_list;
    }
    pub fn item_to_string(&self, item_id: ItemId, current_pos: &Position) -> String {
        if item_id == ROOT_ID {
            let ancestor_ids = self.child_relationships.get(&item_id).unwrap();
            let ancestor_strings: Vec<_> = ancestor_ids
                .iter()
                .map(|&ancestor_id| self._item_to_string(ancestor_id, 1, &current_pos))
                .collect();
            return ancestor_strings.join("");
        } else {
            return self._item_to_string(item_id, 0, current_pos);
        }
    }
    fn _item_to_string(
        &self,
        item_id: ItemId,
        indent_level: usize,
        current_pos: &Position,
    ) -> String {
        let item = self.items.get(&item_id).unwrap();
        let content = &item.content;
        let child_ids = self.child_relationships.get(&item_id).unwrap();
        let indent = "   ".repeat(indent_level);
        let child_strings: Vec<_> = child_ids
            .iter()
            .map(|&child_id| {
                format!(
                    "{}{}",
                    indent,
                    self._item_to_string(child_id, indent_level + 1, current_pos)
                )
            })
            .collect();
        let children_string = child_strings.join("");
        let bullet = if (indent_level == 0) & (item_id != ROOT_ID) {
            "^"
        } else if (child_ids.len() > 0) & !item.expanded {
            "+"
        } else {
            "-"
        };
        let arrow = if item_id == current_pos.item_id {
            ">"
        } else {
            " "
        };
        return format!("{bullet}{arrow} {content}\r\n{children_string}");
    }
}
