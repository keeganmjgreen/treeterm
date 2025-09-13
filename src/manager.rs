use crate::{
    item::{Item, ItemId},
    navigation::{AbsPosition, Breadcrumbs, ScreenPosition},
    text_wrapping::wrap_text,
    tree::{ROOT_ID, Tree},
    utils::flatten_indexmap,
};
use crossterm::{
    QueueableCommand,
    cursor::MoveTo,
    style::{Print, PrintStyledContent, StyledContent, Stylize},
    terminal::{Clear, ClearType, size},
};
use indexmap::IndexMap;
use std::{
    cmp::{max, min},
    io::stdout,
};

type Textline = Vec<StyledContent<String>>;

pub struct Manager {
    tree: Tree,
    curr_screen_pos: ScreenPosition,
    viewport_top: ScreenPosition,
    viewport_bottom: Option<ScreenPosition>,
    breadcrumbs: Breadcrumbs,
}
impl Manager {
    pub fn new(
        tree: Tree,
        initial_abs_pos: AbsPosition,
        initial_scroll_pos: ScreenPosition,
        breadcrumbs: Breadcrumbs,
    ) -> Self {
        let current_screen_pos = abs_pos_to_screen_pos(&tree, &breadcrumbs, &initial_abs_pos);
        let mut mgr = Self {
            tree,
            curr_screen_pos: current_screen_pos,
            viewport_top: initial_scroll_pos,
            viewport_bottom: None,
            breadcrumbs,
        };
        mgr.redraw();
        return mgr;
    }

    /* Methods for working with absolute positioning. */

    fn get_abs_pos(&self) -> AbsPosition {
        return screen_pos_to_abs_pos(&self.tree, &self.breadcrumbs, &self.curr_screen_pos);
    }

    fn set_abs_pos(&mut self, abs_pos: &AbsPosition) {
        self.curr_screen_pos = abs_pos_to_screen_pos(&self.tree, &self.breadcrumbs, &abs_pos);
    }

    fn possibly_scroll(&mut self, direction: &VertDir) {
        let should_scroll = match direction {
            VertDir::Prev => self.viewport_top.vertically_eq(&self.curr_screen_pos),
            VertDir::Next => self
                .viewport_bottom
                .clone()
                .unwrap()
                .vertically_eq(&self.curr_screen_pos),
        };
        if should_scroll {
            self.viewport_top = self._move_vertically(&self.viewport_top, &direction);
        }
    }

    /* Methods for rendering the tree. */

    pub fn redraw(&mut self) {
        let _ = stdout()
            .queue(Clear(ClearType::All))
            .unwrap()
            .queue(MoveTo(0, 0));
        let textlines_by_item = self.item_to_string(self.breadcrumbs.tip(), &self.curr_screen_pos);
        let textlines_by_item_line_pair = flatten_indexmap(textlines_by_item);
        let curr_line_index = textlines_by_item_line_pair
            .iter()
            .position(|((item_id, line), _)| {
                (*item_id == self.viewport_top.item_id) & (*line == self.viewport_top.line)
            })
            .unwrap();
        let textlines: Vec<Textline> = textlines_by_item_line_pair.clone().into_values().collect();
        let textlines_at_or_below_curr_line = textlines[curr_line_index..].to_vec();
        let mut n_lines_to_display = size().unwrap().1 as usize - 1;
        if n_lines_to_display > textlines_at_or_below_curr_line.len() {
            n_lines_to_display = textlines_at_or_below_curr_line.len();
        }
        let textlines_on_screen = textlines_at_or_below_curr_line[..n_lines_to_display].to_vec();
        for textline in textlines_on_screen {
            for styled_content in textline {
                let _ = stdout().queue(PrintStyledContent(styled_content.clone()));
            }
            let _ = stdout().queue(Print("\r\n"));
        }
        let item_line_pairs: Vec<(i32, usize)> = textlines_by_item_line_pair.into_keys().collect();
        let last_item_line_pair = item_line_pairs[curr_line_index + n_lines_to_display - 1];
        self.viewport_bottom = Some(ScreenPosition::new(
            last_item_line_pair.0,
            last_item_line_pair.1,
            0,
        ));
    }

