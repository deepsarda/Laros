//! The generator's grammar, its command line, and what makes a run fail instead of passing with
//! nothing checked.

use std::path::PathBuf;

use ungrammar::Rule;

use super::*;

#[test]
fn parses_design_doc_ungrammar_nodes_tokens_labels_and_rules() {
    let sample = concat!(
        "// Component and match arm sample\n",
        "ComponentDecl =\n",
        "  Attribute* 'component' Name TypeParamList? ParamList Clause* body:BlockExpr\n\n",
        "MatchArm =\n",
        "  Pat '=>' value:ArmValue\n\n",
        "Attribute = '@' Name\n",
        "Name = 'ident'\n",
        "TypeParamList = '<' Name* '>'\n",
        "ParamList = '(' Name* ')'\n",
        "Clause = 'requires' Name\n",
        "BlockExpr = '{' '}'\n",
        "Pat = Name | '_'\n",
        "ArmValue = BlockExpr\n",
    );

    let grammar = parse_grammar(sample).expect("valid ungrammar");

    let node_names: Vec<&str> = grammar
        .iter()
        .map(|node| grammar[node].name.as_str())
        .collect();
    assert_eq!(
        node_names,
        vec![
            "ComponentDecl",
            "Attribute",
            "Name",
            "TypeParamList",
            "ParamList",
            "Clause",
            "BlockExpr",
            "MatchArm",
            "Pat",
            "ArmValue",
        ]
    );

    let token_names: Vec<&str> = grammar
        .tokens()
        .map(|tok| grammar[tok].name.as_str())
        .collect();
    assert_eq!(
        token_names,
        vec![
            "component",
            "=>",
            "@",
            "ident",
            "<",
            ">",
            "(",
            ")",
            "requires",
            "{",
            "}",
            "_",
        ]
    );

    let comp_node = grammar
        .iter()
        .find(|&n| grammar[n].name == "ComponentDecl")
        .unwrap();
    let Rule::Seq(parts) = &grammar[comp_node].rule else {
        panic!("expected Seq");
    };
    assert_eq!(parts.len(), 7);
    assert!(matches!(parts[0], Rule::Rep(_)));
    assert!(matches!(parts[1], Rule::Token(_)));
    assert!(matches!(parts[2], Rule::Node(_)));
    assert!(matches!(parts[3], Rule::Opt(_)));
    assert!(matches!(parts[4], Rule::Node(_)));
    assert!(matches!(parts[5], Rule::Rep(_)));
    let Rule::Labeled { label, rule } = &parts[6] else {
        panic!("expected labeled `body`");
    };
    assert_eq!(label, "body");
    assert!(matches!(**rule, Rule::Node(_)));

    // Verify generated Rust contains expected struct, accessors, and enum.
    let code = generate_ast_rs(&grammar);
    assert!(code.contains("pub struct ComponentDecl {"));
    assert!(code.contains("pub fn attributes(&self) -> AstChildren<Attribute>"));
    assert!(code.contains("pub fn body(&self) -> Option<BlockExpr>"));
    assert!(code.contains("SyntaxKind::COMPONENT_DECL,"));
}

#[test]
fn rejects_invalid_and_incomplete_ungrammars() {
    for (case, src) in [
        ("malformed syntax", "Broken = = ="),
        ("undefined node", "A = Missing"),
        ("duplicate definition", "A = 'x'\nA = 'y'"),
        ("unclosed token", "A = 'x"),
        ("empty grammar", ""),
        ("crlf rejected by ungrammar", "A = 'x'\r\n"),
    ] {
        let err = parse_grammar(src).expect_err(&format!("expected `{case}` to fail parsing"));
        assert!(
            err.starts_with("invalid ungrammar specification:"),
            "unexpected error for `{case}`: {err}"
        );
    }
}

