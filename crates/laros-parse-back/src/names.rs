//! The names of HTML and SVG elements (Language specification → Markup → Tags, rule 1). They
//! only tell which of the two an element is meant to be, never where one may stand.

use laros_hir::{is_html_element, is_svg_element};

/// Which of the two lists an element's name is on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NameClass {
    Html,
    Svg,
    /// On both, like `<a>` and `<title>`, or on neither. What it becomes depends on what's around
    /// it, so the check takes it as the parser reads it. A name on neither has its error already.
    Either,
}

impl NameClass {
    pub(crate) fn of(name: &str) -> Self {
        // The name of an element that a script defines holds a `-`, and only HTML has those.
        let is_html = is_html_element(name) || name.contains('-');
        match (is_html, is_svg_element(name)) {
            (true, false) => Self::Html,
            (false, true) => Self::Svg,
            (true, true) | (false, false) => Self::Either,
        }
    }
}