    fn item_to_string(
        &self,
        item_id: ItemId,
        screen_pos: &ScreenPosition,
    ) -> IndexMap<ItemId, Vec<Textline>> {
        let mut textlines_by_item: IndexMap<ItemId, Vec<Textline>> = IndexMap::new();
        if item_id == ROOT_ID {
            let ancestor_ids = self.tree.get_child_ids(item_id);
            for ancestor_id in ancestor_ids {
                textlines_by_item.extend(self._item_to_string(ancestor_id, 1, screen_pos));
            }
        } else {
            textlines_by_item.extend(self._item_to_string(item_id, 0, screen_pos));
        }
        return textlines_by_item;
    }

    fn _item_to_string(
        &self,
        item_id: ItemId,
        indent_level: i8,
        screen_pos: &ScreenPosition,
    ) -> IndexMap<ItemId, Vec<Textline>> {
        let item = self.tree.get_item(item_id);
        let child_ids = self.tree.get_child_ids(item_id);
        let line_strings = get_line_strings(&self.tree, item_id, indent_level);
        let mut textlines_by_item: IndexMap<ItemId, Vec<Textline>> = IndexMap::new();
        textlines_by_item.insert(item_id, Vec::new());
        for (i, line_string) in line_strings.iter().enumerate() {
            let mut line_contents = Vec::new();
            line_contents.push("   ".repeat(max(indent_level - 1, 0) as usize).stylize());
            if i == 0 {
                let bullet = if (indent_level == 0) & (item_id != ROOT_ID) {
                    "^"
                } else if (child_ids.len() > 0) & item.folded {
                    "+"
                } else {
                    "-"
                };
                line_contents.push(bullet.to_string().stylize());
                let arrow = if item_id == screen_pos.item_id {
                    ">"
                } else {
                    " "
                };
                line_contents.push(arrow.to_string().stylize());
                line_contents.push(" ".to_string().stylize());
            } else {
                line_contents.push("   ".to_string().stylize());
            }
            if (item_id == screen_pos.item_id) && (i == screen_pos.line) {
                let mut col = screen_pos.col;
                col = min(col, line_strings[screen_pos.line].chars().count() - 1);
                line_contents.push(line_string[..col].to_string().stylize());
                line_contents.push(
                    line_string
                        .chars()
                        .nth(col)
                        .unwrap()
                        .to_string()
                        .stylize()
                        .negative(),
                );
                line_contents.push(line_string[(col + 1)..].to_string().stylize());
            } else {
                line_contents.push(line_string.clone().stylize());
            }
            textlines_by_item
                .get_mut(&item_id)
                .unwrap()
                .push(line_contents);
        }
        if !item.folded {
            for child_id in child_ids {
                textlines_by_item.extend(self._item_to_string(
                    child_id,
                    indent_level + 1,
                    screen_pos,
                ));
            }
        }
        return textlines_by_item;
    }

    fn get_line_strings(&self, item_id: ItemId) -> Vec<String> {
        let indent_level = get_indent_level(&self.tree, &self.breadcrumbs, item_id);
        return get_line_strings(&self.tree, item_id, indent_level);
    }

    fn get_item_depth(&self, item_id: ItemId) -> i8 {
        return get_item_depth(&self.tree, item_id);
    }

    /* Methods for moving about the tree. */

