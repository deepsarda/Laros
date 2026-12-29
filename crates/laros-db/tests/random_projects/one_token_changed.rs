//! "Making a body … settles everything the tree alone decides, so no later stage reads syntax again"
//! (Compiler → 10. The front end → Bodies). So two programs that mean different things never have the
//! same HIR: a stage that reads it would check the one as the other, and an edit from the one to the
//! other would rebuild nothing. Outside of bodies, one place holds each token, and a change has to show in
//! that one: a type that a signature writes in the declaration's signature body, "every type a signature
//! writes", and anything else in the item tree, "every declaration, the names in its signature, its
//! attributes' names" (Compiler → 19. The tools built on the compiler → The formatter).
//!
//! Here the two are a file of the example apps (`correct_programs/apps`) and the same file with one
//! token left out, or written as another, where that makes no syntax error. What a change of one token
//! can't show, like which of two values belongs to which setting, has its pairs in
//! `firewall_tests/programs_that_differ.rs`.
//!
//! An input is one text that holds both: `number ⟦count→countq⟧ = 1`. So a failure shows what was
//! changed, and minimizing it takes the same lines out of both programs.

use std::collections::BTreeMap;
use std::fs;
use std::iter::successors;
use std::path::Path;
use std::sync::{Arc, LazyLock};

use laros_base::{FilePath, TextRange, TextSize};
use laros_db::{ItemId, LarosDb, body, file_items, signature_body, style_css};
use laros_hir::{Body, ItemTree, SignatureTypes, TypeRef, TypeRefId};
use laros_syntax::ast::{self, AstNode};
use laros_syntax::{SyntaxKind, SyntaxNode, SyntaxToken, parse_file};
use laros_test_support::files_below;
use laros_test_support::fuzz::{Exercised, Failure, Fuzz, Input, Rng};

use crate::pipeline::is_clean;

/// Cases per run, sized for a few seconds in a debug build. `LAROS_FUZZ_CASES` overrides it.
const CASES: usize = 1_000;

/// Words and signs that stand in the same places. Each is written as the other one of its first pair.
const SWAPPED: &[(&str, &str)] = &[
    ("+", "-"),
    ("*", "/"),
    ("%", "*"),
    ("+=", "-="),
    ("*=", "/="),
    ("<", ">"),
    ("<=", ">="),
    ("==", "!="),
    ("&&", "||"),
    ("??", "||"),
    (".", "?."),
    ("true", "false"),
    ("number", "string"),
    ("boolean", "string"),
    ("mut", "derived"),
    ("server", "local"),
    ("export", "expose"),
    ("page", "component"),
    ("break", "continue"),
    ("return", "raise"),
    // Names of attributes. A name that no attribute has is an error, so each is written as another one.
    ("reads", "writes"),
    ("public", "trace"),
    ("length", "named"),
    ("status", "named"),
    ("owner", "named"),
    ("masked", "named"),
];

/// A token of an app.
struct Place {
    path: FilePath,
    text: Arc<str>,
    token: TextRange,
    held_in: HeldIn,
}

impl Place {
    /// What the token is.
    fn was(&self) -> &str {
        &self.text[self.token]
    }

    /// An input: the file, and the same with `is` in place of the token, where that's no syntax error.
    fn changed_to(&self, is: &str) -> Option<Input> {
        let [start, end] = [self.token.start(), self.token.end()].map(usize::from);
        let (before, was, after) = (&self.text[..start], self.was(), &self.text[end..]);
        clean_database(&self.path, &[before, is, after].concat())?;
        let both = format!("{before}⟦{was}→{is}⟧{after}");
        Some(Input::one(self.path.as_str(), both))
    }
}

/// Every token of the apps that means something, by its kind and those of the three nodes around it.
/// One of these is drawn first, so what's rare in the apps is changed as often as what's everywhere.
static PLACES: LazyLock<Vec<Vec<Place>>> = LazyLock::new(|| {
    let apps = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/correct_programs/apps");
    let mut places: BTreeMap<Vec<SyntaxKind>, Vec<Place>> = BTreeMap::new();
    for (path, file) in files_below(&apps) {
        if !path.ends_with(".lr") {
            continue;
        }
        // The app's folder is its project's root.
        let (_, path) = path.split_once('/').expect("a file of an app");
        let path = FilePath::new(path).expect("a path");
        let text: Arc<str> = fs::read_to_string(file).expect("a text in UTF-8").into();
        let root = parse_file(&path, &text).syntax();
        let tokens = root
            .descendants_with_tokens()
            .filter_map(|it| it.into_token());
        for token in tokens.filter(means_something) {
            let around = token.parent_ancestors().take(3).map(|node| node.kind());
            let kinds = [token.kind()].into_iter().chain(around).collect();
            places.entry(kinds).or_default().push(Place {
                path: path.clone(),
                text: text.clone(),
                token: token.text_range(),
                held_in: held_in(&token),
            });
        }
    }
    places.into_values().collect()
});

