//! Operators (`Binary`, `BinaryOp` and `Unary`, Language specification → Expressions → Grammar;
//! the table in Expressions → Precedence), assignment operators (`Assignment`, Statements →
//! Grammar), a setup statement's `=` (`SetupStatement`, Modules → Imports) and a value
//! declaration's leading words (`ValueKind`, Declarations → Values). JavaScript's operators are
//! each one token and one error (Lexical structure → Operators and punctuation); `===`, `!==`
//! and a postfix `++` read as `==`, `!=` and `+` (Compiler → 10. The front end → The lexers →
//! Errors the lexer finds). `>=` is one token, which the parser joins from `>` and `=`, while
//! `List<List<Todo>>` closes with two `>` (The lexers → Eight modes).

use laros_diagnostics::Code;
use laros_syntax::SyntaxKind;
use laros_syntax::ast::{
    AssignOp, AssignStmt, BinExpr, BinOp, Expr, PrefixExpr, PrefixOp, SetupStmt, ValueDecl,
    ValueModifier,
};

use crate::{all, at, clean_body, clean_file, errors, parse_body_snippet, text};

/// An expression as a tree of its operators: `(Add a (Mul b c))`.
pub(crate) fn shape(expr: &Expr) -> String {
    match expr {
        Expr::BinExpr(bin) => format!(
            "({:?} {} {})",
            bin.op().expect("an operator"),
            bin.lhs().as_ref().map_or_else(|| String::from("_"), shape),
            bin.rhs().as_ref().map_or_else(|| String::from("_"), shape),
        ),
        Expr::PrefixExpr(prefix) => format!(
            "({:?} {})",
            prefix.op().expect("an operator"),
            prefix
                .operand()
                .as_ref()
                .map_or_else(|| String::from("_"), shape),
        ),
        Expr::IsExpr(is) => format!(
            "(Is {} {})",
            is.value().as_ref().map_or_else(|| String::from("_"), shape),
            is.ty().map_or_else(|| String::from("_"), |ty| text(&ty)),
        ),
        Expr::ParenExpr(_)
        | Expr::PathExpr(_)
        | Expr::LiteralExpr(_)
        | Expr::CallExpr(_)
        | Expr::FieldExpr(_)
        | Expr::IndexExpr(_)
        | Expr::StringExpr(_) => text(expr),
        Expr::TaggedStringExpr(_)
        | Expr::RateExpr(_)
        | Expr::TryExpr(_)
        | Expr::IfExpr(_)
        | Expr::MatchExpr(_)
        | Expr::LambdaExpr(_)
        | Expr::ListExpr(_)
        | Expr::MapExpr(_)
        | Expr::EmptyBracesExpr(_)
        | Expr::RecordExpr(_)
        | Expr::BracesExpr(_)
        | Expr::TimerExpr(_)
        | Expr::RaiseExpr(_)
        | Expr::NotFoundExpr(_)
        | Expr::NothingExpr(_)
        | Expr::NullExpr(_)
        | Expr::SelfExpr(_)
        | Expr::InsertionExpr(_)
        | Expr::Element(_) => panic!("unexpected expression {expr:?}"),
    }
}

/// The value of `x = <expr>`, parsed as a body.
fn shape_of(expr: &str) -> String {
    let parse = clean_body(&format!("x = {expr}\n"));
    let [assign] = all::<AssignStmt>(&parse)
        .try_into()
        .expect("one assignment");
    shape(&assign.rhs().expect("a value"))
}

#[test]
fn each_binary_operator_is_its_token() {
    let cases = [
        ("*", BinOp::Mul, SyntaxKind::STAR),
        ("/", BinOp::Div, SyntaxKind::SLASH),
        ("%", BinOp::Rem, SyntaxKind::PERCENT),
        ("+", BinOp::Add, SyntaxKind::PLUS),
        ("-", BinOp::Sub, SyntaxKind::MINUS),
        ("<", BinOp::Lt, SyntaxKind::LT),
        ("<=", BinOp::Le, SyntaxKind::LT_EQ),
        (">", BinOp::Gt, SyntaxKind::GT),
        (">=", BinOp::Ge, SyntaxKind::GT_EQ),
        ("==", BinOp::Eq, SyntaxKind::EQ_EQ),
        ("!=", BinOp::Ne, SyntaxKind::BANG_EQ),
        ("&&", BinOp::And, SyntaxKind::AMP_AMP),
        ("||", BinOp::Or, SyntaxKind::PIPE_PIPE),
        ("??", BinOp::Nullish, SyntaxKind::QUESTION_QUESTION),
    ];
    for (op, expected, kind) in cases {
        let parse = clean_body(&format!("x = a {op} b\n"));
        let [bin] = all::<BinExpr>(&parse)
            .try_into()
            .expect("one binary expression");
        let token = bin.op_token().expect("an operator token");
        assert_eq!(
            (
                bin.op(),
                token.kind(),
                token.text().to_owned(),
                bin.lhs().map(|e| text(&e)),
                bin.rhs().map(|e| text(&e)),
            ),
            (
                Some(expected),
                kind,
                op.to_owned(),
                Some(String::from("a")),
                Some(String::from("b")),
            ),
            "{op}"
        );
    }
}

