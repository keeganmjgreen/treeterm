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

use crate::{
    item::Item,
    manager::{HorizDir, Manager, VertDir},
    navigation::{AbsPosition, Breadcrumbs},
    tree::{ROOT_ID, Tree},
};

fn main() -> io::Result<()> {
    let mut tree = Tree::new();
    tree.add_item(Item::new("Welcome to Treeterm!", false), 1, ROOT_ID);
    tree.add_item(
        Item::new("Treeterm is a high-efficiency note-taking system.", false),
        2,
        ROOT_ID,
    );
    tree.add_item(Item::new("In Treeterm, everything is organized in a hierarchical tree, granting infinite flexibility for organizing and finding your notes.", false), 3, ROOT_ID);
    tree.add_item(Item::new("Branches of the tree can be used as sections, like 'Navigation'. Let's learn how to navigate the tree:", false), 4, ROOT_ID);
    tree.add_item(Item::new("Navigation", false), 5, ROOT_ID);
    tree.add_item(
        Item::new(
            "You can move between items in the current view using the up/down arrow keys. Try it!",
            false,
        ),
        6,
        5,
    );
    tree.add_item(Item::new("Treeterm lets you keep things simple or drill into the details. Try using shift+left/right arrow keys to *fold* and *unfold* this item, then to fold and unfold the 'Navigation' item.", true), 7, 5);
    tree.add_item(Item::new("Great!", false), 8, 7);
    tree.add_item(Item::new("Sometimes you need to focus on something specific. By using ctrl+left/right arrow keys, you can *zoom into* or *zoom out of* the current item. Try doing this with the 'Navigation' item, and then with this item.", true), 9, 5);
    tree.add_item(Item::new("Nicely done!", false), 10, 9);

    let mut mgr = Manager::new(tree, AbsPosition::new(1, 0), Breadcrumbs::new());

    let _ = stdout().queue(Hide).unwrap().queue(EnterAlternateScreen);
    terminal::enable_raw_mode()?;
    mgr.redraw();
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
