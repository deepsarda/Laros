//! What tags a string in backticks. JavaScript takes any value there, as in ``styled.button`…` `` and
//! ``styled(Link)`…` ``, TypeScript one with type arguments too, as in ``styled.h1<Props>`…` ``, and
//! Laros a single name (Language specification → Lexical structure → Literals → Tagged strings). So
//! behind any other value, the string in Laros's quotes would be an error of its own, and what's meant
//! is a call: `styled.button("…")`.

/// How far back a value is read, which is as much of it as fits before its string in a message.
const MOST_SHOWN: usize = 100;

/// How long type arguments before a string may be, in bytes. The type in them may have several lines.
const MOST_OF_TYPES: usize = 1_000;

/// The value that ends right before byte `at`, as its call is written: a member, a call, an index, or
/// a value with type arguments. What stands further back than a message shows is a `…`, and so is a
/// line above. `None` behind a single name, and where no value ends.
pub(super) fn value_before(text: &str, at: usize) -> Option<String> {
    let before = &text[..at];
    let Some(types_at) = type_args_start(before) else {
        let value = Value::at_end_of(before)?;
        return (!value.is_name).then(|| value.shown());
    };
    let value = Value::at_end_of(&before[..types_at])?.shown();
    if value.ends_with([')', ']']) {
        // Only a function's own name takes type arguments in Laros.
        return Some(value);
    }
    let types = &before[types_at..];
    if types.contains('\n') || value.len() + types.len() > MOST_SHOWN {
        Some(format!("{value}<…>"))
    } else {
        Some(value + types)
    }
}

/// What stands before the value that `text` ends with, if that's a name or a member, as in `sql`,
/// `styled.button` and `styled(Link).attrs`: straight after one, a string is tagged.
pub(super) fn before_named_value(text: &str) -> Option<&str> {
    let name = &text[text.trim_end_matches(is_in_name).len()..];
    if name.is_empty() || name.starts_with(|c: char| c.is_ascii_digit()) {
        return None;
    }
    let value = Value::at_end_of(text)?;
    Some(&text[..text.len() - value.written.len()])
}

/// A value that a text ends with, from as far back as a message shows on its line.
struct Value<'a> {
    written: &'a str,
    /// It's a single name.
    is_name: bool,
    /// More of it stands further back, or on the line above.
    is_cut: bool,
}

impl<'a> Value<'a> {
    fn at_end_of(text: &'a str) -> Option<Self> {
        let seen = last_bytes(text, MOST_SHOWN);
        let seen = seen.rsplit('\n').next().unwrap_or_default();
        let mut rest = seen;
        let mut is_name = true;
        let mut is_cut = false;
        while ends_value(rest) {
            if rest.ends_with([')', ']']) {
                is_name = false;
                let Some(before) = before_brackets(rest) else {
                    is_cut = true;
                    break;
                };
                // A call may have type arguments of its own: `styled.a.attrs<Props>(…)`.
                rest = type_args_start(before).map_or(before, |types| &before[..types]);
                continue;
            }
            rest = rest.trim_end_matches(is_in_name);
            let Some(before) = rest.strip_suffix('.') else {
                break;
            };
            is_name = false;
            rest = before.strip_suffix('?').unwrap_or(before);
            is_cut = !ends_value(rest);
        }
        let written = &seen[rest.len()..];
        (is_cut || !written.is_empty()).then_some(Self {
            written,
            is_name,
            is_cut,
        })
    }

    /// The value as a message shows it.
    fn shown(&self) -> String {
        let cut = if self.is_cut { "…" } else { "" };
        format!("{cut}{}", self.written)
    }
}

/// Whether `text` ends with a name or a closing bracket, as a value does that something is done with.
fn ends_value(text: &str) -> bool {
    text.ends_with(|c| is_in_name(c) || matches!(c, ')' | ']'))
}

/// What stands before the brackets that `text` ends with, if they open in it.
fn before_brackets(text: &str) -> Option<&str> {
    let mut depth = 0usize;
    for (at, c) in text.char_indices().rev() {
        match c {
            ')' | ']' => depth += 1,
            '(' | '[' => {
                depth -= 1;
                if depth == 0 {
                    return Some(&text[..at]);
                }
            }
            _ => {}
        }
    }
    None
}

/// Where the type arguments start that `text` ends with, straight behind a value: `None` where the
/// `>` it ends with is an operator, as in ``x > `c` `` and ``a < b && c >`d` ``.
pub(crate) fn type_args_start(text: &str) -> Option<usize> {
    let seen = last_bytes(text.strip_suffix('>')?, MOST_OF_TYPES);
    let mut opens = vec!['<'];
    let mut chars = seen.char_indices().rev().peekable();
    while let Some((at, c)) = chars.next() {
        match c {
            // A function type's arrow.
            '>' if chars.next_if(|&(_, before)| before == '=').is_some() => {}
            '>' => opens.push('<'),
            ')' => opens.push('('),
            ']' => opens.push('['),
            '}' => opens.push('{'),
            '<' | '(' | '[' | '{' => {
                if opens.pop() != Some(c) {
                    return None;
                }
                if opens.is_empty() {
                    let is_behind_value = ends_value(&seen[..at]);
                    let start = text.len() - ">".len() - seen.len() + at;
                    return (is_behind_value && may_be_types(&seen[at + 1..])).then_some(start);
                }
            }
            _ => {}
        }
    }
    None
}

/// Whether `code`, between a `<` and a `>`, may be types and no operands: names and texts, with only a
/// `,`, a `|` or a `&` between two, and anything a type may hold in its brackets.
fn may_be_types(code: &str) -> bool {
    let mut depth = 0usize;
    // What the outermost list was read up to: past a type, and past what no more of it follows, a line
    // break or its `?`. Of `a < b ? c : d`, there's more.
    let (mut after_type, mut is_whole) = (false, false);
    let mut chars = code.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '=' if chars.next_if_eq(&'>').is_some() => after_type = false,
            '"' | '\'' | '<' | '(' | '[' | '{' if depth == 0 && is_whole => return false,
            '"' | '\'' => {
                if !chars.any(|closing| closing == c) {
                    return false;
                }
                after_type = true;
            }
            '<' | '(' | '[' | '{' => depth += 1,
            '>' | ')' | ']' | '}' => {
                depth = depth.saturating_sub(1);
                after_type = true;
            }
            '`' | '+' | '*' | '/' | '!' | '%' | '@' | '#' => return false,
            _ if depth > 0 => {}
            ',' | '|' | '&' => {
                if c != ',' && chars.peek() == Some(&c) {
                    return false;
                }
                (after_type, is_whole) = (false, false);
            }
            '\n' => is_whole = after_type,
            '?' if after_type => is_whole = true,
            ' ' | '\t' | '\r' | '.' => {}
            _ if is_in_name(c) && !is_whole => after_type = true,
            _ => return false,
        }
    }
    after_type
}

/// The last `most` bytes of `text`, or fewer where a character starts before them.
fn last_bytes(text: &str, most: usize) -> &str {
    let mut from = text.len().saturating_sub(most);
    while !text.is_char_boundary(from) {
        from += 1;
    }
    &text[from..]
}

fn is_in_name(c: char) -> bool {
    c.is_alphanumeric() || matches!(c, '_' | '$')
}
