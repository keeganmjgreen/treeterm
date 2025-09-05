use std::collections::HashMap;

use crate::item::{Item, ItemId};

use crate::navigation::Position;

pub const ROOT_ID: ItemId = 0;

pub struct Tree {
    items: HashMap<ItemId, Item>,
    parent_relationships: HashMap<ItemId, ItemId>,
    child_relationships: HashMap<ItemId, Vec<ItemId>>,
}
impl Tree {
    pub fn new() -> Self {
        let mut tree = Self {
            items: HashMap::new(),
            parent_relationships: HashMap::new(),
            child_relationships: HashMap::new(),
        };
        tree.child_relationships.insert(ROOT_ID, Vec::new());
        return tree;
    }
    pub fn add_item(&mut self, item: Item, item_id: ItemId, parent_id: ItemId) {
        self.items.insert(item_id, item);
        self.parent_relationships.insert(item_id, parent_id);
        self.child_relationships
            .get_mut(&parent_id)
            .unwrap()
            .push(item_id);
        self.child_relationships.insert(item_id, Vec::new());
    }
    pub fn get_item(&self, item_id: ItemId) -> Item {
        return self.items.get(&item_id).unwrap().clone();
    }
    pub fn set_item(&mut self, item_id: ItemId, item: Item) {
        self.items.insert(item_id, item);
    }
    pub fn get_parent_id(&self, item_id: ItemId) -> ItemId {
        return *self.parent_relationships.get(&item_id).unwrap();
    }
    pub fn get_child_ids(&self, item_id: ItemId) -> Vec<ItemId> {
        return self.child_relationships.get(&item_id).unwrap().clone();
    }
    // TODO: Move to `Manager`.
    pub fn item_to_flat_list(&self, item_id: ItemId) -> Vec<ItemId> {
        let child_ids = self.child_relationships.get(&item_id).unwrap();
        let mut flat_list = Vec::new();
        flat_list.insert(0, item_id);
        if (item_id == ROOT_ID) || !self.items.get(&item_id).unwrap().folded {
            let child_flat_lists = child_ids
                .iter()
                .map(|&child_id| self.item_to_flat_list(child_id));
            let children_flat_list: Vec<_> = child_flat_lists.flatten().collect();
            flat_list.extend(children_flat_list);
        }
        return flat_list;
    }
    // TODO: Move to `Manager`.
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
    // TODO: Move to `Manager`.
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
        let children_string: String;
        if !item.folded {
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
            children_string = child_strings.join("");
        } else {
            children_string = String::new();
        }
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
        return format!("{bullet}{arrow} {content}\r\n{children_string}");
    }
}
