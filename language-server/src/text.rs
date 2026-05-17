use tower_lsp::lsp_types::{Position, Range};

pub fn extract_expression(text: &str) -> Option<String> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return None;
    }

    let expression = match find_assignment_operator(trimmed) {
        Some(index) => trimmed[..index].trim_end(),
        None => trimmed.strip_suffix('=').map(str::trim_end).unwrap_or(trimmed),
    };

    if expression.is_empty() {
        None
    } else {
        Some(expression.to_string())
    }
}

pub fn format_selection(expression: &str, result: &str) -> String {
    format!("{} = {}", expression.trim(), result)
}

pub fn format_line(original_line: &str, expression: &str, result: &str) -> String {
    let indentation_len = original_line
        .find(|character: char| !character.is_whitespace())
        .unwrap_or(original_line.len());
    let indentation = &original_line[..indentation_len];
    format!("{}{} = {}", indentation, expression.trim(), result)
}

pub fn range_is_empty(range: &Range) -> bool {
    range.start == range.end
}

pub fn slice_range(text: &str, range: &Range) -> Option<String> {
    let start = offset_at(text, range.start)?;
    let end = offset_at(text, range.end)?;
    text.get(start..end).map(ToString::to_string)
}

pub fn line_text(text: &str, line: u32) -> Option<&str> {
    text.lines().nth(line as usize)
}

pub fn line_range(text: &str, line: u32) -> Option<Range> {
    let line_text = line_text(text, line)?;
    Some(Range {
        start: Position {
            line,
            character: 0,
        },
        end: Position {
            line,
            character: line_text.encode_utf16().count() as u32,
        },
    })
}

fn find_assignment_operator(text: &str) -> Option<usize> {
    let characters: Vec<(usize, char)> = text.char_indices().collect();

    for (index, (byte_index, character)) in characters.iter().enumerate() {
        if *character != '=' {
            continue;
        }

        let previous = index.checked_sub(1).and_then(|prev| characters.get(prev).map(|(_, ch)| *ch));
        let next = characters.get(index + 1).map(|(_, ch)| *ch);

        if matches!(previous, Some('=' | '!' | '<' | '>')) || matches!(next, Some('=')) {
            continue;
        }

        return Some(*byte_index);
    }

    None
}

fn offset_at(text: &str, position: Position) -> Option<usize> {
    let mut line = 0_u32;
    let mut column = 0_u32;

    for (index, character) in text.char_indices() {
        if line == position.line && column == position.character {
            return Some(index);
        }

        if character == '\n' {
            line += 1;
            column = 0;
            continue;
        }

        column += character.len_utf16() as u32;
    }

    if line == position.line && column == position.character {
        Some(text.len())
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::{extract_expression, format_line, format_selection, line_range, slice_range};
    use tower_lsp::lsp_types::{Position, Range};

    #[test]
    fn extracts_assignment_prefix() {
        assert_eq!(extract_expression("2 + 2 =").unwrap(), "2 + 2");
        assert_eq!(extract_expression("2 + 2 = 4").unwrap(), "2 + 2");
    }

    #[test]
    fn keeps_equality_expressions() {
        assert_eq!(extract_expression("2 == 2").unwrap(), "2 == 2");
    }

    #[test]
    fn formats_replacements() {
        assert_eq!(format_selection("2 + 2", "4"), "2 + 2 = 4");
        assert_eq!(format_line("  2 + 2 =", "2 + 2", "4"), "  2 + 2 = 4");
    }

    #[test]
    fn slices_single_line_ranges() {
        let text = "12 + 30\n";
        let range = Range {
            start: Position {
                line: 0,
                character: 0,
            },
            end: Position {
                line: 0,
                character: 7,
            },
        };

        assert_eq!(slice_range(text, &range).unwrap(), "12 + 30");
        assert_eq!(line_range(text, 0).unwrap(), range);
    }
}
