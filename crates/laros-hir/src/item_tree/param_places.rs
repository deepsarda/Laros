//! What stands at each place of a parameter list. Arguments go to parameters by place, so one lost
//! to an error is counted wherever a list is read: the item tree, both bodies, a lambda and a
//! union's case all read theirs here.

use laros_base::Name;
use laros_syntax::ast::{self, AstNode};
use laros_syntax::{SyntaxKind, SyntaxNode};

use super::refused_names;

/// What stands at one place of a parameter list.
#[derive(Debug)]
pub(crate) enum ParamPlace {
    Written(ast::Param),
    /// A parameter lost to an error, with the names it takes apart: the `id` of `{ id }`. A
    /// `...rest` has its one, and any other error none.
    Lost(Vec<Name>),
}

impl ParamPlace {
    /// The parameter, or `None` for a lost one.
    pub(crate) const fn written(&self) -> Option<&ast::Param> {
        match self {
            Self::Written(param) => Some(param),
            Self::Lost(_) => None,
        }
    }
}

/// What stands at each place of `list`, in written order. A `,` too many, as in `(, number n)`, has
/// its error and no place, and so has a `self`, which no call gives. What's left over after a
/// parameter is part of its place. A
/// declaration with no list has no places.
pub(crate) fn param_places(list: Option<&ast::ParamList>) -> Vec<ParamPlace> {
    let mut places = Vec::new();
    // What the error nodes since the last `,` take apart, if any stands there and no parameter
    // does.
    let mut lost: Option<Vec<Name>> = None;
    let mut has_param = false;
    for element in list
        .iter()
        .flat_map(|list| list.syntax().children_with_tokens())
    {
        if element.kind() == SyntaxKind::COMMA {
            places.extend(lost.take().map(ParamPlace::Lost));
            has_param = false;
        } else if let Some(node) = element.into_node() {
            if node.kind() == SyntaxKind::ERROR {
                if !has_param && !is_no_place(&node) {
                    lost.get_or_insert_default().extend(refused_names(&node));
                }
            } else if let Some(param) = ast::Param::cast(node) {
                places.push(ParamPlace::Written(param));
                (lost, has_param) = (None, true);
            }
        }
    }
    places.extend(lost.map(ParamPlace::Lost));
    places
}

/// Whether `error` stands for no parameter: it holds a `self`, or nothing but `,`s.
fn is_no_place(error: &SyntaxNode) -> bool {
    let kinds = || error.children_with_tokens().map(|element| element.kind());
    kinds().any(|kind| kind == SyntaxKind::KW_SELF)
        || kinds().all(|kind| kind == SyntaxKind::COMMA || kind.is_trivia())
}
