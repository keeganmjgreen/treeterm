use crossterm::{
    QueueableCommand,
    event::{self, Event, KeyCode, KeyEvent, KeyEventKind, poll},
    style::Print,
    terminal::{self, Clear, ClearType},
};
use std::{
    collections::HashMap,
    io::{self, stdout},
    time::Duration,
};

type ItemId = i32;

const ROOT_ID: ItemId = 0;

struct Item {
    id: ItemId,
    content: String,
    expanded: bool,
}
impl Item {
    pub fn new(id: ItemId, content: &str) -> Self {
        Self {
            id: id,
            content: String::from(content),
            expanded: true,
        }
    }
}

struct TreeManager {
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
    pub fn to_flat_list(&self) -> Vec<ItemId> {
        return self.item_to_flat_list(ROOT_ID);
    }
    fn item_to_flat_list(&self, item_id: ItemId) -> Vec<ItemId> {
        let child_ids = self.child_relationships.get(&item_id).unwrap();
        let child_flat_lists = child_ids
            .iter()
            .filter(|&child_id| self.items.get(child_id).unwrap().expanded)
            .map(|&child_id| self.item_to_flat_list(child_id));
        let mut flat_list: Vec<_> = child_flat_lists.flatten().collect();
        flat_list.insert(0, item_id);
        return flat_list;
    }
    pub fn to_string(&self, current_pos: &Position) -> String {
        let ancestor_ids = self.child_relationships.get(&ROOT_ID).unwrap();
        let ancestor_strings: Vec<_> = ancestor_ids
            .iter()
            .map(|&ancestor_id| self.item_to_string(ancestor_id, 1, &current_pos))
            .collect();
        return ancestor_strings.join("");
    }
    fn item_to_string(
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
                    self.item_to_string(child_id, indent_level + 1, current_pos)
                )
            })
            .collect();
        let children_string = child_strings.join("");
        let bullet = if (child_ids.len() > 0) & !item.expanded {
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

struct Position {
    item_id: ItemId,
}
impl Position {
    pub fn new(item_id: ItemId) -> Self {
        Self { item_id }
    }
}

struct PositionManager {
    current_pos: Position,
}
impl PositionManager {
    pub fn new(initial_pos: Position) -> Self {
        Self {
            current_pos: initial_pos,
        }
    }
    pub fn move_to_position(&mut self, tree: &TreeManager, direction: Direction) {
        let flat_list = tree.to_flat_list();
        let curr_item_index = flat_list
            .iter()
            .position(|&item_id| item_id == self.current_pos.item_id)
            .unwrap() as i8;
        let other_item_index = match direction {
            Direction::Prev => curr_item_index - 1,
            Direction::Next => curr_item_index + 1,
        };
        if (other_item_index < 1) | (other_item_index >= flat_list.len() as i8) {
            return;
        }
        let other_item_id = *flat_list.get(other_item_index as usize).unwrap();
        self.current_pos = Position::new(other_item_id);
    }
}

enum Direction {
    Prev,
    Next,
}

fn main() -> io::Result<()> {
    terminal::enable_raw_mode()?;

    let mut tree_mgr = TreeManager::new();
    tree_mgr.add_item(Item::new(1, "1"), ROOT_ID);
    tree_mgr.add_item(Item::new(2, "1.1"), 1);
    tree_mgr.add_item(Item::new(3, "1.2"), 1);
    tree_mgr.add_item(Item::new(4, "1.2.1"), 3);
    tree_mgr.add_item(Item::new(5, "1.2"), 1);
    tree_mgr.add_item(Item::new(6, "2"), ROOT_ID);

    let mut pos_mgr = PositionManager::new(Position::new(1));

    fn redraw(tree_mgr: &TreeManager, current_pos: &Position) {
        let _ = stdout()
            .queue(Clear(ClearType::All))
            .unwrap()
            .queue(Print(tree_mgr.to_string(&current_pos)));
    }

    redraw(&tree_mgr, &pos_mgr.current_pos);
    loop {
        if poll(Duration::from_millis(500))? {
            let event = event::read()?;
            if let Event::Key(KeyEvent {
                code: KeyCode::Up,
                kind: KeyEventKind::Press,
                ..
            }) = event
            {
                pos_mgr.move_to_position(&tree_mgr, Direction::Prev);
                redraw(&tree_mgr, &pos_mgr.current_pos);
            } else if let Event::Key(KeyEvent {
                code: KeyCode::Down,
                kind: KeyEventKind::Press,
                ..
            }) = event
            {
                pos_mgr.move_to_position(&tree_mgr, Direction::Next);
                redraw(&tree_mgr, &pos_mgr.current_pos);
            }
        }
    }
    // terminal::disable_raw_mode()
}