    pub fn move_horizontally(&mut self, direction: HorizDir) {
        let line_strings = self.get_line_strings(self.curr_screen_pos.item_id);
        if self.curr_screen_pos.col >= line_strings[self.curr_screen_pos.line].chars().count() {
            self.curr_screen_pos.col = line_strings[self.curr_screen_pos.line].chars().count() - 1;
        }
        let mut curr_abs_pos = self.get_abs_pos();
        let at_first_char = curr_abs_pos.char == 0;
        let at_last_char = curr_abs_pos.char == line_strings.join("").chars().count() - 1;
        if match direction {
            HorizDir::Left => at_first_char,
            HorizDir::Right => at_last_char,
        } {
            let vertical_direction = match direction {
                HorizDir::Left => &VertDir::Prev,
                HorizDir::Right => &VertDir::Next,
            };
            let other_item_id = self.find_adjacent_item(&self.curr_screen_pos, vertical_direction);
            if other_item_id.is_none() {
                return;
            }
            curr_abs_pos.item_id = other_item_id.unwrap();
            curr_abs_pos.char = match direction {
                HorizDir::Left => {
                    self.get_line_strings(other_item_id.unwrap())
                        .join("")
                        .chars()
                        .count()
                        - 1
                }
                HorizDir::Right => 0,
            };
            self.possibly_scroll(vertical_direction);
            self.set_abs_pos(&curr_abs_pos);
            return;
        }
        curr_abs_pos.char = match direction {
            HorizDir::Left => curr_abs_pos.char - 1,
            HorizDir::Right => curr_abs_pos.char + 1,
        };
        self.set_abs_pos(&curr_abs_pos);
    }

    pub fn move_vertically(&mut self, direction: VertDir) {
        self.possibly_scroll(&direction);
        self.curr_screen_pos = self._move_vertically(&self.curr_screen_pos, &direction);
    }

    fn _move_vertically(&self, screen_pos: &ScreenPosition, direction: &VertDir) -> ScreenPosition {
        let moving_within_item = match direction {
            VertDir::Prev => screen_pos.line > 0,
            VertDir::Next => screen_pos.line < self.get_line_strings(screen_pos.item_id).len() - 1,
        };
        if moving_within_item {
            let mut new_screen_pos = screen_pos.clone();
            new_screen_pos.line = match direction {
                VertDir::Prev => screen_pos.line - 1,
                VertDir::Next => screen_pos.line + 1,
            };
            return new_screen_pos;
        } else {
            return self.move_to_adjacent_item(&screen_pos, &direction);
        }
    }

    fn move_to_adjacent_item(
        &self,
        screen_pos: &ScreenPosition,
        direction: &VertDir,
    ) -> ScreenPosition {
        let other_item_id = self.find_adjacent_item(&screen_pos, &direction);
        if other_item_id.is_none() {
            return screen_pos.clone();
        }
        let other_item_n_lines = self.get_line_strings(other_item_id.unwrap()).len();
        return ScreenPosition::new(
            other_item_id.unwrap(),
            match direction {
                VertDir::Prev => other_item_n_lines - 1,
                VertDir::Next => 0,
            },
            screen_pos.col,
        );
    }

    fn find_adjacent_item(
        &self,
        screen_pos: &ScreenPosition,
        direction: &VertDir,
    ) -> Option<ItemId> {
        let flat_list = self.item_to_flat_list(self.breadcrumbs.tip());
        let curr_item_index = flat_list
            .iter()
            .position(|&item_id| item_id == screen_pos.item_id)
            .unwrap() as i8;
        let other_item_index = match direction {
            VertDir::Prev => curr_item_index - 1,
            VertDir::Next => curr_item_index + 1,
        };
        if (other_item_index < 0) | (other_item_index >= flat_list.len() as i8) {
            return None;
        }
        let other_item_id = *flat_list.get(other_item_index as usize).unwrap();
        if other_item_id == ROOT_ID {
            return None;
        }
        return Some(other_item_id);
    }

    fn find_prev_sibling(&self) -> Option<ItemId> {
        let parent_id = *self
            .tree
            .get_parent_id(self.curr_screen_pos.item_id)
            .unwrap();
        let child_ids_of_parent = self.tree.get_child_ids(parent_id);
        let curr_item_index = child_ids_of_parent
            .iter()
            .position(|&child_id| child_id == self.curr_screen_pos.item_id)
            .unwrap();
        if curr_item_index == 0 {
            return None;
        };
        return Some(*child_ids_of_parent.get(curr_item_index - 1).unwrap());
    }

