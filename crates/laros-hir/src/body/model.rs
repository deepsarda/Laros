//! Position-free HIR data structures for [`Body`] and [`BodySourceMap`].

use std::collections::BTreeMap;

use laros_base::{Arena, Idx, Name};
use laros_diagnostics::{Arg as DiagArg, Code};
use laros_syntax::SyntaxNodePtr;

use crate::literal::Literal;

pub type ExprId = Idx<Expr>;
pub type PatId = Idx<Pat>;
pub type StmtId = Idx<Stmt>;
pub type TypeRefId = Idx<TypeRef>;
pub type BlockId = Idx<Block>;
pub type ElementId = Idx<Element>;
pub type LocalId = Idx<Local>;
pub type InnerBodyId = Idx<InnerBody>;
pub type StyleId = Idx<StyleRef>;

/// Role of a block, determined purely by its syntactic position (`docs/design.md:28865-28872`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BlockRole {
    Value,
    Markup,
    Unused,
}

/// Value declaration modifier (`docs/design.md:8941, 28799`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ValueKind {
    Const,
    Mut,
    Derived,
    Source,
    UrlMut,
    LocalMut,
}

/// Assignment operator (`docs/design.md:28804`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AssignOp {
    Assign,
    AddAssign,
    SubAssign,
    MulAssign,
    DivAssign,
    RemAssign,
}

/// Prefix unary operator (`docs/design.md:28825`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum UnaryOp {
    Not,
    Neg,
    Await,
}

/// Infix binary operator (`docs/design.md:28826`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BinaryOp {
    Mul,
    Div,
    Rem,
    Add,
    Sub,
    Lt,
    Le,
    Gt,
    Ge,
    Eq,
    Ne,
    And,
    Or,
    Nullish,
    /// Refused JS operator preserved as error recovery.
    Invalid,
}

/// Timer expression kind (`docs/design.md:28838`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TimerKind {
    After,
    Every,
    EveryFrame,
}

/// How a local variable was introduced.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LocalOrigin {
    Param,
    Value(ValueKind),
    Ref,
    Mount,
    ForItem,
    PatternBind,
    CatchBind,
    Function,
}

/// A local binding inside a [`Body`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Local {
    pub name: Name,
    pub origin: LocalOrigin,
}

/// A path of one or more name segments (e.g. `foo`, `Shape.Circle`, `db.todos.list`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Path {
    pub segments: Vec<Name>,
}

impl Path {
    #[must_use]
    pub fn single(name: Name) -> Self {
        Self {
            segments: vec![name],
        }
    }
}

/// Syntactic type reference inside a body or signature (position-free).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum TypeRef {
    Named {
        path: Path,
        args: Vec<TypeRefId>,
    },
    Nullable(TypeRefId),
    Function {
        params: Vec<TypeRefId>,
        ret: TypeRefId,
    },
    Missing,
}

/// A block of statements with its [`BlockRole`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Block {
    pub stmts: Vec<StmtId>,
    pub role: BlockRole,
}

/// The `else` branch of an `if` statement (`docs/design.md:28884`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ElseBranch {
    Block(BlockId),
    ElseIf(StmtId),
}

/// One entry in a `head { ... }` block.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct HeadEntry {
    pub key: Name,
    pub value: ExprId,
}

/// Position-free reference to a `style { ... }` block (its CSS is queried via `style_css`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct StyleRef {
    pub index: u32,
}

/// One HIR statement (`docs/design.md:28798-28816`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Stmt {
    Value {
        kind: ValueKind,
        ty: TypeRefId,
        local: LocalId,
        init: Option<ExprId>,
    },
    Ref {
        ty: TypeRefId,
        local: LocalId,
    },
    Mount {
        ty: TypeRefId,
        local: LocalId,
        init: ExprId,
        cleanup: Option<BlockId>,
    },
    Effect {
        block: BlockId,
        cleanup: Option<BlockId>,
    },
    Function(InnerBodyId),
    Assign {
        target: ExprId,
        op: AssignOp,
        value: ExprId,
    },
    Expr(ExprId),
    If {
        cond: ExprId,
        then_block: BlockId,
        else_branch: Option<ElseBranch>,
    },
    For {
        local: LocalId,
        ty: TypeRefId,
        items: ExprId,
        key: Option<ExprId>,
        body: BlockId,
    },
    While {
        cond: ExprId,
        body: BlockId,
    },
    Return(Option<ExprId>),
    Break,
    Continue,
    AfterResponse(BlockId),
    Markup(ElementId),
    Head(Vec<HeadEntry>),
    Style(StyleId),
    Assert(ExprId),
    Mock {
        target: Path,
        value: ExprId,
    },
    Provide(ExprId),
    Catch {
        error_local: Option<LocalId>,
        retry_local: Option<LocalId>,
        block: BlockId,
    },
    Missing,
}

