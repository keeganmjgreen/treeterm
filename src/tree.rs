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
    pub fn next_item_id(&self) -> ItemId {
        return self.items.keys().max().unwrap() + 1;
    }
    pub fn add_item(&mut self, item: Item, item_id: ItemId, parent_id: ItemId) {
        self.insert_item(
            item,
            item_id,
            self.get_child_ids(parent_id).len(),
            parent_id,
        );
    }
    pub fn insert_item(
        &mut self,
        item: Item,
        item_id: ItemId,
        child_index: usize,
        parent_id: ItemId,
    ) {
        self.set_item(item_id, item);
        self.set_parent(item_id, child_index, parent_id);
        self.child_relationships.insert(item_id, Vec::new());
    }
    pub fn get_item(&self, item_id: ItemId) -> Item {
        return self.items.get(&item_id).unwrap().clone();
    }
    pub fn set_item(&mut self, item_id: ItemId, item: Item) {
        self.items.insert(item_id, item);
    }
    pub fn del_item(&mut self, item_id: ItemId) {
        self.items.remove(&item_id);
        self.make_orphan(item_id);
        let child_ids = self.get_child_ids(item_id);
        for child_id in child_ids {
            self.del_item(child_id);
        }
    }
    pub fn make_orphan(&mut self, item_id: i32) {
        let parent_id = self.parent_relationships.remove(&item_id);
        if parent_id.is_some() {
            let mut sibling_ids = self
                .child_relationships
                .get(&parent_id.unwrap())
                .unwrap()
                .clone();
            sibling_ids = sibling_ids
                .iter()
                .filter(|&&child_id| child_id != item_id)
                .map(|&child_id| child_id)
                .collect();
            self.child_relationships
                .insert(parent_id.unwrap(), sibling_ids);
        }
    }
    pub fn get_parent_id(&self, item_id: ItemId) -> Option<&ItemId> {
        return self.parent_relationships.get(&item_id);
    }
    pub fn set_parent(&mut self, child_id: ItemId, child_index: usize, parent_id: ItemId) {
        self.parent_relationships.insert(child_id, parent_id);
        self.child_relationships
            .get_mut(&parent_id)
            .unwrap()
            .insert(child_index, child_id);
    }
    pub fn get_child_index(&self, item_id: ItemId) -> usize {
        return self
            .child_relationships
            .get(self.get_parent_id(item_id).unwrap())
            .unwrap()
            .iter()
            .position(|&child_id| child_id == item_id)
            .unwrap();
    }
    pub fn get_child_ids(&self, item_id: ItemId) -> Vec<ItemId> {
        return self.child_relationships.get(&item_id).unwrap().clone();
    }
}
