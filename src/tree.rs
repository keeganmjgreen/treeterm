use std::{collections::HashMap, fs::File};

use xmltree::Element;

use crate::item::{Item, ItemId};

pub const ROOT_ID: ItemId = 0;

#[derive(Clone)]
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
    pub fn from_opml() -> Self {
        let mut tree = Tree::new();
        let ancestors = xmltree::Element::parse(
            File::open("/home/keegan_green/Downloads/treeterm.opml").unwrap(),
        )
        .unwrap()
        .get_child("body")
        .unwrap()
        .children
        .clone();
        for ancestor in ancestors {
            tree.add_xml_element(&ancestor.as_element().unwrap(), ROOT_ID);
        }
        return tree;
    }
    fn add_xml_element(&mut self, element: &Element, parent_id: ItemId) {
        let item = Item::new(
            element.attributes.get("text").unwrap(),
            match element
                .attributes
                .get("collapsed")
                .unwrap_or(&String::from("false"))
                .as_str()
            {
                "true" => true,
                "false" => false,
                _ => panic!(),
            },
        );
        let item_id = self.next_item_id();
        self.add_item(item, item_id, parent_id);
        for child in element.children.clone() {
            self.add_xml_element(child.as_element().unwrap(), item_id);
        }
    }
    pub fn next_item_id(&self) -> ItemId {
        return self.items.keys().max().unwrap_or(&ROOT_ID) + 1;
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
        let parent_id = self.parent_relationships.remove(&item_id).unwrap();
        let mut child_ids_of_parent = self.get_child_ids(parent_id);
        child_ids_of_parent = child_ids_of_parent
            .iter()
            .filter(|&&child_id| child_id != item_id)
            .map(|&child_id| child_id)
            .collect();
        self.child_relationships
            .insert(parent_id, child_ids_of_parent);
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