    fn item_to_flat_list(&self, item_id: ItemId) -> Vec<ItemId> {
        let child_ids = self.tree.get_child_ids(item_id);
        let mut flat_list = Vec::new();
        flat_list.insert(0, item_id);
        if (item_id == ROOT_ID) || !self.tree.get_item(item_id).folded {
            let child_flat_lists = child_ids
                .iter()
                .map(|&child_id| self.item_to_flat_list(child_id));
            let children_flat_list: Vec<_> = child_flat_lists.flatten().collect();
            flat_list.extend(children_flat_list);
        }
        return flat_list;
    }

    /* Methods for zooming in and out. */

    pub fn zoom_in(&mut self) {
        if self.curr_screen_pos.item_id == self.breadcrumbs.tip() {
            return;
        }
        let curr_abs_pos = self.get_abs_pos();
        self.breadcrumbs.push(self.curr_screen_pos.item_id);
        self.unfold(None);
        self.set_abs_pos(&curr_abs_pos);
        self.viewport_top = self.curr_screen_pos.clone();
    }

    pub fn zoom_out(&mut self) {
        let curr_item_id = self.curr_screen_pos.item_id;
        if curr_item_id != self.breadcrumbs.tip() {
            let parent_id = *self.tree.get_parent_id(curr_item_id).unwrap();
            self.move_to_parent(parent_id);
            if parent_id == ROOT_ID {
                return;
            }
            self.viewport_top = ScreenPosition::new(parent_id, 0, 0);
            return;
        }
        let curr_abs_pos = self.get_abs_pos();
        self.breadcrumbs.pop();
        self.set_abs_pos(&curr_abs_pos);
    }

    /* Methods for folding and unfolding. */

    pub fn fold(&mut self) {
        let curr_item_id = self.curr_screen_pos.item_id;
        if curr_item_id == self.breadcrumbs.tip() {
            return;
        }
        let mut curr_item = self.tree.get_item(curr_item_id);
        if curr_item.folded | (self.tree.get_child_ids(curr_item_id).len() == 0) {
            let parent_id = *self.tree.get_parent_id(curr_item_id).unwrap();
            if parent_id == self.breadcrumbs.tip() {
                return;
            }
            self.move_to_parent(parent_id);
            self.fold();
        } else {
            curr_item.folded = true;
            self.tree.set_item(curr_item_id, curr_item);
        }
    }

    fn move_to_parent(&mut self, parent_id: i32) {
        if parent_id == ROOT_ID {
            return;
        }
        self.curr_screen_pos = ScreenPosition::new(parent_id, 0, 0);
    }

    pub fn unfold(&mut self, maybe_item_id: Option<ItemId>) {
        let item_id = maybe_item_id.unwrap_or(self.curr_screen_pos.item_id);
        let mut curr_item = self.tree.get_item(item_id);
        if !curr_item.folded {
            return;
        }
        curr_item.folded = false;
        self.tree.set_item(item_id, curr_item);
    }

    /* Methods for editing text. */

    pub fn insert_char(&mut self, ch: char) {
        let curr_item_id = self.curr_screen_pos.item_id;
        let mut curr_abs_pos = self.get_abs_pos();
        let mut curr_item = self.tree.get_item(curr_item_id);
        curr_item.content.insert(curr_abs_pos.char, ch);
        self.tree.set_item(curr_item_id, curr_item);
        curr_abs_pos.char += 1;
        let prev_screen_pos = self.curr_screen_pos.clone();
        self.set_abs_pos(&curr_abs_pos);
        if (self.curr_screen_pos.line > prev_screen_pos.line)
            & (prev_screen_pos.vertically_eq(&self.viewport_bottom.clone().unwrap()))
        {
            self.viewport_top = self._move_vertically(&self.viewport_top, &VertDir::Next);
        }
    }