/// One argument in a call or attribute argument list.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CallArg {
    pub name: Option<Name>,
    pub value: ExprId,
}

/// One part of a string literal (plain text or `${expr}` interpolation).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum StrPart {
    Text(String),
    Interp(ExprId),
}

/// One arm of a `match` or `@match` expression.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct MatchArm {
    pub pat: PatId,
    pub body: MatchArmBody,
}

/// Body of a `match` arm (either a single expression or a block).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum MatchArmBody {
    Expr(ExprId),
    Block(BlockId),
}

/// One HIR expression (`docs/design.md:28818-28840`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Expr {
    Missing,
    Path(Path),
    Lit(Literal),
    Call {
        callee: ExprId,
        type_args: Vec<TypeRefId>,
        args: Vec<CallArg>,
    },
    Field {
        base: ExprId,
        name: Name,
        optional: bool,
    },
    Index {
        base: ExprId,
        index: ExprId,
    },
    Unary {
        op: UnaryOp,
        operand: ExprId,
    },
    Binary {
        op: BinaryOp,
        lhs: ExprId,
        rhs: ExprId,
    },
    Is {
        value: ExprId,
        target: TypeRefId,
    },
    Try(ExprId),
    If {
        cond: ExprId,
        then_expr: ExprId,
        else_expr: ExprId,
    },
    Match {
        value: ExprId,
        arms: Vec<MatchArm>,
        role: BlockRole,
    },
    Lambda(InnerBodyId),
    Block(BlockId),
    List(Vec<ExprId>),
    Map(Vec<(ExprId, ExprId)>),
    EmptyBraces,
    Record {
        ty: TypeRefId,
        fields: Vec<(Name, ExprId)>,
    },
    Braces(Vec<(Name, ExprId)>),
    Str {
        parts: Vec<StrPart>,
        tag: Option<ExprId>,
    },
    Element(ElementId),
    Timer {
        kind: TimerKind,
        arg: Option<ExprId>,
        param: Option<(LocalId, TypeRefId)>,
        block: BlockId,
    },
    Raise(Option<ExprId>),
    NotFound,
    Nothing,
    Null,
    SelfValue,
}

/// One HIR pattern (`docs/design.md:28842-28851`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Pat {
    Missing,
    Wildcard,
    Bind(LocalId),
    Typed { ty: TypeRefId, local: LocalId },
    Case { path: Path, args: Vec<PatId> },
    Lit(Literal),
    Null,
    Or(Vec<PatId>),
}

/// Prefix category of a markup attribute (`docs/design.md:28862`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AttrPrefix {
    Plain,
    On,
    Class,
    Style,
}

/// One piece of an attribute string value with `@{ }` holes.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum AttrPart {
    Text(String),
    Hole(ExprId),
}

/// Value form of a markup attribute.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum AttrValue {
    Bare,
    Text(String),
    TextWithHoles(Vec<AttrPart>),
    Value(ExprId),
    Missing,
}

/// One sorted markup attribute (`on:`, `class:`, `style:`, or plain).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Attr {
    pub prefix: AttrPrefix,
    pub name: Name,
    pub value: AttrValue,
}

/// One child inside an HTML/component element's content.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum MarkupChild {
    Element(ElementId),
    Text(String),
    Insertion(ExprId),
    Stmt(StmtId),
}

/// One markup element in the `elements` arena (`docs/design.md:28892`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Element {
    pub tag: Name,
    pub is_component: bool,
    pub self_closing: bool,
    pub attrs: Vec<Attr>,
    pub children: Vec<MarkupChild>,
}

/// Whether an inner body is a nested named `function` or a lambda expression.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum InnerBodyOrigin {
    NestedFunction { is_void: bool },
    Lambda,
    EventHandlerLambda,
}

