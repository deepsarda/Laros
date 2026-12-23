//! What the constructs open around the cursor make of the tokens it reads.

use crate::SyntaxKind;
use crate::lexer::{Mode, starts_tag_in_code, tag_name_len};
use crate::parser::Parser;

/// Which of the closing tags met in code end it, as the markup's around it. Any other closes
/// nothing, and the code goes on after it (Language specification → Markup → Tags, rule 5).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum ClosingTags {
    /// One of an element open around the code. What holds the code was left open.
    #[default]
    OfOpenElements,
    /// Those, and one whose name is the innermost element's misspelt: in an `@{ }`.
    OrMisspelt,
    /// Any: in an `@{` certainly left open.
    Every,
    /// None before this byte, where the `}` of the `@{ }` around it stands.
    NoneBefore(usize),
}

/// The context the constructs around the cursor set. It changes only for the extent of a
/// construct, through [`Parser::with_ctx`], so leaving the construct, however it ends,
/// gives back the context around it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Ctx {
    /// `assert`, `mock` and `provide` start statements: anywhere inside a `test`
    /// declaration (Language specification → Statements → Statements in a test, rule 1).
    test_stmts: bool,
    /// The nesting depth of a header read without its parentheses (`if x {`, `@if x {`):
    /// at that depth, a `{` is its body, never a record, and a line break ends it.
    bare_header: Option<usize>,
    /// The nesting depth of a map's key: at that depth, a `:` ends the key.
    map_key: Option<usize>,
    /// The nesting depth of the value an `if` value has before its `else`: at that depth, no
    /// statement is complete.
    before_else: Option<usize>,
    /// The nesting depth of a condition: at that depth, a `=` was meant to compare.
    condition: Option<usize>,
    /// Which closing tags end the code around the cursor.
    closing_tags: ClosingTags,
    /// The cursor is in text whose one error is already reported: what the grammar finds
    /// wrong in it is part of that one mistake, found and not reported again.
    quiet: bool,
}

impl Ctx {
    /// Inside a `test` declaration.
    pub(crate) const fn test_stmts(self) -> Self {
        Self {
            test_stmts: true,
            ..self
        }
    }

    /// In a header read without its parentheses, at nesting depth `depth`.
    pub(crate) const fn bare_header(self, depth: usize) -> Self {
        Self {
            bare_header: Some(depth),
            ..self
        }
    }

    /// In a map's key, or in what may be one, at nesting depth `depth`.
    pub(crate) const fn map_key(self, depth: usize) -> Self {
        Self {
            map_key: Some(depth),
            ..self
        }
    }

    /// In the value of an `if` value before its `else`, at nesting depth `depth`.
    pub(crate) const fn before_else(self, depth: usize) -> Self {
        Self {
            before_else: Some(depth),
            ..self
        }
    }

    /// In the condition of an `if`, a `while` or an `assert`, at nesting depth `depth`.
    pub(crate) const fn condition(self, depth: usize) -> Self {
        Self {
            condition: Some(depth),
            ..self
        }
    }

    /// In a value that the condition around it doesn't test, where a `=` was never a `==`: the one of
    /// a lambda, whose body may be an assignment, or of a variable declared there.
    pub(crate) const fn outside_condition(self) -> Self {
        Self {
            condition: None,
            ..self
        }
    }

    /// In text whose one error is already reported (Compiler → The front end → The parser →
    /// Recovery, rule 1).
    pub(crate) const fn quiet(self) -> Self {
        Self {
            quiet: true,
            ..self
        }
    }

    /// Whether the cursor is in text whose one error is already reported.
    pub(crate) const fn is_quiet(self) -> bool {
        self.quiet
    }

    /// In the code of an `@{ }` in markup, which `closing_tags` end.
    pub(crate) const fn insertion(self, closing_tags: ClosingTags) -> Self {
        Self {
            closing_tags,
            ..self
        }
    }
}

impl Parser<'_> {
    /// The context around the cursor.
    pub(crate) const fn ctx(&self) -> Ctx {
        self.ctx
    }

    /// Runs `f` in the context `ctx`, then gives back the context around it.
    pub(crate) fn with_ctx<R>(&mut self, ctx: Ctx, f: impl FnOnce(&mut Self) -> R) -> R {
        let outer = std::mem::replace(&mut self.ctx, ctx);
        let result = f(self);
        self.ctx = outer;
        result
    }

    /// Whether `assert`, `mock` and `provide` start statements here.
    pub(crate) const fn test_stmts(&self) -> bool {
        self.ctx.test_stmts
    }

    /// Whether the cursor stands in a header written without its parentheses, outside any
    /// bracket of its own.
    pub(crate) fn in_bare_header(&self) -> bool {
        self.ctx.bare_header == Some(self.nest.len())
    }

    /// Whether the cursor stands in a map's key, or in what may be one, outside any bracket of its
    /// own.
    pub(crate) fn in_map_key(&self) -> bool {
        self.ctx.map_key == Some(self.nest.len())
    }

    /// Whether the cursor stands in a condition, outside any bracket of its own.
    pub(crate) fn in_condition(&self) -> bool {
        self.ctx.condition == Some(self.nest.len())
    }

    /// Whether the cursor stands in the value an `if` value has before its `else`, outside any
    /// bracket of its own. The `else` must still follow, so no line break ends a statement there
    /// (Language specification → Lexical structure → Statements and line breaks).
    pub(crate) fn in_value_before_else(&self) -> bool {
        self.ctx.before_else == Some(self.nest.len())
    }

    /// Whether code stands at a `<` directly followed by a name, which starts a tag wherever a
    /// value can start (Language specification → Markup → Modes → Where a tag can start), or at
    /// `<>`, JSX's tag with no name, which is refused as one.
    pub(crate) fn at_tag_start(&mut self) -> bool {
        self.is_tag_start(0)
    }

    /// [`Self::at_tag_start`], asked of lookahead token `n`.
    pub(crate) fn is_tag_start(&mut self, n: usize) -> bool {
        self.mode() == Mode::Code
            && self.nth(n) == SyntaxKind::LT
            && starts_tag_in_code(self.text(), self.nth_range(n).start().into())
    }

    /// Whether code stands at `</`, a closing tag, which no code can hold.
    pub(crate) fn at_any_closing_tag(&mut self) -> bool {
        self.mode() == Mode::Code
            && self.at(SyntaxKind::LT)
            && self.nth(1) == SyntaxKind::SLASH
            && self.nth_is_contiguous_with_prev(1)
    }

    /// Whether the token at the cursor, a `<` as lexed, starts a closing tag that ends the code
    /// ([`ClosingTags`]): the tag is the markup's again. Element content's recovery set holds any
    /// `</` (Compiler → 10. The front end → The parser → Recovery, rule 1).
    pub(in crate::parser) fn closing_tag_ends_code(&mut self) -> bool {
        let ends = self.ctx.closing_tags;
        if self.mode() != Mode::Code
            || (ends != ClosingTags::Every && self.open_elements.is_empty())
        {
            return false;
        }
        let (_, start, _) = self.raw_token(0);
        let Some(name) = self.text()[start..].strip_prefix("</") else {
            return false;
        };
        let name = &name[..tag_name_len(name, 0)];
        match ends {
            ClosingTags::Every => true,
            ClosingTags::NoneBefore(end) if start < end => false,
            ClosingTags::OrMisspelt if self.misspells_innermost_element(name) => true,
            _ => self.has_open_element(name),
        }
    }
}
