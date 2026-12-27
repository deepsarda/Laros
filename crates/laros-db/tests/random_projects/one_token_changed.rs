//! "Making a body … settles everything the tree alone decides, so no later stage reads syntax again"
//! (Compiler → 10. The front end → Bodies). So two programs that mean different things never have the
//! same HIR: a stage that reads it would check the one as the other, and an edit from the one to the
//! other would rebuild nothing.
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
use laros_hir::{Body, ItemTree};
use laros_syntax::ast::{self, AstNode};
use laros_syntax::{SyntaxKind, SyntaxToken, parse_file};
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
];

/// A token of an app.
struct Place {
    path: FilePath,
    text: Arc<str>,
    token: TextRange,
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
        let Place { path, text, token } = rng.pick(places);
        let [start, end] = [token.start(), token.end()].map(usize::from);
        let (before, was, after) = (&text[..start], &text[start..end], &text[end..]);
        let others = others(was);
        let is = rng.pick(&others);
        if clean_database(path, &[before, is, after].concat()).is_some() {
            return Input::one(path.as_str(), format!("{before}⟦{was}→{is}⟧{after}"));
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
    if one != other {
        return Ok(vec!["two programs"]);
    }
    let how = if is.is_empty() { "left out" } else { "changed" };
    let parent = token.parent().expect("a token is in a node");
    Err(Failure::new(
        "programs that mean different things have different HIRs",
        format!(
            "a {:?} of a {:?} is {how}, and the HIR stays",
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