/// A nested function or lambda inside a [`Body`] (`docs/design.md:28792`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct InnerBody {
    pub name: Option<Name>,
    pub local: Option<LocalId>,
    pub origin: InnerBodyOrigin,
    pub params: Vec<(LocalId, TypeRefId)>,
    pub return_type: Option<TypeRefId>,
    pub block: BlockId,
}

/// Position-free diagnostic emitted during body lowering (e.g. `S030` multi-line string dedent).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct BodyDiagnostic {
    pub code: Code,
    pub expr: ExprId,
    pub args: Vec<DiagArg>,
}

/// Position-free signature-code entries attached to a signature body (`docs/design.md:28908-28920`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct SignatureEntries {
    pub attr_args: Vec<(Name, Vec<CallArg>)>,
    pub param_defaults: Vec<(LocalId, ExprId)>,
    pub field_defaults: Vec<(LocalId, ExprId)>,
    pub field_attr_args: Vec<(Name, Name, Vec<CallArg>)>,
}

/// Complete, position-free HIR for one declaration's body (or signature body).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Body {
    pub exprs: Arena<Expr>,
    pub pats: Arena<Pat>,
    pub stmts: Arena<Stmt>,
    pub types: Arena<TypeRef>,
    pub blocks: Arena<Block>,
    pub elements: Arena<Element>,
    pub locals: Arena<Local>,
    pub inner: Arena<InnerBody>,
    pub styles: Arena<StyleRef>,
    pub params: Vec<(LocalId, TypeRefId)>,
    pub type_params: Vec<Name>,
    pub root: BlockId,
    pub signature_entries: SignatureEntries,
    pub diagnostics: Vec<BodyDiagnostic>,
}

impl Body {
    /// Creates an empty [`Body`] and [`BodySourceMap`] pair (used when a queried item no longer exists).
    #[must_use]
    pub fn empty_pair() -> (Self, BodySourceMap) {
        let mut blocks = Arena::new();
        let root = blocks.alloc(Block {
            stmts: Vec::new(),
            role: BlockRole::Unused,
        });
        (
            Self {
                exprs: Arena::new(),
                pats: Arena::new(),
                stmts: Arena::new(),
                types: Arena::new(),
                blocks,
                elements: Arena::new(),
                locals: Arena::new(),
                inner: Arena::new(),
                styles: Arena::new(),
                params: Vec::new(),
                type_params: Vec::new(),
                root,
                signature_entries: SignatureEntries::default(),
                diagnostics: Vec::new(),
            },
            BodySourceMap::default(),
        )
    }
}

/// Side table mapping every [`Body`] arena ID to its CST [`SyntaxNodePtr`] and back
/// (`docs/design.md:28925, 28980-28991`).
///
/// Kept completely separate from [`Body`] so comment/whitespace edits only change
/// `BodySourceMap`, while `Body` backdates cleanly!
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BodySourceMap {
    pub expr_map: BTreeMap<ExprId, SyntaxNodePtr>,
    pub pat_map: BTreeMap<PatId, SyntaxNodePtr>,
    pub stmt_map: BTreeMap<StmtId, SyntaxNodePtr>,
    pub type_map: BTreeMap<TypeRefId, SyntaxNodePtr>,
    pub block_map: BTreeMap<BlockId, SyntaxNodePtr>,
    pub element_map: BTreeMap<ElementId, SyntaxNodePtr>,
    pub local_map: BTreeMap<LocalId, SyntaxNodePtr>,
    pub inner_map: BTreeMap<InnerBodyId, SyntaxNodePtr>,
    pub style_map: BTreeMap<StyleId, SyntaxNodePtr>,
}

impl BodySourceMap {
    /// Looks up the `ExprId` corresponding to a CST [`SyntaxNodePtr`].
    #[must_use]
    pub fn expr_for_ptr(&self, ptr: SyntaxNodePtr) -> Option<ExprId> {
        self.expr_map
            .iter()
            .find(|&(_, &p)| p == ptr)
            .map(|(&id, _)| id)
    }

    /// Looks up the `ElementId` corresponding to a CST [`SyntaxNodePtr`].
    #[must_use]
    pub fn element_for_ptr(&self, ptr: SyntaxNodePtr) -> Option<ElementId> {
        self.element_map
            .iter()
            .find(|&(_, &p)| p == ptr)
            .map(|(&id, _)| id)
    }
}
