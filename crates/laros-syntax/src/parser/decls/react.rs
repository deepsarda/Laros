//! A component written as in React: a function, or a lambda in a constant, that gives markup
//! (Language specification → Declarations → The order of parts).
//!
//! ```text
//! export default function Card({ title }) { return <p>@{title}</p> }
//! const Card: React.FC<Props> = ({ title }) => <p>@{title}</p>
//! ```
//!
//! It has one error, which stands for all of it. Its name counts as declared, so a `<Card />` elsewhere is
//! no second one, and what it holds is read once it's written as a component.

use laros_diagnostics::{Message, messages::S179};

use crate::SyntaxKind;
use crate::parser::Parser;
use crate::parser::ahead::{Ahead, CodeTokens};
use crate::parser::decls::script_function::{
    ScriptFunction, bump_to, constant_function_at, declared_at,
};
use crate::parser::decls::value_as_body::at_no_value;
use crate::parser::decls::words_before::words_in_front;
use crate::parser::parts::end_of_brackets;
use crate::parser::stmt;
use crate::parser::tag_starts::TagStarts;

/// A component written as in React, read ahead of the cursor.
#[derive(Debug)]
pub(super) struct ReactComponent {
    function: ScriptFunction,
    /// What to say of it.
    message: Message,
}

/// The component written as in React that starts at the cursor, where an item of a file does: a function
/// whose name has a capital, in a file for components, a page or a layout, or one that holds a tag.
/// `exported` is the name that the file's `export default` has.
pub(super) fn component_at(p: &mut Parser<'_>, exported: Option<&str>) -> Option<ReactComponent> {
    let export = usize::from(p.at(SyntaxKind::KW_EXPORT));
    let default = export == 1 && p.nth_is_contextual_kw(1, "default");
    let word = export + usize::from(default);
    let word = word + words_in_front(p, word);
    let is_named = p.nth(word + 1) == SyntaxKind::NAME
        && p.nth_text(word + 1)
            .starts_with(|c: char| c.is_ascii_uppercase());
    if !is_named {
        return None;
    }
    let function = match p.nth(word) {
        // One with its return type there, before its name, is a function of Laros's, whose name
        // starts with the wrong letter.
        SyntaxKind::KW_FUNCTION => {
            let name = p.nth_range(word + 1);
            declared_at(p, name)?
        }
        SyntaxKind::NAME => constant_function_at(p, word)?,
        _ => return None,
    };
    let is_main = default || exported == Some(&p.text()[function.name]);
    let file = p.file().file_name().to_ascii_lowercase();
    let message = match file.as_str() {
        "page.lr" | "not-found.lr" | "forbidden.lr" if is_main => S179::Page {}.into(),
        "layout.lr" if is_main => S179::Layout {}.into(),
        "page.lr" | "not-found.lr" | "forbidden.lr" | "layout.lr" => S179::Component {}.into(),
        _ if file.ends_with(".component.lr") || holds_a_tag(p, function.body) => {
            S179::Component {}.into()
        }
        _ => return None,
    };
    Some(ReactComponent { function, message })
}

/// The name that `text`, a file's, exports by default in a line of its own: `export default Card`.
pub(super) fn exported_by_default(text: &str) -> Option<&str> {
    let (_, after) = text.split_once("export default ")?;
    let name = after
        .split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
        .next()?;
    Some(name).filter(|name| name.starts_with(|c: char| c.is_ascii_uppercase()))
}

/// Whether a tag stands in the body that starts with `first`.
fn holds_a_tag(p: &mut Parser<'_>, first: Ahead) -> bool {
    let end = end_of_brackets(p, first.start).unwrap_or(first.end);
    let mut code = CodeTokens::within(first.start, end);
    let mut tags = TagStarts::after(SyntaxKind::FAT_ARROW);
    loop {
        let token = code.next(p);
        if tags.starts_with(p, token) {
            return true;
        }
        if token.kind == SyntaxKind::EOF {
            return false;
        }
        tags.pass(token.kind);
    }
}

/// Reads the `component` at the cursor into the error node open around it, with its one error.
pub(super) fn parse_component(p: &mut Parser<'_>, component: ReactComponent) {
    let from = p.checkpoint();
    bump_to(p, component.function.name.start().into());
    super::parse_name_def(p);
    bump_to(p, component.function.body.start);
    if !at_no_value(p) {
        p.skip_construct(); // Its block may start the next line.
        stmt::skip_declaration(p);
    }
    if let Some(whole) = p.span_since(from) {
        p.error_at(component.message, whole);
    }
}
