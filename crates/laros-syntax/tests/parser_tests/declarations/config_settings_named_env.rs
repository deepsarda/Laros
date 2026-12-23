//! A setting of `config` named `env`. "A setting is `name: value`, and a block `name { ... }` groups
//! settings" (Language specification → Declarations → Other declarations, rule 6), and any name goes there:
//! `Setting = ( identifier | string_lit ) ":" Expression`. Only `env {` is the block of variables,
//! `EnvBlock = "env" "{" Lines(EnvDecl) "}"`, so before a `:` the word is a name like any other.

use laros_syntax::SyntaxKind;

use crate::reads_as::without_trivia;
use crate::{Entry, assert_parse, check};

#[test]
fn env_before_a_colon_is_a_setting_like_any_other() {
    for config in [
        "config { env: a }\n",
        "config { env : a }\n",
        "config {\n  env:\n    a\n}\n",
        "config { env: \"production\", target: Node() }\n",
        "config { target: Node(); env: a }\n",
        "config { sampling { env: 0.5 } }\n",
        "config {\n  env: a\n  env {\n    public string appUrl\n  }\n}\n",
    ] {
        let checked = check(Entry::File, config);
        assert_eq!(checked.diags, [], "{config:?}");
        // The same settings with another name, which has no other meaning.
        let other = config.replace("env:", "eng:").replace("env :", "eng :");
        assert_ne!(other, config);
        let named_otherwise = check(Entry::File, &other);
        assert_eq!(named_otherwise.diags, [], "{other:?}");
        let tree = without_trivia(&named_otherwise.root()).join("\n");
        assert_eq!(
            without_trivia(&checked.root()).join("\n"),
            tree.replace("\"eng\"", "\"env\""),
            "{config:?}"
        );
    }
}

#[test]
fn the_tree_of_a_setting_named_env_beside_the_env_block() {
    let input = "config {\n  env: a\n  env { public string appUrl }\n}\n";
    let checked = assert_parse("setting_named_env", Entry::File, input, &[]);
    assert_eq!(checked.count(SyntaxKind::ENV_BLOCK), 1);
}
