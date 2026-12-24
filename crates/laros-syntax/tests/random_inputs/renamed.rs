//! Every contextual keyword is an ordinary name wherever it isn't a keyword (Language
//! specification → Lexical structure → Keywords → Contextual keywords), so a well-formed text
//! keeps its tree when each ordinary name in it is replaced by one of those words.
//! `keywords_as_names` tries every word in the forms and places it lists; this tries them in
//! whatever combination the generator writes.

use laros_syntax::{SyntaxKind, SyntaxNode, SyntaxToken};
use laros_test_support::fuzz::generate::{CONTEXTUAL_WORDS, TEST_WORDS};
use laros_test_support::fuzz::{Exercised, Failure, Fuzz, Input, Rng};

use crate::invariants::{ENTRIES, entry_named, file, parse};
use crate::tree_shape::{clean_shape, shape_if_clean};
use crate::well_formed::well_formed;
use crate::wrong_parts::is_type;

/// Cases per run, sized for a few seconds in a debug build. `LAROS_FUZZ_CASES` overrides it.
const CASES: usize = 500;

/// What stands between an input's entry and the number that picks its names' new words.
const PICK: char = '#';

/// A well-formed text, labeled with its entry and the pick of its names' new words.
fn to_rename(rng: &mut Rng) -> Input {
    let mut input = well_formed(rng);
    for (entry, _) in &mut input.files {
        entry.push(PICK);
        entry.push_str(&rng.below(CONTEXTUAL_WORDS.len()).to_string());
    }
    input
}

/// Renaming every ordinary name to a contextual keyword gives no error and the same tree.
fn check_renamed(input: &Input) -> Result<Exercised, Failure> {
    let mut exercised = Vec::new();
    for (label, text) in &input.files {
        let (entry, pick) = label.split_once(PICK).expect("an entry and a pick");
        let parsed = parse(entry, &file(), text);
        // An error here is `well_formed`'s to report.
        let Ok(before) = shape_if_clean(&parsed) else {
            continue;
        };
        exercised.push(entry_named(entry));
        let pick = pick.parse().expect("the pick is a number");
        let renamed = with_names_renamed(entry, &parsed.syntax(), pick);
        let problem = match clean_shape(entry, &renamed) {
            Ok(after) if after == before => continue,
            Ok(_) => "no error, but another tree".to_owned(),
            Err(error) => error,
        };
        return Err(Failure::new(
            "a contextual keyword is an ordinary name where it's no keyword",
            crate::well_formed::with_no_quotes(&problem),
            format!("{problem}\n      once renamed: {renamed:?}"),
        ));
    }
    Ok(exercised)
}

/// The text of `root`, read through `entry`, with the name of each value and function replaced by a contextual keyword, one name by
/// the same word everywhere. `pick` moves every name to another word.
fn with_names_renamed(entry: &str, root: &SyntaxNode, pick: usize) -> String {
    let words = ordinary_words(entry, root);
    let mut renamed = String::new();
    for token in root
        .descendants_with_tokens()
        .filter_map(|element| element.into_token())
    {
        if is_ordinary_name(&token) {
            renamed.push_str(words[(number_of(token.text()) + pick) % words.len()]);
        } else {
            renamed.push_str(token.text());
        }
    }
    renamed
}

/// Whether `token` is the name of a value or a function, and no contextual keyword: a word that is
/// one may be a keyword where it stands. A type's name starts with a capital letter, which no
/// contextual keyword does.
fn is_ordinary_name(token: &SyntaxToken) -> bool {
    let text = token.text();
    let names_a_value = matches!(
        token.kind(),
        SyntaxKind::NAME | SyntaxKind::TAGGED_STRING_NAME
    ) && text.starts_with(|first: char| first == '_' || first.is_lowercase());
    names_a_value && !CONTEXTUAL_WORDS.contains(&text)
}

/// The words that are an ordinary name wherever the text of `root`, read through `entry`, has one.
fn ordinary_words(entry: &str, root: &SyntaxNode) -> Vec<&'static str> {
    let holds = |kind| root.descendants().any(|node| node.kind() == kind);
    let mut words = CONTEXTUAL_WORDS.to_vec();
    // `assert`, `mock` and `provide` start a statement anywhere inside a test (Statements →
    // Statements in a test).
    if holds(SyntaxKind::TEST_DECL) {
        words.retain(|word| !TEST_WORDS.contains(word));
    }
    // `env` before a `{` in the config is the block of the environment's variables, where another
    // name is a block of settings (Declarations → Other declarations).
    if entry == "config" || holds(SyntaxKind::CONFIG_DECL) {
        words.retain(|word| *word != "env");
    }
    // Left out until the parser takes it: a module named `as` inside the `< >` of a `for`'s type,
    // as in `for (List<as.Item> x of y)`, is refused.
    let is_a_for = |kind| matches!(kind, SyntaxKind::FOR_STMT | SyntaxKind::MARKUP_FOR);
    let has_arguments = |node: SyntaxNode| {
        let mut inside = node.descendants();
        is_type(node.kind()) && inside.any(|it| it.kind() == SyntaxKind::TYPE_ARG_LIST)
    };
    let mut loops = root.descendants().filter(|node| is_a_for(node.kind()));
    if loops.any(|node| node.children().any(has_arguments)) {
        words.retain(|word| *word != "as");
    }
    words
}

/// A number for `name`, the same in any text, so leaving out a part of a text keeps every word
/// in what's left.
fn number_of(name: &str) -> usize {
    name.bytes()
        .fold(0, |sum, byte| (sum * 31 + usize::from(byte)) % 65_521)
}

#[test]
fn a_well_formed_text_keeps_its_tree_when_its_names_become_contextual_keywords() {
    let summary =
        Fuzz::new("names renamed to contextual keywords", CASES).run(to_rename, check_renamed);
    for entry in ENTRIES {
        summary.assert_share(entry, 20);
    }
}

/// The renaming itself: every value's and function's name changes, a name to one word everywhere,
/// and nothing else does. Inside a test no name becomes `assert`, `mock` or `provide`.
#[test]
fn renaming_changes_the_name_of_every_value_and_nothing_else() {
    let text = "import { a } from \"a\"\n\nTodo b = a(b: 1)?.x + sql\"b ${cleanup}\" <!-- a -->\n";
    let renamed = "import { as } from \"a\"\n\nTodo assert = as(assert: 1)?.newtype + public\"b ${cleanup}\" <!-- a -->\n";
    let root = parse("file", &file(), text).syntax();
    assert_eq!(with_names_renamed("file", &root, 0), renamed);
    let input = Input::one("file#0", text);
    assert_eq!(check_renamed(&input), Ok(vec!["file"]));
}