    pub fn enter(&mut self) {
        let curr_abs_pos = self.get_abs_pos();
        let curr_item_id = curr_abs_pos.item_id;
        let mut curr_item = self.tree.get_item(curr_item_id);
        self.tree.set_item(curr_item_id, curr_item.clone());
        let new_item = Item::new(&curr_item.content[curr_abs_pos.char..], false);
        let new_item_id = self.tree.next_item_id();
        if curr_item.folded | (self.tree.get_child_ids(curr_item_id).len() == 0) {
            self.tree.insert_item(
                new_item,
                new_item_id,
                self.tree.get_child_index(curr_item_id) + 1,
                *self.tree.get_parent_id(curr_item_id).unwrap(),
            );
        } else {
            self.tree
                .insert_item(new_item, new_item_id, 0, curr_item_id);
        }
        curr_item.content = curr_item.content[..curr_abs_pos.char].to_string();
        self.tree.set_item(curr_item_id, curr_item);
        self.move_horizontally(HorizDir::Right);
    }

    pub fn backspace(&mut self) {
        let curr_item_id = self.curr_screen_pos.item_id;
        let mut curr_abs_pos = self.get_abs_pos();
        if curr_abs_pos.char == 0 {
            let curr_item_child_ids = self.tree.get_child_ids(curr_item_id);
            let maybe_prev_item_id = self.find_adjacent_item(&self.curr_screen_pos, &VertDir::Prev);
            if maybe_prev_item_id.is_none() {
                return;
            }
            let prev_item_id = maybe_prev_item_id.unwrap();
            let mut prev_item = self.tree.get_item(prev_item_id);
            let prev_item_child_ids = self.tree.get_child_ids(prev_item_id);
            if (curr_item_child_ids.len() == 0)
                | (prev_item_child_ids.len() == 0)
                    & (self.get_item_depth(curr_item_id) == self.get_item_depth(prev_item_id))
            {
                self.move_horizontally(HorizDir::Left);
                prev_item
                    .content
                    .push_str(self.tree.get_item(curr_item_id).content.as_str());
                self.tree.set_item(prev_item_id, prev_item);
                for child_id in curr_item_child_ids {
                    self.tree.make_orphan(child_id);
                    self.tree.set_parent(
                        child_id,
                        self.tree.get_child_ids(prev_item_id).len(),
                        prev_item_id,
                    );
                }
                self.tree.del_item(curr_item_id);
            }
            return;
        }
        let mut curr_item = self.tree.get_item(curr_item_id);
        curr_item.content.remove(max(curr_abs_pos.char, 1) - 1);
        self.tree.set_item(curr_item_id, curr_item);
        curr_abs_pos.char -= 1;
        self.set_abs_pos(&curr_abs_pos);
    }

    pub fn indent(&mut self) {
        let curr_abs_pos = self.get_abs_pos();

        let prev_sibling_id = self.find_prev_sibling();
        if prev_sibling_id.is_none() {
            return;
        }
        let curr_item_id = self.curr_screen_pos.item_id;
        self.tree.make_orphan(curr_item_id);
        self.tree.set_parent(
            curr_item_id,
            self.tree.get_child_ids(prev_sibling_id.unwrap()).len(),
            prev_sibling_id.unwrap(),
        );
        self.unfold(prev_sibling_id);

        self.set_abs_pos(&curr_abs_pos);
    }

    pub fn unindent(&mut self) {
        let curr_abs_pos = self.get_abs_pos();

        let curr_item_id = self.curr_screen_pos.item_id;
        let parent_id = *self.tree.get_parent_id(curr_item_id).unwrap();
        if parent_id == self.breadcrumbs.tip() {
            return;
        }
        let tree = self.tree.clone();
        let grandparent_id = tree.get_parent_id(parent_id);
        if grandparent_id.is_none() {
            return;
        }
        let child_ids_of_grandparent = tree.get_child_ids(*grandparent_id.unwrap());
        let parent_index = child_ids_of_grandparent
            .iter()
            .position(|&child_id| child_id == parent_id)
            .unwrap();
        self.tree.make_orphan(curr_item_id);
        self.tree
            .set_parent(curr_item_id, parent_index + 1, *grandparent_id.unwrap());

        self.set_abs_pos(&curr_abs_pos);

        let n_line_strings = self.get_line_strings(curr_item_id).len();
        if self.viewport_top.line > n_line_strings - 1 {
            self.viewport_top.line = n_line_strings - 1;
        }
    }

