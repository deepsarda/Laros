//! The lambdas that a handler and a call take, `on:click=@{() => { open = true }}`, hold statements. Without
//! the arrow the braces are a map's (`S197`), which the examples in `programs/mistakes` hold.

use laros_syntax::SyntaxKind;

use crate::{Entry, check};

#[test]
fn a_lambda_with_the_same_braces_has_no_error() {
    let input = concat!(
        "<button on:click=@{() => { open = true }}>x</button>\n",
        "<button on:click=@{() => { save() }}>x</button>\n",
        "<button on:click=@{() => open = true}>x</button>\n",
        "<button on:click=@{() => { open = true; n += 2 }}>x</button>\n",
        "<p>@{list.each((Todo t) => { t.done = true })}</p>\n",
    );
    let checked = check(Entry::Content, input);
    assert_eq!(checked.diags, []);
    assert_eq!(checked.count(SyntaxKind::LAMBDA_EXPR), 5);
    assert_eq!(checked.count(SyntaxKind::ASSIGN_STMT), 5);
    assert_eq!(checked.count(SyntaxKind::MAP_EXPR), 0);
}
