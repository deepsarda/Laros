//! The strings in Rust code, as the program would have them.

use super::PLACE;

/// Every string literal in `code`, in order, with its escapes read. In one that `format!` fills, each
/// hole is a [`PLACE`]. The marks `«` and `»`, which show where a test expects an error, are left out.
pub(super) fn strings(code: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut rest = code;
    // The last name before `rest`, with a macro's `!`.
    let mut name = "";
    while let Some(c) = rest.chars().next() {
        let len = if rest.starts_with("//") {
            rest.find('\n').unwrap_or(rest.len())
        } else if rest.starts_with("/*") {
            block_comment(rest)
        } else if let Some((text, len)) = string(rest) {
            let text = if name == "format!" {
                with_places(&text)
            } else {
                text
            };
            found.push(text.replace(['«', '»'], ""));
            len
        } else if c == '\'' {
            character_or_lifetime(rest)
        } else if is_in_a_word(c) {
            let end = rest.find(|c| !is_in_a_word(c)).unwrap_or(rest.len());
            let end = end + usize::from(rest[end..].starts_with('!'));
            name = &rest[..end];
            end
        } else {
            c.len_utf8()
        };
        rest = &rest[len..];
    }
    found
}

fn is_in_a_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// The length of the block comment that `code` starts with, which may hold others.
fn block_comment(code: &str) -> usize {
    let (mut at, mut depth) = (0, 0_usize);
    while let Some(c) = code[at..].chars().next() {
        let rest = &code[at..];
        if rest.starts_with("/*") {
            depth += 1;
            at += 2;
        } else if rest.starts_with("*/") {
            depth -= 1;
            at += 2;
        } else {
            at += c.len_utf8();
        }
        if depth == 0 {
            break;
        }
    }
    at
}

/// The text of the string literal that `code` starts with, a byte string's too, and the literal's
/// length.
fn string(code: &str) -> Option<(String, usize)> {
    let after_b = code.strip_prefix('b').unwrap_or(code);
    if let Some(raw) = after_b.strip_prefix('r') {
        let hashes = raw.len() - raw.trim_start_matches('#').len();
        let body = raw[hashes..].strip_prefix('"')?;
        let end = format!("\"{}", &raw[..hashes]);
        let text = &body[..body.find(&end)?];
        let len = code.len() - body.len() + text.len() + end.len();
        return Some((text.to_owned(), len));
    }
    let mut rest = after_b.strip_prefix('"')?;
    let mut text = String::new();
    loop {
        let c = rest.chars().next()?;
        rest = &rest[c.len_utf8()..];
        match c {
            '"' => return Some((text, code.len() - rest.len())),
            '\\' => rest = escape(rest, &mut text)?,
            _ => text.push(c),
        }
    }
}

/// Writes what the escape stands for whose `\` is before `rest`, and returns what follows it.
fn escape<'a>(rest: &'a str, text: &mut String) -> Option<&'a str> {
    let c = rest.chars().next()?;
    let after = &rest[c.len_utf8()..];
    let (code, after) = match c {
        // The string goes on at the next line's first character.
        '\n' | '\r' => return Some(after.trim_start()),
        'x' => after.split_at_checked(2)?,
        'u' => after.strip_prefix('{')?.split_once('}')?,
        _ => {
            text.push(match c {
                'n' => '\n',
                'r' => '\r',
                't' => '\t',
                '0' => '\0',
                itself => itself,
            });
            return Some(after);
        }
    };
    let code = u32::from_str_radix(&code.replace('_', ""), 16).ok()?;
    text.push(char::from_u32(code)?);
    Some(after)
}

/// The length of the character that `code` starts with, or of a lifetime's `'` alone.
fn character_or_lifetime(code: &str) -> usize {
    let mut chars = code.char_indices().skip(1);
    let end = match chars.next() {
        // An escape has a character after its `\`, which may be a `'`.
        Some((_, '\\')) => code[3..].find('\'').map(|end| end + 3),
        Some(_) => chars.next().filter(|&(_, c)| c == '\'').map(|(at, _)| at),
        None => None,
    };
    end.map_or(1, |end| end + 1)
}

/// `template`, which `format!` fills, with a [`PLACE`] for each hole and one brace for two.
fn with_places(template: &str) -> String {
    let mut text = String::new();
    let mut chars = template.chars().peekable();
    while let Some(c) = chars.next() {
        if "{}".contains(c) && chars.peek() == Some(&c) {
            chars.next();
            text.push(c);
        } else if c == '{' {
            chars.by_ref().find(|&c| c == '}');
            text.push(PLACE);
        } else {
            text.push(c);
        }
    }
    text
}

#[cfg(test)]
mod tests {
    use super::strings;

    #[test]
    fn a_string_has_its_escapes_read() {
        let code = r#"f("a\n\t\"b\\", "\x41\u{e9}\u{1_F600}", "a \
            b", b"c", "")"#;
        assert_eq!(strings(code), ["a\n\t\"b\\", "Aé😀", "a b", "c", ""]);
    }

    #[test]
    fn a_raw_string_is_as_written() {
        let code = "r\"a\\n\"; r#\"say \"hi\"\"#; br##\"a\"#b\"##";
        assert_eq!(strings(code), ["a\\n", "say \"hi\"", "a\"#b"]);
    }

    #[test]
    fn a_quote_in_a_comment_or_a_character_starts_no_string() {
        let code = "// it's \"a\n/* \"b /* \"c */ \" */ '\"' '\\'' '\\u{22}' b'\"' &'a str \"d\"";
        assert_eq!(strings(code), ["d"]);
    }

    #[test]
    fn a_template_has_a_place_for_each_hole() {
        let code = "format!(\"f() {{ {} {a:?} }}\"); g(\"{b}\")";
        assert_eq!(strings(code), ["f() { § § }", "{b}"]);
    }

    #[test]
    fn the_marks_of_an_expected_error_are_left_out() {
        assert_eq!(strings("(\"a = «b»\", 1)"), ["a = b"]);
    }
}
