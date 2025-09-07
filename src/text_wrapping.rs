pub fn wrap_text(text: String, width: usize) -> Vec<String> {
    let mut remaining_text = text;
    let mut wrapped_lines: Vec<String> = Vec::new();
    loop {
        let line_last_char = remaining_text.chars().nth(width);
        if line_last_char.is_none() {
            wrapped_lines.push(remaining_text.clone());
            break;
        }
        let until_width = remaining_text[..(width + 1)].to_string();
        let match_indices = until_width.match_indices(' ');
        if (line_last_char.unwrap() == ' ') | (match_indices.clone().count() == 0) {
            wrapped_lines.push(until_width);
            remaining_text = remaining_text[(width + 1)..].to_string();
            continue;
        }
        let line_break_idx = match_indices.last().unwrap().0;
        wrapped_lines.push(remaining_text[..(line_break_idx + 1)].to_string());
        remaining_text = remaining_text[(line_break_idx + 1)..].to_string();
    }
    return wrapped_lines;
}