#[test]
fn rejects_extra_or_unknown_cli_arguments() {
    assert_eq!(parse_args(&[]), Ok(CodegenAction::Generate));
    assert_eq!(
        parse_args(&[String::from("--check")]),
        Ok(CodegenAction::Check)
    );
    assert_eq!(
        parse_args(&[String::from("--help")]),
        Ok(CodegenAction::Help)
    );

    let extra = parse_args(&[String::from("--check"), String::from("--extra")])
        .expect_err("must reject extra flags");
    assert!(
        extra.contains("invalid arguments `--check --extra`"),
        "{extra}"
    );
}

/// A workspace of its own under the system's temporary folder, with only the folder the generator
/// writes to, removed when dropped.
struct TempWorkspace(PathBuf);

impl TempWorkspace {
    /// The workspace `name`, with `grammar` and the generated file `generated`, each if given.
    fn new(name: &str, grammar: Option<&str>, generated: Option<&str>) -> Self {
        let workspace = Self(
            std::env::temp_dir().join(format!("laros-xtask-codegen-{}-{name}", std::process::id())),
        );
        let _ = fs::remove_dir_all(&workspace.0);
        fs::create_dir_all(workspace.0.join("crates/laros-syntax/src/ast")).expect("mkdir");
        for (path, text) in [
            (workspace.grammar(), grammar),
            (workspace.generated(), generated),
        ] {
            if let Some(text) = text {
                fs::write(path, text).expect("write");
            }
        }
        workspace
    }

    fn grammar(&self) -> PathBuf {
        self.0.join("crates/laros-syntax").join("laros.ungram")
    }

    fn generated(&self) -> PathBuf {
        self.0
            .join("crates/laros-syntax")
            .join("src/ast/generated.rs")
    }

    fn generated_text(&self) -> Option<String> {
        fs::read_to_string(self.generated()).ok()
    }

    fn generate(&self) -> Result<(), String> {
        run(&self.0, &[])
    }

    fn check(&self) -> Result<(), String> {
        run(&self.0, &[String::from("--check")])
    }
}

