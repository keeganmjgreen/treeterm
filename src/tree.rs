use std::collections::HashMap;

use crate::item::{Item, ItemId};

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
}
