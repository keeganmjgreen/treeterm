use crossterm::{
    event::{self, poll, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers},
    terminal::{self},
};
use std::{
    io::{self},
    time::Duration,
};

mod item;
mod manager;
mod navigation;
mod tree;

use crate::{
    item::Item,
    manager::{Direction, Manager},
    navigation::{Breadcrumbs, Position},
    tree::ROOT_ID,
};

fn main() -> io::Result<()> {
    terminal::enable_raw_mode()?;

    let mut mgr = Manager::new(Position::new(1), Breadcrumbs::new());
    mgr.add_item(Item::new("1"), 1, ROOT_ID);
    mgr.add_item(Item::new("1.1"), 2, 1);
    mgr.add_item(Item::new("1.2"), 3, 1);
    mgr.add_item(Item::new("1.2.1"), 4, 3);
    mgr.add_item(Item::new("1.2"), 5, 1);
    mgr.add_item(Item::new("2"), 6, ROOT_ID);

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
            } else if let Event::Key(KeyEvent {
                code: KeyCode::Left,
                modifiers: KeyModifiers::CONTROL,
                kind: KeyEventKind::Press,
                ..
            }) = event
            {
                mgr.zoom_out();
                mgr.redraw();
            } else if let Event::Key(KeyEvent {
                code: KeyCode::Right,
                modifiers: KeyModifiers::CONTROL,
                kind: KeyEventKind::Press,
                ..
            }) = event
            {
                mgr.zoom_in();
                mgr.redraw();
            } else if let Event::Key(KeyEvent {
                code: KeyCode::Left,
                modifiers: KeyModifiers::SHIFT,
                kind: KeyEventKind::Press,
                ..
            }) = event
            {
                mgr.fold();
                mgr.redraw();
            } else if let Event::Key(KeyEvent {
                code: KeyCode::Right,
                modifiers: KeyModifiers::SHIFT,
                kind: KeyEventKind::Press,
                ..
            }) = event
            {
                mgr.unfold();
                mgr.redraw();
            }
        }
    }
    // terminal::disable_raw_mode()
}