impl Drop for TempWorkspace {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// How the system names a missing file, after `failed to read` and its path.
fn cant_read(path: &Path) -> String {
    let error = fs::read_to_string(path).expect_err("no such file");
    format!("failed to read `{}`: {error}", path.display())
}

/// A small grammar that gives each accessor of [`HAND_WRITTEN`].
const GRAMMAR: &str = "\
ImplDecl = 'impl' interface:Name 'for' target:Name
FunctionType = Name '=>' return_type:Name
Name = 'ident'
";

/// With the grammar gone a check has nothing to check, whether the generated file is there, holds
/// nothing or is gone too, and it never passes.
#[test]
fn a_missing_grammar_file_fails_the_check_and_the_generation_and_writes_nothing() {
    for (name, generated) in [
        ("no-files", None),
        ("empty-output", Some("")),
        ("old-output", Some("// @generated\n")),
    ] {
        let workspace = TempWorkspace::new(name, None, generated);
        let error = cant_read(&workspace.grammar());
        assert_eq!(workspace.check(), Err(error.clone()), "{name}");
        assert_eq!(workspace.generate(), Err(error), "{name}");
        assert_eq!(workspace.generated_text().as_deref(), generated, "{name}");
    }
}

#[test]
fn a_check_passes_only_on_the_file_the_grammar_gives() {
    let workspace = TempWorkspace::new("in-step", Some(GRAMMAR), None);
    let missing = cant_read(&workspace.generated());
    assert_eq!(
        workspace.check(),
        Err(format!("{missing}; run `cargo xtask codegen`"))
    );

    assert_eq!(workspace.generate(), Ok(()));
    let generated = generate_ast_rs(&parse_grammar(GRAMMAR).expect("valid ungrammar"));
    assert_eq!(workspace.generated_text(), Some(generated.clone()));
    assert_eq!(workspace.check(), Ok(()));

    let edited = format!("{generated}\n");
    fs::write(workspace.generated(), &edited).expect("write");
    assert_eq!(
        workspace.check(),
        Err(format!(
            "`{}` is out of date with `laros.ungram`; run `cargo xtask codegen`",
            workspace.generated().display()
        ))
    );
    assert_eq!(workspace.generated_text(), Some(edited));
}

/// A renamed node or label leaves its entry of `HAND_WRITTEN` behind, and the accessor it kept
/// out comes back.
#[test]
fn an_unused_hand_written_entry_fails_the_check_and_the_generation_and_writes_nothing() {
    let renamed = GRAMMAR
        .replace("target:", "holder:")
        .replace("FunctionType", "FnType");
    let workspace = TempWorkspace::new("unused-entry", Some(&renamed), None);
    let error = Err(String::from(
        "`HAND_WRITTEN` in `crates/xtask/src/codegen.rs` lists `ImplDecl.target`, \
         `FunctionType.return_type`, which `laros.ungram` gives no accessor: remove it",
    ));
    assert_eq!(workspace.check(), error);
    assert_eq!(workspace.generate(), error);
    assert_eq!(workspace.generated_text(), None);
}

#[test]
fn a_hand_written_entry_is_used_when_its_node_has_an_accessor_of_its_name() {
    let grammar = parse_grammar(
        "Impl = 'impl' target:Name Clause* type:Name\nClause = Name\nName = 'ident'\n",
    )
    .expect("valid ungrammar");
    let used = [
        ("Impl", "target"),
        // An unlabeled child's accessor has its type's name, in the plural for several, and a
        // keyword's is written another way.
        ("Impl", "clauses"),
        ("Impl", "ty"),
        ("Clause", "name"),
    ];
    assert_eq!(unused_hand_written(&grammar, &used), Vec::<String>::new());
    let unused = [
        ("Impl", "target"),
        // Another node's accessor, a label the grammar doesn't hold, and a node it doesn't.
        ("Clause", "target"),
        ("Impl", "interface"),
        ("ImplDecl", "target"),
        ("Impl", "type"),
        ("Impl", "ty"),
    ];
    assert_eq!(
        unused_hand_written(&grammar, &unused),
        [
            "`Clause.target`",
            "`Impl.interface`",
            "`ImplDecl.target`",
            "`Impl.type`",
        ]
    );
}

/// The accessors it lists are written by hand, so the generated file leaves them out, and only
/// there: another node's of the same name stays.
#[test]
fn a_hand_written_accessor_is_left_out_of_its_own_node_alone() {
    let grammar = parse_grammar("ImplDecl = target:Name\nAssign = target:Name\nName = 'ident'\n")
        .expect("valid ungrammar");
    assert_eq!(
        generate_ast_rs(&grammar),
        r"// @generated by `cargo xtask codegen` from `crates/laros-syntax/laros.ungram`.
// Do NOT edit this file by hand.

use crate::ast::{AstChildren, AstNode, support};
use crate::{SyntaxKind, SyntaxNode};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ImplDecl {
    syntax: SyntaxNode,
}

impl AstNode for ImplDecl {
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == SyntaxKind::IMPL_DECL
    }

    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }

    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Name {
    syntax: SyntaxNode,
}

impl AstNode for Name {
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == SyntaxKind::NAME
    }

    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }

    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Assign {
    syntax: SyntaxNode,
}

impl AstNode for Assign {
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == SyntaxKind::ASSIGN
    }

    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }

    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
}

impl Assign {
    #[must_use]
    pub fn target(&self) -> Option<Name> {
        support::child(&self.syntax)
    }
}

/// All concrete CST node kinds covered by `laros.ungram`.
pub const UNGRAMMAR_NODE_KINDS: &[SyntaxKind] = &[
    SyntaxKind::IMPL_DECL,
    SyntaxKind::NAME,
    SyntaxKind::ASSIGN,
];
"
    );
}
