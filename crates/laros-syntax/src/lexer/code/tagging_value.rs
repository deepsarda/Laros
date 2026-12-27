//! What tags a string in backticks. JavaScript takes any value there, as in ``styled.button`…` `` and
//! ``styled(Link)`…` ``, TypeScript one with type arguments too, as in ``styled.h1<Props>`…` ``, and
//! Laros a single name (Language specification → Lexical structure → Literals → Tagged strings). Behind any
//! other value, a call is meant: `styled.button("…")`.

use crate::lexer::is_in_name;

/// How long type arguments before a string may be, in bytes. The type in them may have several lines.
const MOST_OF_TYPES: usize = 1_000;

/// Whether `text` ends with a value that tags no string in Laros: a member, a call, an index, or a value with
/// type arguments.
pub(super) fn ends_untagged_value(text: &str) -> bool {
    let before_name = text.trim_end_matches(is_in_js_name);
    let is_member = before_name.len() < text.len() && before_name.ends_with('.');
    is_member || text.ends_with([')', ']']) || type_args_start(text).is_some()
}

/// What stands before the name or the member that `text` ends with, as in `sql` and `styled.button`: straight
/// after one, a string is tagged.
pub(super) fn before_named_value(text: &str) -> Option<&str> {
    let name = &text[text.trim_end_matches(is_in_js_name).len()..];
    let is_name = name.starts_with(|c: char| !c.is_ascii_digit());
    is_name.then(|| text.trim_end_matches(|c| is_in_js_name(c) || c == '.'))
}

/// Where the type arguments start that `text` ends with, straight behind a value: `None` where the
/// `>` it ends with is an operator, as in ``x > `c` `` and ``a < b && c >`d` ``.
pub(crate) fn type_args_start(text: &str) -> Option<usize> {
    let types = text.strip_suffix('>')?;
    let mut depth = 1usize;
    let mut chars = types.char_indices().rev().peekable();
    while let Some((at, c)) = chars.next() {
        match c {
            // A function type's arrow.
            '>' if chars.next_if(|&(_, before)| before == '=').is_some() => {}
            '>' => depth += 1,
            '<' => depth -= 1,
            _ if is_in_js_name(c) || " \t\r\n.,:;|?'\"()[]{}".contains(c) => {}
            _ => return None,
        }
        if depth == 0 {
            return types[..at].ends_with(is_in_js_name).then_some(at);
        }
        if types.len() - at > MOST_OF_TYPES {
            return None;
        }
    }
    None
}

/// Whether a name of JavaScript's can hold `c`: a `$` too.
pub(super) fn is_in_js_name(c: char) -> bool {
    is_in_name(c) || c == '$'
}
