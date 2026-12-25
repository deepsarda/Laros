//! "In `app.config.lr` everything but imports and tests stands in its one `config` block. Anything else at
//! the top gets one error, once for the file, whatever it is" (Language specification → Modules → File
//! kinds). So a declaration there is `S190`, never one that names the file it goes to (`F057`), also behind
//! an attribute, a word or a comment. In `tokens.lr` a whole declaration has its `F057` all the same.

use laros_base::ItemKind;
use laros_diagnostics::Code;
use laros_hir::FileKind;

use super::errors::{a_second_block, not_taken, outside_the_block};
use super::{File, TYPES_FILE};
use crate::{assert_errors, assert_errors_and_misnamed, assert_no_errors, error};

const CONFIG: &str = "app.config.lr";
const TOKENS: &str = "tokens.lr";

/// A variable of the environment is the likely one: it goes in `env { … }`, inside the block.
#[test]
fn what_stands_behind_an_attribute_beside_the_config_block_is_the_one_error() {
    for outside in [
        "«@»masked string stripeKey\n",
        "«@»masked string stripeKey = \"a\"\n",
        "«@»masked\n\nstring stripeKey\n",
        "<!-- The key. -->\n«@»masked string stripeKey\n",
        "«@»masked string stripeKey\n@masked string mailKey\nstring region\n",
        "«@»public\nfunction number twice(number n) { return n + n }\n",
        "«@»public\nexpose function number twice(number n) { return n + n }\n",
        "«@»reads @public\nexport function number twice(number n) { return n + n }\n",
        "«@»maxAge(365d)\ncookie string currency\nport: 3000\n",
        "«port»: 3000\n@maxAge(365d)\ncookie string currency\n",
        "«@»shared\npage Home() { <h1>Home</h1> }\n",
        "«export» default { port: 3000 }\n@shared\npage Home() { <h1>Home</h1> }\n",
    ] {
        for text in [
            format!("{outside}config {{ }}\n"),
            format!("config {{ }}\n{outside}"),
        ] {
            println!("{text}");
            assert_errors(&[(CONFIG, &text)], &[outside_the_block(FileKind::Config)]);
        }
    }
}

/// "A name that such a line declares is no second error where the block uses it."
#[test]
fn a_name_that_stands_beside_the_block_behind_an_attribute_is_known_in_it() {
    assert_errors(
        &[(
            CONFIG,
            "«@»masked string host = \"https://a.example\"\nconfig { publicUrl: host }\n",
        )],
        &[outside_the_block(FileKind::Config)],
    );
}

#[test]
fn a_second_block_behind_an_attribute_is_a_second_block() {
    for (path, kind, block) in [
        (CONFIG, FileKind::Config, "config { }"),
        (TOKENS, FileKind::Tokens, "tokens { }"),
    ] {
        let text = format!("{block}\n«@»allow(unusedSelector, \"a reason\")\n{block}\n");
        println!("{path}:\n{text}");
        assert_errors(&[(path, &text)], &[a_second_block(kind)]);
    }
}

/// A line that's no declaration is one in no file, so it has no `F057` in `tokens.lr` either.
#[test]
fn a_declaration_in_the_tokens_file_names_its_file_and_any_other_line_the_block() {
    let block = "tokens { color { ink: \"black\" } }\n";
    let row = File::of(FileKind::Tokens);
    assert_errors(
        &[(
            TOKENS,
            &format!("{block}@maxAge(365d)\n«cookie» string currency\n"),
        )],
        &[not_taken(
            &row,
            ItemKind::Cookie,
            "currency",
            "currency.server.lr",
        )],
    );
    assert_errors(
        &[(TOKENS, &format!("{block}@masked string «key» = \"a\"\n"))],
        &[not_taken(&row, ItemKind::Constant, "key", "")],
    );
    for outside in ["«@»masked ink: 3000\n", "«ink»: \"black\"\n"] {
        assert_errors(
            &[(TOKENS, &format!("{outside}{block}"))],
            &[outside_the_block(FileKind::Tokens)],
        );
    }
}

/// The name is a mistake of its own, and the file is still read as what it was meant to be.
#[test]
fn a_config_and_a_tokens_file_in_another_letter_case_hold_one_block_too() {
    for (path, right, not_yet, kind, block) in [
        (
            "App.Config.lr",
            CONFIG,
            "the file of the project's config",
            FileKind::Config,
            "config { }",
        ),
        (
            "Tokens.lr",
            TOKENS,
            "the file of the design tokens",
            FileKind::Tokens,
            "tokens { }",
        ),
    ] {
        let name = error(
            Code::F020,
            &format!("{path} is named like {right} in another letter case, so it isn't {not_yet}"),
            &format!("Rename it to {right}. laros fix renames it."),
        )
        .renamed_to(right);
        assert_errors_and_misnamed(&[(path, &format!("{block}\n"))], (path, &name), &[]);
        assert_errors_and_misnamed(
            &[(path, &format!("«port»: 3000\n{block}\n"))],
            (path, &name),
            &[outside_the_block(kind)],
        );
    }
}

/// Imports and tests may stand beside the block, tests with attributes too, and an attribute inside the
/// block is one of its own.
#[test]
fn imports_and_tests_with_attributes_beside_the_one_block_have_no_error() {
    let import = "import { Visit } from \"~/lib/types\"\n";
    let test = "@allow(unusedSelector, \"a reason\")\ntest \"adds\" { assert 1 + 1 == 2 }\n";
    for (path, block) in [
        (
            CONFIG,
            "config {\n  env {\n    @masked string stripeKey\n    @masked string mailKey\n    string region\n  }\n}\n",
        ),
        (TOKENS, "tokens { color { ink: \"black\" } }\n"),
        (TOKENS, "theme Dark { color { ink: \"white\" } }\n"),
    ] {
        for text in [
            format!("{import}{test}{block}"),
            format!("{import}{block}{test}"),
            format!("{import}{block}<!-- Why. -->\n{test}{test}").replacen(
                "\"adds\"",
                "\"adds again\"",
                1,
            ),
        ] {
            println!("{path}:\n{text}");
            assert_no_errors(&[TYPES_FILE, (path, &text)]);
        }
    }
}
