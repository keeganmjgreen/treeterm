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
mod tree_manager;

use crate::{
    item::Item,
    position::Position,
    position_manager::{Direction, PositionManager},
    tree_manager::{ROOT_ID, TreeManager},
};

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
            .queue(Print(tree_mgr.item_to_string(ROOT_ID, &current_pos)));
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
