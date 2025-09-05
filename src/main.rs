use crossterm::{
    event::{self, Event, KeyCode, KeyEvent, KeyEventKind, poll},
    terminal::{self},
};
use std::{
    io::{self},
    time::Duration,
};

mod item;
mod position;
mod manager;
mod tree;

use crate::{
    item::Item,
    position::Position,
    manager::{Direction, Manager},
    tree::ROOT_ID,
};

fn main() -> io::Result<()> {
    terminal::enable_raw_mode()?;

    let mut mgr = Manager::new(Position::new(1));
    mgr.add_item(Item::new(1, "1"), ROOT_ID);
    mgr.add_item(Item::new(2, "1.1"), 1);
    mgr.add_item(Item::new(3, "1.2"), 1);
    mgr.add_item(Item::new(4, "1.2.1"), 3);
    mgr.add_item(Item::new(5, "1.2"), 1);
    mgr.add_item(Item::new(6, "2"), ROOT_ID);

    mgr.redraw();
    loop {
        if poll(Duration::from_millis(500))? {
            let event = event::read()?;
            if let Event::Key(KeyEvent {
                code: KeyCode::Up,
                kind: KeyEventKind::Press,
                ..
            }) = event
            {
                mgr.move_to_position(Direction::Prev);
                mgr.redraw();
            } else if let Event::Key(KeyEvent {
                code: KeyCode::Down,
                kind: KeyEventKind::Press,
                ..
            }) = event
            {
                mgr.move_to_position(Direction::Next);
                mgr.redraw();
            }
        }
    }
    // terminal::disable_raw_mode()
}
