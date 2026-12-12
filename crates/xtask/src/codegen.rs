//! Ungrammar AST codegen scaffold (`cargo xtask codegen [--check]`).
//!
//! In Phase 1, `crates/laros-syntax/laros.ungram` will define the typed AST
//! surface over `rowan`. This module validates the `ungrammar` grammar parser
//! today and fails loudly as soon as `crates/laros-syntax` exists without its
//! grammar file.

use std::fs;
use std::path::Path;

use ungrammar::Grammar;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CodegenAction {
    Generate,
    Check,
    Help,
}

fn parse_args(args: &[String]) -> Result<CodegenAction, String> {
    match args {
        [] => Ok(CodegenAction::Generate),
        [flag] if flag == "--check" => Ok(CodegenAction::Check),
        [flag] if flag == "--help" || flag == "-h" => Ok(CodegenAction::Help),
        _ => Err(format!(
            "invalid arguments `{}` for `codegen` (expected `--check`)",
            args.join(" ")
        )),
    }
}

pub(crate) fn run(workspace_root: &Path, args: &[String]) -> Result<(), String> {
    let action = parse_args(args)?;
    if action == CodegenAction::Help {
        println!("USAGE: cargo xtask codegen [--check]");
        return Ok(());
    }

    let syntax_dir = workspace_root.join("crates/laros-syntax");
    let grammar_path = syntax_dir.join("laros.ungram");

    if !grammar_path.exists() {
        if syntax_dir.exists() {
            return Err(format!(
                "`{}` exists, but required grammar file `{}` is missing",
                syntax_dir.display(),
                grammar_path.display()
            ));
        }
        println!(
            "codegen: `{}` does not exist yet (will be introduced in Phase 1); skipping.",
            grammar_path.display()
        );
        return Ok(());
    }

    let raw = fs::read_to_string(&grammar_path)
        .map_err(|e| format!("failed to read `{}`: {e}", grammar_path.display()))?;
    let grammar = parse_grammar(&raw)?;

    let node_count = grammar.iter().count();
    let token_count = grammar.tokens().count();

    match action {
        CodegenAction::Check => {
            println!(
                "codegen --check: parsed `{}` ({node_count} nodes, {token_count} tokens).",
                grammar_path.display()
            );
        }
        CodegenAction::Generate => {
            println!(
                "codegen: parsed `{}` ({node_count} nodes, {token_count} tokens).",
                grammar_path.display()
            );
        }
        CodegenAction::Help => unreachable!(),
    }

    Ok(())
}

/// Parses an ungrammar specification string into a validated, non-empty [`Grammar`].
///
/// Note: `ungrammar` strictly requires Unix LF (`\n`) line endings (enforced on
/// `*.ungram` by `.gitattributes`).
pub(crate) fn parse_grammar(source: &str) -> Result<Grammar, String> {
    let grammar = source
        .parse::<Grammar>()
        .map_err(|e| format!("invalid ungrammar specification: {e}"))?;
    if grammar.iter().next().is_none() {
        return Err(String::from(
            "invalid ungrammar specification: grammar contains no node productions",
        ));
    }
    Ok(grammar)
}

#[cfg(test)]
mod tests {
    use ungrammar::Rule;

    use super::*;

    #[test]
    fn parses_design_doc_ungrammar_nodes_tokens_labels_and_rules() {
        // Productions directly from docs/design.md (Compiler -> 10. The front end -> The typed layer)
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

        // 1. Assert complete node set in first-mention order.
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

        // 2. Assert complete token set.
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

        // 3. Assert exact rule structure of ComponentDecl (Seq with Rep, Token, Opt, Labeled).
        let comp_node = grammar
            .iter()
            .find(|&n| grammar[n].name == "ComponentDecl")
            .unwrap();
        let Rule::Seq(parts) = &grammar[comp_node].rule else {
            panic!(
                "expected Seq rule for ComponentDecl, got {:?}",
                grammar[comp_node].rule
            );
        };
        assert_eq!(parts.len(), 7);
        assert!(matches!(parts[0], Rule::Rep(_)));
        assert!(matches!(parts[1], Rule::Token(_)));
        assert!(matches!(parts[2], Rule::Node(_)));
        assert!(matches!(parts[3], Rule::Opt(_)));
        assert!(matches!(parts[4], Rule::Node(_)));
        assert!(matches!(parts[5], Rule::Rep(_)));
        let Rule::Labeled { label, rule } = &parts[6] else {
            panic!("expected labeled `body`, got {:?}", parts[6]);
        };
        assert_eq!(label, "body");
        assert!(matches!(**rule, Rule::Node(_)));

        // 4. Assert exact rule structure of Pat alternation (`Name | '_'`).
        let pat_node = grammar.iter().find(|&n| grammar[n].name == "Pat").unwrap();
        let Rule::Alt(alts) = &grammar[pat_node].rule else {
            panic!(
                "expected Alt rule for Pat, got {:?}",
                grammar[pat_node].rule
            );
        };
        assert_eq!(alts.len(), 2);
        assert!(matches!(alts[0], Rule::Node(_)));
        assert!(matches!(alts[1], Rule::Token(_)));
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
}
