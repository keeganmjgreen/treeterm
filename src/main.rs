use crossterm::{
    QueueableCommand,
    cursor::Hide,
    event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers, poll},
    terminal::{self, EnterAlternateScreen, LeaveAlternateScreen},
};
use std::{
    io::{self, stdout},
    time::Duration,
};

mod item;
mod manager;
mod navigation;
mod text_wrapping;
mod tree;
mod utils;

use crate::{
    manager::{HorizDir, Manager, VertDir},
    navigation::{AbsPosition, Breadcrumbs, ScreenPosition},
    tree::Tree,
};

fn main() -> io::Result<()> {
    let tree = Tree::from_opml();

    let _ = stdout().queue(Hide).unwrap().queue(EnterAlternateScreen);
    terminal::enable_raw_mode()?;

    let mut mgr = Manager::new(
        tree,
        AbsPosition::new(1, 0),
        ScreenPosition::new(1, 0, 0),
        Breadcrumbs::new(),
    );

    loop {
        if poll(Duration::from_millis(500))? {
            let event = event::read()?;
            if let Event::Key(KeyEvent {
                modifiers: KeyModifiers::SHIFT,
                code: KeyCode::Down,
                kind: KeyEventKind::Press,
                ..
            }) = event
            {
                mgr.move_item_vertically(VertDir::Next);
                mgr.redraw();
            } else if let Event::Key(KeyEvent {
                modifiers: KeyModifiers::SHIFT,
                code: KeyCode::Up,
                kind: KeyEventKind::Press,
                ..
            }) = event
            {
                mgr.move_item_vertically(VertDir::Prev);
                mgr.redraw();
            } else if let Event::Key(KeyEvent {
                code: KeyCode::Up,
                kind: KeyEventKind::Press,
                ..
            }) = event
            {
                mgr.move_vertically(VertDir::Prev);
                mgr.redraw();
            } else if let Event::Key(KeyEvent {
                code: KeyCode::Down,
                kind: KeyEventKind::Press,
                ..
            }) = event
            {
                mgr.move_vertically(VertDir::Next);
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
                mgr.unfold(None);
                mgr.redraw();
            } else if let Event::Key(KeyEvent {
                code: KeyCode::Left,
                kind: KeyEventKind::Press,
                ..
            }) = event
            {
                mgr.move_horizontally(HorizDir::Left);
                mgr.redraw();
            } else if let Event::Key(KeyEvent {
                code: KeyCode::Right,
                kind: KeyEventKind::Press,
                ..
            }) = event
            {
                mgr.move_horizontally(HorizDir::Right);
                mgr.redraw();
            } else if let Event::Key(KeyEvent {
                modifiers: KeyModifiers::CONTROL,
                code: KeyCode::Char('c'),
                kind: KeyEventKind::Press,
                ..
            }) = event
            {
                break;
            } else if let Event::Key(KeyEvent {
                code: KeyCode::Char(ch),
                kind: KeyEventKind::Press,
                ..
            }) = event
            {
                mgr.insert_char(ch);
                mgr.redraw();
            } else if let Event::Key(KeyEvent {
                code: KeyCode::Enter,
                kind: KeyEventKind::Press,
                ..
            }) = event
            {
                mgr.enter();
                mgr.redraw();
            } else if let Event::Key(KeyEvent {
                code: KeyCode::Backspace,
                kind: KeyEventKind::Press,
                ..
            }) = event
            {
                mgr.backspace();
                mgr.redraw();
            } else if let Event::Key(KeyEvent {
                code: KeyCode::Tab,
                kind: KeyEventKind::Press,
                ..
            }) = event
            {
                mgr.indent();
                mgr.redraw();
            } else if let Event::Key(KeyEvent {
                code: KeyCode::BackTab,
                kind: KeyEventKind::Press,
                ..
            }) = event
            {
                mgr.unindent();
                mgr.redraw();
            }
        }
    }
    let _ = terminal::disable_raw_mode();
    let _ = stdout().queue(LeaveAlternateScreen);
    Ok(())
}