/// Whether the program is another one without `token`, or with another in its place. Each exception but
/// the commas and brackets has its pair in `firewall_tests/programs_that_differ.rs`.
fn means_something(token: &SyntaxToken) -> bool {
    let kind = token.kind();
    let only_separates_or_groups = matches!(
        kind,
        SyntaxKind::COMMA | SyntaxKind::SEMI | SyntaxKind::L_PAREN | SyntaxKind::R_PAREN
    );
    let beside = [token.prev_token(), token.next_token()];
    let mut beside = beside.iter().flatten();
    // The space between two lines of markup, and around a comment.
    let is_space = kind == SyntaxKind::MARKUP_TEXT
        && token.text().trim().is_empty()
        && (token.text().contains('\n') || beside.any(|it| it.kind() == SyntaxKind::COMMENT));
    // One may stand before a union's first member too.
    let mut before = successors(token.prev_sibling_or_token(), |it| {
        it.prev_sibling_or_token()
    });
    let is_first_bar =
        kind == SyntaxKind::PIPE && !before.any(|it| it.kind() == SyntaxKind::UNION_MEMBER);
    !(kind.is_trivia()
        || only_separates_or_groups
        || is_space
        || is_first_bar
        || names_a_part_of_a_functions_type(token))
}

/// Whether `token` is in the name or the default of a parameter of a parameter, as in
/// `void save(string title = "x")`. Only the types there mean something.
fn names_a_part_of_a_functions_type(token: &SyntaxToken) -> bool {
    let around: Vec<SyntaxKind> = token.parent_ancestors().map(|node| node.kind()).collect();
    around.windows(4).any(|kinds| match *kinds {
        [
            part,
            SyntaxKind::PARAM,
            SyntaxKind::PARAM_LIST,
            SyntaxKind::PARAM,
        ] => part == SyntaxKind::NAME_DEF || ast::Expr::can_cast(part),
        _ => false,
    })
}

/// What `was` is written as instead: nothing, another word, sign or number, and an attribute's name
/// without its `on:`, `class:` or `style:`.
fn others(was: &str) -> Vec<String> {
    let swapped = SWAPPED.iter().find_map(|&(a, b)| match was {
        _ if was == a => Some(b.to_owned()),
        _ if was == b => Some(a.to_owned()),
        _ => None,
    });
    let longer = || match was.chars().last()? {
        last if last.is_ascii_digit() => Some(format!("{was}1")),
        last if last.is_alphanumeric() => Some(format!("{was}q")),
        _ => None,
    };
    let plain = was.split_once(':').map(|(_, name)| name.to_owned());
    let others = [Some(String::new()), swapped.or_else(longer), plain];
    others.into_iter().flatten().collect()
}

/// A file of an app with one token changed. Most changes are a syntax error, so they're drawn until one
/// isn't.
fn one_token_changed(rng: &mut Rng) -> Input {
    loop {
        let places = rng.pick(&PLACES);
        let place = rng.pick(places);
        let others = others(place.was());
        let is = rng.pick(&others);
        if let Some(input) = place.changed_to(is) {
            return input;
        }
    }
}

/// A database with a file that has no syntax error.
fn clean_database(path: &FilePath, text: &str) -> Option<LarosDb> {
    let mut db = LarosDb::new();
    db.set_file(path.clone(), text);
    is_clean(&db, path).then_some(db)
}

/// What later stages read of a file, and never its text: its item tree, and each declaration's two
/// bodies and CSS.
type Hir = (Arc<ItemTree>, Vec<([Arc<Body>; 2], Option<String>)>);

/// The HIR of a file that has no syntax error.
fn hir(path: &FilePath, text: &str) -> Option<Hir> {
    let db = clean_database(path, text)?;
    let items = file_items(&db, db.laros_file(path)?);
    let of_an_item = items.all_items().map(|item| {
        let item = ItemId::new(&db, item.key.clone());
        // Without its map to the file's text, which moves with every change.
        let css = style_css(&db, item).map(|style| style.css.to_string());
        ([signature_body(&db, item), body(&db, item)], css)
    });
    let of_items = of_an_item.collect();
    Some((items, of_items))
}

/// What holds a token, and so has to be another one when it's changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum HeldIn {
    /// A value, a block or the arguments of an attribute: one of the declaration's two bodies.
    ABody,
    /// A type that a signature writes, or one of its clauses: the declaration's signature body.
    TheSignatureBody,
    /// Everything else, and with it the strings that are a name or a path.
    TheItemTree,
}

fn held_in(token: &SyntaxToken) -> HeldIn {
    let is_in = |is: fn(&SyntaxNode) -> bool| token.parent_ancestors().any(|node| is(&node));
    if is_in(is_code) {
        HeldIn::ABody
    } else if is_in(|node| ast::Type::can_cast(node.kind()) || node.kind() == SyntaxKind::CLAUSE) {
        HeldIn::TheSignatureBody
    } else {
        HeldIn::TheItemTree
    }
}

