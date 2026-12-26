//! A component written as a class, as React has them too: `class App extends React.Component<Props>
//! { … }`.
//!
//! Its header has the one error, which writes it as the component it is, in the words that a
//! function's has. What the class holds is skipped with it: a component has no methods and no
//! `this`.

use laros_base::TextRange;
use laros_diagnostics::Arg;

use crate::SyntaxKind;
use crate::lexer::range_usize;
use crate::parser::Parser;
use crate::parser::ahead::{Ahead, code_at};
use crate::parser::decls::UNTOLD;
use crate::parser::decls::params::ParamSite;
use crate::parser::decls::react::props::props_of_class;
use crate::parser::decls::react::{DefaultExport, Header, is_component_name, site_of_file};
use crate::parser::decls::script_function::{after_type_params, bump_to};
use crate::parser::parts::end_of_type;
use crate::parser::stmt;

/// A component written as a class, read ahead of the cursor.
#[derive(Debug)]
pub(crate) struct ReactClass {
    /// What it is in Laros: a component, a page or a layout.
    site: ParamSite,
    /// The lookahead token of the word `class`.
    word: usize,
    /// `None` for one with no name, as an `export default` may have.
    name: Option<TextRange>,
    /// Its type parameters, `<T>`, or nothing.
    types: String,
    /// From its first word to what it extends.
    header: TextRange,
    /// Where the type arguments of React's class start, in bytes: the first is its props' type.
    props: Option<usize>,
    /// The first token of its body.
    body: Ahead,
}

/// The component written as a class that starts at the cursor. `exported` is the file's, where an
/// item of one stands.
pub(crate) fn class_at<'a>(
    p: &mut Parser<'a>,
    exported: Option<&DefaultExport<'a>>,
) -> Option<ReactClass> {
    let export = usize::from(p.at(SyntaxKind::KW_EXPORT));
    let default = export == 1 && p.nth_is_contextual_kw(1, "default");
    let word = export + usize::from(default);
    if !p.nth_is_contextual_kw(word, "class") {
        return None;
    }
    let is_named = is_component_name(p, word + 1);
    if !is_named && !default {
        return None;
    }
    let (name, types, after) = if is_named {
        let name = p.nth_range(word + 1);
        let (types, after) = after_type_params(p, name);
        (Some(name), types.names(), after.start)
    } else {
        (None, String::new(), p.nth_offset(word + 1))
    };
    let extends = code_at(p, after);
    if &p.text()[extends.start..extends.end] != "extends" {
        return None;
    }
    let base = code_at(p, extends.end).start;
    let mut ty = end_of_type(p, base);
    let props = props_of_base(&p.text()[base..ty.last])?;
    while matches!(&p.text()[ty.next.start..ty.next.end], "implements" | ",") {
        let other = code_at(p, ty.next.end).start;
        ty = end_of_type(p, other);
    }
    let start = p.nth_range(0).start();
    let in_file = site_of_file(p).filter(|_| {
        default
            || name.is_some_and(|name| {
                exported.is_some_and(|exported| exported.is_name(p, &p.text()[name]))
            })
    });
    Some(ReactClass {
        site: in_file.unwrap_or(ParamSite::Component),
        word,
        name,
        types,
        header: range_usize(start.into(), ty.last),
        props: props.map(|args| base + args),
        body: ty.next,
    })
}

/// Whether `base`, which a class extends, is React's class of a component. The type arguments that
/// it has start at the byte in the `Some` inside.
fn props_of_base(base: &str) -> Option<Option<usize>> {
    let open = base.find('<');
    let path = base[..open.unwrap_or(base.len())].trim_end();
    let name = path.strip_prefix("React.").unwrap_or(path);
    matches!(name, "Component" | "PureComponent").then(|| open.map(|open| open + "<".len()))
}

/// Reads the `component` at the cursor into the node open around it, an error node: its name is
/// declared there, so what uses it gives nothing more.
pub(crate) fn parse_class(p: &mut Parser<'_>, component: &ReactClass) {
    let props = props_of_class(p, component.props, component.body);
    let header = Header {
        site: component.site,
        name: component.name.map_or(UNTOLD, |name| &p.text()[name]),
        types: &component.types,
    };
    // One with no name is called by its words.
    let called = component.name.unwrap_or_else(|| {
        let word = p.nth_range(component.word).start();
        TextRange::new(word, component.header.end())
    });
    let called: Arg = p.quote(called);
    p.error_at(header.message(called, props), component.header);
    for _ in 0..component.word {
        p.bump();
    }
    if component.name.is_some() {
        stmt::bump_through_name(p);
    }
    bump_to(p, component.body.start);
    // Its block may start the next line.
    if component.body.kind == SyntaxKind::L_BRACE {
        p.skip_construct();
    }
    stmt::skip_declaration(p);
}