    pub fn move_item_vertically(&mut self, direction: VertDir) {
        let curr_item_id = self.curr_screen_pos.item_id;
        let parent_id = *self.tree.get_parent_id(curr_item_id).unwrap();
        let child_ids_of_parent = self.tree.get_child_ids(parent_id);
        let mut curr_item_index = child_ids_of_parent
            .iter()
            .position(|&child_id| child_id == curr_item_id)
            .unwrap() as i16;
        curr_item_index = match direction {
            VertDir::Prev => curr_item_index - 1,
            VertDir::Next => curr_item_index + 1,
        };
        if (curr_item_index < 0) | (curr_item_index >= child_ids_of_parent.len() as i16) {
            return;
        }
        self.tree.make_orphan(curr_item_id);
        self.tree
            .set_parent(curr_item_id, curr_item_index as usize, parent_id);
    }
}

fn abs_pos_to_screen_pos(
    tree: &Tree,
    breadcrumbs: &Breadcrumbs,
    abs_pos: &AbsPosition,
) -> ScreenPosition {
    let line_strings = get_line_strings(
        tree,
        abs_pos.item_id,
        get_indent_level(tree, &breadcrumbs, abs_pos.item_id),
    );
    let mut remaining_chars = abs_pos.char;
    let mut line: usize = 0;
    let mut col: usize = 0;
    for line_string in &line_strings {
        if remaining_chars < line_string.chars().count() {
            col = remaining_chars;
            break;
        }
        line += 1;
        remaining_chars -= line_string.chars().count();
    }
    return ScreenPosition::new(abs_pos.item_id, line, col);
}

fn screen_pos_to_abs_pos(
    tree: &Tree,
    breadcrumbs: &Breadcrumbs,
    screen_pos: &ScreenPosition,
) -> AbsPosition {
    let line_strings = get_line_strings(
        tree,
        screen_pos.item_id,
        get_indent_level(tree, breadcrumbs, screen_pos.item_id),
    );
    let prev_lines_chars: usize = line_strings[..screen_pos.line]
        .iter()
        .map(String::len)
        .sum();
    return AbsPosition::new(
        screen_pos.item_id,
        prev_lines_chars
            + min(
                screen_pos.col,
                line_strings[screen_pos.line].chars().count() - 1,
            ),
    );
}

fn get_indent_level(tree: &Tree, breadcrumbs: &Breadcrumbs, item_id: ItemId) -> i8 {
    return get_item_depth(tree, item_id) - get_item_depth(tree, breadcrumbs.tip());
}

fn get_item_depth(tree: &Tree, item_id: ItemId) -> i8 {
    let mut curr_item_id = item_id;
    let mut curr_depth: i8 = 0;
    loop {
        let parent_id = tree.get_parent_id(curr_item_id);
        if parent_id.is_some() {
            curr_depth += 1;
            curr_item_id = *parent_id.unwrap();
        } else {
            break;
        }
    }
    return curr_depth;
}

pub fn get_line_strings(tree: &Tree, item_id: ItemId, indent_level: i8) -> Vec<String> {
    let item = tree.get_item(item_id);
    let mut line_strings: Vec<_> = wrap_text(
        item.content,
        (size().unwrap().0 as i8 - 3 * max(indent_level, 1) - 1) as usize,
    );
    let n_line_strings = line_strings.clone().len();
    line_strings[n_line_strings - 1].push(' ');
    return line_strings;
}

pub enum HorizDir {
    Left,
    Right,
}

pub enum VertDir {
    Prev,
    Next,
}
