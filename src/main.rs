use crossterm::{
    QueueableCommand,
    event::{self, Event, KeyCode, KeyEvent, KeyEventKind, poll},
    style::Print,
    terminal::{self, Clear, ClearType},
};
use std::{
    io::{self, stdout},
    time::Duration,
};

mod item;
mod position;
mod position_manager;
mod tree;

use crate::{
    item::Item,
    position::Position,
    position_manager::{Direction, PositionManager},
    tree::{ROOT_ID, Tree},
};

fn main() -> io::Result<()> {
    terminal::enable_raw_mode()?;

    let mut tree = Tree::new();
    tree.add_item(Item::new(1, "1"), ROOT_ID);
    tree.add_item(Item::new(2, "1.1"), 1);
    tree.add_item(Item::new(3, "1.2"), 1);
    tree.add_item(Item::new(4, "1.2.1"), 3);
    tree.add_item(Item::new(5, "1.2"), 1);
    tree.add_item(Item::new(6, "2"), ROOT_ID);

    let mut pos_mgr = PositionManager::new(Position::new(1));

    fn redraw(tree: &Tree, current_pos: &Position) {
        let _ = stdout()
            .queue(Clear(ClearType::All))
            .unwrap()
            .queue(Print(tree.item_to_string(ROOT_ID, &current_pos)));
    }

    redraw(&tree, &pos_mgr.current_pos);
    loop {
        if poll(Duration::from_millis(500))? {
            let event = event::read()?;
            if let Event::Key(KeyEvent {
                code: KeyCode::Up,
                kind: KeyEventKind::Press,
                ..
            }) = event
            {
                pos_mgr.move_to_position(&tree, Direction::Prev);
                redraw(&tree, &pos_mgr.current_pos);
            } else if let Event::Key(KeyEvent {
                code: KeyCode::Down,
                kind: KeyEventKind::Press,
                ..
            }) = event
            {
                pos_mgr.move_to_position(&tree, Direction::Next);
                redraw(&tree, &pos_mgr.current_pos);
            }
        }
    }
    // terminal::disable_raw_mode()
}
