//! A cookie and the session are written as JSON, and a tag's parameters as texts, so their types have to have such a
//! form: "Each parameter is a type with a text form, and any other type is a compile error", "the type is what the
//! cookie holds, and it must be a type that can travel" (Language specification → Declarations → Other declarations,
//! rules 1 to 3).

use laros_diagnostics::Message;
use laros_diagnostics::messages::T042;

use crate::{RenderedDiag, file_diags_rendered, make_db};

const FILE: &str = "shop.server.lr";

/// Types with both forms, with one of them, and with none.
const TYPES: &str = "\
newtype CartId(string)
record Place { string city; PlainDate since; Bytes seal }
record SignIn { string name; Password password }
record Watch { Place at; () => void stop }
union Show = All | Open
union Shape = Circle(number radius) | Dot
";

/// Checks wrong declarations, with an error at each `«…»`, and beside each the correct one that looks most like it.
pub(crate) fn assert_errors(rows: &[(&str, Vec<Message>, &str)]) {
    for (mistake, says, right) in rows {
        let source = format!("{TYPES}{mistake}\n").replace(['«', '»'], "");
        // Each place, and how often its text stands in front of it.
        let mut places = Vec::new();
        for (at, _) in mistake.match_indices('«') {
            let (place, _) = mistake[at + '«'.len_utf8()..]
                .split_once('»')
                .expect("a `»`");
            let before = format!("{TYPES}{}", &mistake[..at]);
            places.push((place, before.matches(place).count()));
        }
        assert_eq!(
            places.len(),
            says.len(),
            "a place for each error: {mistake}"
        );
        let db = make_db(&[(FILE, &source)]);
        let expected = says.iter().zip(places).map(|(says, (place, nth))| {
            RenderedDiag::expected(says.clone(), FILE, &source, place, nth)
        });
        let expected: Vec<RenderedDiag> = expected.collect();
        assert_eq!(file_diags_rendered(&db, FILE), expected, "{mistake}");

        let source = format!("{TYPES}{right}\n");
        let db = make_db(&[(FILE, &source)]);
        assert_eq!(file_diags_rendered(&db, FILE), vec![], "{right}");
    }
}

#[test]
fn a_cookie_holds_only_what_has_a_json_form() {
    let whole = |what: &str| -> Message {
        let verb = "kept in a cookie";
        T042::Json { what, verb }.into()
    };
    let in_a_field = |ty: &str, field: &str, inner: &str| -> Message {
        let verb = "kept in a cookie";
        T042::JsonField {
            ty,
            verb,
            field,
            inner,
        }
        .into()
    };
    assert_errors(&[
        (
            "@maxAge(30d)\ncookie «Password» pin",
            vec![whole("`Password`")],
            "@maxAge(30d)\ncookie CartId cartId",
        ),
        (
            "@maxAge(30d)\ncookie «Regex» pattern",
            vec![whole("`Regex`")],
            "@maxAge(30d)\ncookie Shape shape",
        ),
        (
            "@maxAge(30d)\ncookie «List<Upload>» files",
            vec![whole("`List<Upload>`")],
            "@maxAge(30d)\ncookie List<CartId> carts",
        ),
        (
            "@maxAge(30d)\ncookie «SignIn» signIn",
            vec![in_a_field("SignIn", "password", "`Password`")],
            "@maxAge(30d)\ncookie Place place",
        ),
    ]);
}

#[test]
fn the_session_holds_only_what_has_a_json_form() {
    let in_a_field = |ty: &str, field: &str, inner: &str| -> Message {
        let verb = "kept in the session";
        T042::JsonField {
            ty,
            verb,
            field,
            inner,
        }
        .into()
    };
    assert_errors(&[
        (
            "@maxAge(30d)\nsession «SignIn»",
            vec![in_a_field("SignIn", "password", "`Password`")],
            "@maxAge(30d)\nsession Place",
        ),
        (
            "@maxAge(30d)\nsession «Watch»",
            vec![in_a_field("Watch", "stop", "a function")],
            "@maxAge(30d)\nsession Place",
        ),
    ]);
}

#[test]
fn a_tags_parameter_is_one_text() {
    let place = "a tag's parameter";
    let text = |what: &str| -> Message { T042::Text { what, place }.into() };
    assert_errors(&[
        (
            "tag Places(«Place» at)",
            vec![text("`Place`")],
            "tag Places(CartId id)",
        ),
        (
            "tag Shapes(«Shape» shape)",
            vec![text("`Shape`")],
            "tag Shapes(Show show)",
        ),
        // A `url` field takes several, and a tag has one name.
        (
            "tag Names(«List<string>» names)",
            vec![text("`List<string>`")],
            "tag Names(string? name)",
        ),
        (
            "tag Prices(«Money<Inr>» price)",
            vec![T042::Amount { place }.into()],
            "tag Prices(Currency currency)",
        ),
        (
            "tag Pages(CartId id, «Json» filter, PlainDate day, «Bytes» seal)",
            vec![text("`Json`"), text("`Bytes`")],
            "tag Pages(CartId id, number page, PlainDate day, Link from)",
        ),
    ]);
}