#[test]
fn operators_group_by_the_precedence_table() {
    let cases = [
        ("a + b * c", "(Add a (Mul b c))"),
        ("a * b + c", "(Add (Mul a b) c)"),
        ("a - b - c", "(Sub (Sub a b) c)"),
        ("a % b * c / d", "(Div (Mul (Rem a b) c) d)"),
        ("a < b == c < d", "(Eq (Lt a b) (Lt c d))"),
        ("a >= b != c <= d", "(Ne (Ge a b) (Le c d))"),
        ("a && b || c && d", "(Or (And a b) (And c d))"),
        ("a ?? b ?? c", "(Nullish (Nullish a b) c)"),
        ("!a && -b < c", "(And (Not a) (Lt (Neg b) c))"),
        ("-a * b", "(Mul (Neg a) b)"),
        ("await a + b", "(Add (Await a) b)"),
        ("!!a", "(Not (Not a))"),
        ("- - a", "(Neg (Neg a))"),
        ("(a + b) * c", "(Mul (a + b) c)"),
        ("a + 1 > b - 2", "(Gt (Add a 1) (Sub b 2))"),
    ];
    for (expr, expected) in cases {
        assert_eq!(shape_of(expr), expected, "{expr}");
    }
}

#[test]
fn each_prefix_operator_is_its_token() {
    for (op, expected) in [
        ("!", PrefixOp::Not),
        ("-", PrefixOp::Neg),
        ("await ", PrefixOp::Await),
    ] {
        let parse = clean_body(&format!("x = {op}a\n"));
        let [prefix] = all::<PrefixExpr>(&parse).try_into().expect("one prefix");
        assert_eq!(
            (prefix.op(), prefix.operand().map(|e| text(&e))),
            (Some(expected), Some(String::from("a"))),
            "{op}"
        );
    }
}

#[test]
fn a_refused_prefix_operator_is_one_token_and_one_error() {
    for (op, kind, code) in [
        ("~", SyntaxKind::REFUSED_BIT_NOT, Code::S057),
        ("++", SyntaxKind::REFUSED_PLUS_PLUS, Code::S055),
        ("--", SyntaxKind::REFUSED_MINUS_MINUS, Code::S055),
    ] {
        let src = format!("x = {op}a\n");
        let parse = parse_body_snippet(&src);
        assert_eq!(errors(&parse), [(code, at(&src, op, 0))], "{op}");
        let [prefix] = all::<PrefixExpr>(&parse).try_into().expect("one prefix");
        let token = prefix.op_token().expect("an operator token");
        assert_eq!(
            (prefix.op(), token.kind(), token.text().to_owned()),
            (Some(PrefixOp::Refused), kind, op.to_owned()),
            "{op}"
        );
        assert_eq!(prefix.operand().map(|e| text(&e)), Some(String::from("a")));
    }
}

#[test]
fn a_refused_binary_operator_is_one_token_and_one_error() {
    let cases = [
        (
            "**",
            BinOp::Refused,
            SyntaxKind::REFUSED_STAR_STAR,
            Code::S056,
        ),
        ("<<", BinOp::Refused, SyntaxKind::REFUSED_SHL, Code::S057),
        (">>", BinOp::Refused, SyntaxKind::REFUSED_SHR, Code::S057),
        (">>>", BinOp::Refused, SyntaxKind::REFUSED_USHR, Code::S057),
        ("&", BinOp::Refused, SyntaxKind::REFUSED_BIT_AND, Code::S058),
        ("|", BinOp::Refused, SyntaxKind::PIPE, Code::S058),
        ("^", BinOp::Refused, SyntaxKind::REFUSED_BIT_XOR, Code::S057),
        // `===` and `!==` read as the Laros operator their fix names.
        ("===", BinOp::Eq, SyntaxKind::EQ_EQ, Code::S014),
        ("!==", BinOp::Ne, SyntaxKind::BANG_EQ, Code::S014),
    ];
    for (op, expected, kind, code) in cases {
        let src = format!("x = a {op} b\n");
        let parse = parse_body_snippet(&src);
        assert_eq!(errors(&parse), [(code, at(&src, op, 0))], "{op}");
        let [bin] = all::<BinExpr>(&parse)
            .try_into()
            .expect("one binary expression");
        let token = bin.op_token().expect("an operator token");
        assert_eq!(
            (
                bin.op(),
                token.kind(),
                token.text().to_owned(),
                bin.lhs().map(|e| text(&e)),
                bin.rhs().map(|e| text(&e)),
            ),
            (
                Some(expected),
                kind,
                op.to_owned(),
                Some(String::from("a")),
                Some(String::from("b")),
            ),
            "{op}"
        );
    }
}

#[test]
fn a_postfix_increment_is_a_sum_missing_its_right_side() {
    let src = "x++\n";
    let parse = parse_body_snippet(src);
    assert_eq!(errors(&parse), [(Code::S055, 1..3)]);
    let [bin] = all::<BinExpr>(&parse)
        .try_into()
        .expect("one binary expression");
    let token = bin.op_token().expect("an operator token");
    assert_eq!(
        (
            bin.op(),
            token.text().to_owned(),
            bin.lhs().map(|e| text(&e)),
            bin.rhs().is_none()
        ),
        (
            Some(BinOp::Add),
            String::from("++"),
            Some(String::from("x")),
            true
        )
    );
}