fn is_code(node: &SyntaxNode) -> bool {
    let is_a_name_or_a_path = node.kind() == SyntaxKind::STRING_EXPR
        && node.parent().is_some_and(|around| {
            matches!(
                around.kind(),
                SyntaxKind::COLLECTION_DECL
                    | SyntaxKind::CONFIG_KEY
                    | SyntaxKind::IMPORT_DECL
                    | SyntaxKind::TEST_DECL
                    | SyntaxKind::TOKEN_ENTRY
            )
        });
    matches!(node.kind(), SyntaxKind::BLOCK | SyntaxKind::ATTR_ARG_LIST)
        || (ast::Expr::can_cast(node.kind()) && !is_a_name_or_a_path)
}

/// The types that a signature writes: where its body holds each, and what each one says. A type that's in the
/// body and held nowhere isn't among them, since no later stage would find it.
fn written_types(body: &Body) -> (SignatureTypes, Vec<String>) {
    let types = body.signature_types.clone();
    let texts = types.roots().map(|ty| text_of(body, ty)).collect();
    (types, texts)
}

fn text_of(body: &Body, ty: TypeRefId) -> String {
    let texts = |types: &[TypeRefId]| -> String {
        let texts = types.iter().map(|&ty| text_of(body, ty));
        texts.collect::<Vec<_>>().join(", ")
    };
    match &body.types[ty] {
        TypeRef::Named { path, args } => format!("{path:?}<{}>", texts(args)),
        TypeRef::Nullable(inner) => format!("{}?", text_of(body, *inner)),
        TypeRef::Function { params, ret } => {
            format!("({}) => {}", texts(params), text_of(body, *ret))
        }
        TypeRef::Missing => "nothing".to_owned(),
    }
}

/// The text before the changed token, what it was, what it is, and the text after it.
fn read_back(both: &str) -> Option<[&str; 4]> {
    let (before, rest) = both.split_once('⟦')?;
    let (was, rest) = rest.split_once('→')?;
    let (is, after) = rest.split_once('⟧')?;
    Some([before, was, is, after])
}

/// Exercises nothing on a part of a failing input that has no two correct programs any more, or has
/// something else where the token was.
fn check_it_differs(input: &Input) -> Result<Exercised, Failure> {
    let (path, both) = &input.files[0];
    let path = FilePath::new(path).expect("a path");
    let Some([before, was, is, after]) = read_back(both) else {
        return Ok(vec![]);
    };
    let texts = [was, is].map(|token| [before, token, after].concat());
    let start = TextSize::try_from(before.len()).expect("a short text");
    let root = parse_file(&path, &texts[0]).syntax();
    let there = root.covering_element(TextRange::at(start, TextSize::of(was)));
    let token = there.into_token().filter(|token| token.text() == was);
    let Some(token) = token.filter(means_something) else {
        return Ok(vec![]);
    };
    let [Some(one), Some(other)] = texts.map(|text| hir(&path, &text)) else {
        return Ok(vec![]);
    };
    let signatures = |(_, bodies): &Hir| -> Vec<_> {
        let signatures = bodies.iter();
        signatures
            .map(|([signature, _], _)| written_types(signature))
            .collect()
    };
    let (stays, what) = match held_in(&token) {
        HeldIn::ABody => (one == other, "HIR"),
        HeldIn::TheSignatureBody => (signatures(&one) == signatures(&other), "signature body"),
        HeldIn::TheItemTree => (one.0 == other.0, "item tree"),
    };
    if !stays {
        return Ok(vec!["two programs"]);
    }
    let how = if is.is_empty() { "left out" } else { "changed" };
    let parent = token.parent().expect("a token is in a node");
    Err(Failure::new(
        "programs that mean different things have different HIRs",
        format!(
            "a {:?} of a {:?} is {how}, and the {what} stays",
            token.kind(),
            parent.kind()
        ),
        format!("{was:?} is {is:?}"),
    ))
}

#[test]
fn a_file_of_an_app_with_one_token_left_out_or_changed_has_another_hir() {
    let summary = Fuzz::new("one token changed", CASES).run(one_token_changed, check_it_differs);
    summary.assert_share("two programs", 1);
}

/// The random cases above draw only some of the kinds of place, so here every kind that isn't in a body has
/// its turn: a type shows in the signature body, and anything else in the item tree.
#[test]
fn each_kind_of_token_outside_of_bodies_shows_in_the_item_tree_or_as_a_written_type() {
    /// How many tokens of each kind are changed. Not every one can be without a syntax error.
    const OF_EACH: usize = 3;
    let outside_of_bodies = |place: &&Place| place.held_in != HeldIn::ABody;
    let places = PLACES
        .iter()
        .flat_map(|places| places.iter().filter(outside_of_bodies).take(OF_EACH));
    let mut changes = 0;
    let mut wrong = Vec::new();
    for place in places {
        let others = others(place.was());
        for input in others.iter().filter_map(|is| place.changed_to(is)) {
            match check_it_differs(&input) {
                Ok(exercised) => changes += exercised.len(),
                Err(failure) => wrong.push(format!("{}: {}", failure.signature, failure.detail)),
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    assert!(changes >= 200, "only {changes} changes");
}