#[test]
fn nested_type_arguments_close_with_one_token_per_list() {
    let src = concat!(
        "List<List<Todo>> a = []\n",
        "Map<string, List<List<number>>> b = {}\n",
    );
    let parse = clean_body(src);
    let closers: Vec<(SyntaxKind, String)> = parse
        .syntax()
        .descendants_with_tokens()
        .filter_map(laros_syntax::SyntaxElement::into_token)
        .filter(|t| t.text().starts_with('>'))
        .map(|t| (t.kind(), t.text().to_owned()))
        .collect();
    assert_eq!(closers, vec![(SyntaxKind::GT, String::from(">")); 5]);
    let lists = parse
        .syntax()
        .descendants()
        .filter(|n| n.kind() == SyntaxKind::TYPE_ARG_LIST)
        .count();
    assert_eq!(lists, 5);
}

#[test]
fn each_assignment_operator_is_its_token() {
    let cases = [
        ("=", AssignOp::Assign),
        ("+=", AssignOp::Add),
        ("-=", AssignOp::Sub),
        ("*=", AssignOp::Mul),
        ("/=", AssignOp::Div),
        ("%=", AssignOp::Rem),
    ];
    for target in ["a", "a.b", "a[0]", "a.b[c].d"] {
        for (op, expected) in cases {
            let parse = clean_body(&format!("{target} {op} b == c\n"));
            let [assign] = all::<AssignStmt>(&parse)
                .try_into()
                .expect("one assignment");
            assert_eq!(
                (
                    assign.op(),
                    assign.op_token().map(|t| t.text().to_owned()),
                    assign.lhs().map(|e| text(&e)),
                    assign.rhs().map(|e| shape(&e)),
                ),
                (
                    Some(expected),
                    Some(op.to_owned()),
                    Some(target.to_owned()),
                    Some(String::from("(Eq b c)")),
                ),
                "{target} {op}"
            );
        }
    }
}

#[test]
fn a_setup_statement_that_sets_a_field_has_its_equals_and_a_call_has_none() {
    let src = concat!(
        "Chart.register(a, b)\n",
        "settings.debug = a == b\n",
        "env[\"x\"].y = 1\n",
        "page.title = \"x\"\n",
        "page.meta(a)\n",
    );
    let parse = clean_file(src);
    let setups: Vec<(Option<AssignOp>, Vec<String>)> = all::<SetupStmt>(&parse)
        .iter()
        .map(|setup| (setup.assign_op(), setup.exprs().map(|e| text(&e)).collect()))
        .collect();
    assert_eq!(
        setups,
        [
            (None, vec![String::from("Chart.register(a, b)")]),
            (
                Some(AssignOp::Assign),
                vec![String::from("settings.debug"), String::from("a == b")]
            ),
            (
                Some(AssignOp::Assign),
                vec![String::from("env[\"x\"].y"), String::from("1")]
            ),
            (
                Some(AssignOp::Assign),
                vec![String::from("page.title"), String::from("\"x\"")]
            ),
            (None, vec![String::from("page.meta(a)")]),
        ]
    );
}

#[test]
fn a_value_declarations_leading_words_are_its_modifier() {
    let src = concat!(
        "page P() {\n",
        "  number a = 1\n",
        "  mut number b = 1\n",
        "  derived number c = b\n",
        "  source number d = 1\n",
        "  url mut string? e\n",
        "  url mut string f = \"\"\n",
        "  local mut string g = \"\"\n",
        "  @allow(x) mut number h = 1\n",
        // The words are names anywhere but before a type or before `mut`.
        "  string url = \"/\"\n",
        "  string local = \"a\"\n",
        "  number derived = 1\n",
        "  number source = 2\n",
        "  mut string mutUrl = url\n",
        "  <p>x</p>\n",
        "}\n",
    );
    let parse = clean_file(src);
    let modifiers: Vec<(String, Option<ValueModifier>)> = all::<ValueDecl>(&parse)
        .iter()
        .map(|decl| (text(&decl.name_def().expect("a name")), decl.modifier()))
        .collect();
    let expected: Vec<(String, Option<ValueModifier>)> = [
        ("a", None),
        ("b", Some(ValueModifier::Mut)),
        ("c", Some(ValueModifier::Derived)),
        ("d", Some(ValueModifier::Source)),
        ("e", Some(ValueModifier::UrlMut)),
        ("f", Some(ValueModifier::UrlMut)),
        ("g", Some(ValueModifier::LocalMut)),
        ("h", Some(ValueModifier::Mut)),
        ("url", None),
        ("local", None),
        ("derived", None),
        ("source", None),
        ("mutUrl", Some(ValueModifier::Mut)),
    ]
    .into_iter()
    .map(|(name, modifier)| (name.to_owned(), modifier))
    .collect();
    assert_eq!(modifiers, expected);
}
