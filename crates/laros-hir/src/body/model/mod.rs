//! Position-free HIR data structures for [`Body`] and [`BodySourceMap`].

use laros_base::{Idx, Name};

use crate::item_tree::SettingKey;
use crate::literal::Literal;

mod body;
mod config;
mod markup;
mod operators;
mod signature;
mod source_map;
mod written_type;

pub use body::{Body, BodyDiagnostic, InnerBody, InnerBodyOrigin};
pub use markup::{Attr, AttrPrefix, AttrValue, Element, MarkupChild};
pub use operators::{AssignOp, BinaryOp, UnaryOp};
pub use signature::{
    AttrArgs, ClauseTypes, ConstraintTypes, EnvAttrArgs, MemberAttrArgs, MemberTypes,
    SignatureEntries, SignatureTypes, UnionAttrArgs,
};
pub use source_map::BodySourceMap;

pub type ExprId = Idx<Expr>;
pub type PatId = Idx<Pat>;
pub type StmtId = Idx<Stmt>;
pub type TypeRefId = Idx<TypeRef>;
pub type BlockId = Idx<Block>;
pub type ElementId = Idx<Element>;
pub type LocalId = Idx<Local>;
pub type InnerBodyId = Idx<InnerBody>;
pub type StyleId = Idx<StyleRef>;

/// Role of a block, determined purely by its syntactic position (Compiler → 10. The front end →
/// Bodies, "A block's role, by where it sits"). A statement takes the role of its place: its
/// block's role when it's the block's last statement or the block produces markup, and
/// `Unused` before that.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BlockRole {
    /// Its value is used: a function's body that returns a value, a branch of an `if` used as
    /// a value.
    Value,
    /// It produces markup: a component's, page's or layout's body, and a branch, arm or `for`
    /// body inside one.
    Markup,
    /// A lambda's body, a block or an expression's place: its value is used only when the
    /// lambda's type returns one, which only type checking knows. Type checking reads it as
    /// `Value` or `Unused`, so the checks that need a used value run there for it.
    Lambda,
    /// Nothing takes its value: a `void` function's body, a loop's body, the branch of an `if`
    /// statement in code.
    Unused,
}

/// Value declaration modifier (Language specification → Declarations → Values; Compiler → 10. The
/// front end → Bodies).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ValueKind {
    Const,
    Mut,
    Derived,
    Source,
    UrlMut,
    LocalMut,
}

/// Timer expression kind (Compiler → 10. The front end → Bodies).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TimerKind {
    After,
    Every,
    EveryFrame,
}

/// How a local variable was introduced.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum LocalOrigin {
    Param,
    /// A parameter lost to an error, like the `{ id }` of `f({ id }: Props, number n)`. It keeps
    /// its place in its list, since arguments go to parameters by place, with a missing name and
    /// a [`TypeRef::Missing`]. Nothing else is known of it: it may have had a default, or, as a
    /// `...rest`, have taken any number of arguments. So a call is no second error for what it
    /// gives here or leaves out.
    LostParam {
        /// The names it takes apart, the `id` here. A use of one is no second error either.
        names: Vec<Name>,
    },
    /// A record's or a collection's field, a local of its signature body.
    Field,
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

impl Local {
    /// The names that it takes apart, for a [lost parameter](LocalOrigin::LostParam); any other
    /// local is one name.
    pub(crate) fn names_taken_apart(&self) -> &[Name] {
        if let LocalOrigin::LostParam { names } = &self.origin {
            names
        } else {
            &[]
        }
    }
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
    /// A type lost to an error, or that of a declaration which has none.
    Missing,
}

/// A block of statements with its [`BlockRole`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Block {
    pub stmts: Vec<StmtId>,
    pub role: BlockRole,
}

/// The `else` branch of an `if` statement (Compiler → 10. The front end → Bodies).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ElseBranch {
    Block(BlockId),
    ElseIf(StmtId),
}

/// One entry in a `head { ... }` block: `HeadEntry = FieldInit | identifier Call`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum HeadEntry {
    /// A field, like `title: post.title`.
    Field { key: Name, value: ExprId },
    /// A `meta(…)` or `link(…)` line: the call, lowered as the expression it is, so its
    /// callee resolves like any other name.
    Line(ExprId),
}

impl HeadEntry {
    /// The expression the entry computes: a field's value, or a line's call.
    #[must_use]
    pub fn value(&self) -> ExprId {
        match self {
            Self::Field { value, .. } | Self::Line(value) => *value,
        }
    }
}

/// A `style { ... }` block. It holds nothing: its [`StyleId`] names it, its CSS is queried with
/// `style_css`, and [`BodySourceMap::style_map`] finds its node.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct StyleRef;

/// One HIR statement (Compiler → 10. The front end → Bodies).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Stmt {
    Value {
        /// Its attributes, whose arguments are read when it's compiled, never run.
        attr_args: Vec<AttrArgs>,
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
    /// `mock target => value`: `target` is the value the mock replaces, `f` or `db.file.f`, a
    /// path and a field for each `.`.
    Mock {
        target: ExprId,
        value: ExprId,
    },
    Provide(ExprId),
    /// A setting of a `config`: `publicUrl: "/a"`, or a block of them, `images { … }`.
    /// [`Body::setting`] finds one by its name.
    Setting {
        key: SettingKey,
        /// Its value: [`Expr::Missing`] for one that isn't written, and `None` for a block, which
        /// has none.
        value: Option<ExprId>,
        /// What a block holds: the settings in it, and the defaults of an `env` in it.
        nested: Vec<StmtId>,
    },
    /// The default of an `env` entry of a `config`, by the entry's name: `"x"` of
    /// `string A = "x"`. An entry that has none is only in the config's signature.
    EnvDefault {
        name: Name,
        value: ExprId,
    },
    Catch {
        error_local: Option<LocalId>,
        retry_local: Option<LocalId>,
        block: BlockId,
    },
    /// A declaration the grammar refuses here, like `enum Color { … }` or a `record` in a body,
    /// by the names it would have declared in the block. The syntax error there is the only one,
    /// so a use of one of them that's found nowhere else is `Unknown`, with no error of its own.
    Refused(Vec<Name>),
    Missing,
}

/// One argument in a call or attribute argument list. One lost to an error, like the `...rest` of
/// `save(...rest, todo)`, has the missing name and the value [`Expr::Missing`]. It may have stood for several,
/// so the places of the ones behind it aren't certain.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CallArg {
    pub name: Option<Name>,
    pub value: ExprId,
}

impl CallArg {
    /// Whether an error took it out.
    #[must_use]
    pub fn is_lost(&self) -> bool {
        self.name.as_ref().is_some_and(Name::is_missing)
    }
}

/// One part of a string or of an attribute's text (plain text or `@{expr}` interpolation).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum StrPart {
    Text(String),
    Interp(ExprId),
}

/// One arm of a `match` or `@match` expression. The last one has a missing pattern and a missing value
/// where an error may have taken arms out, like the second one of `{ Free => "a"; Pro -> "b" }` and those behind
/// it, so that a check doesn't report them as left out.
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

/// What stands in front of the `:` of an entry in braces.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum MapKey {
    /// A bare name, which is a field's and never a variable's: the `id` of `{ id: 1 }`.
    Name(Name),
    /// Any other key, a map's: `"a"`, `Color.Red`, or `(id)` for a variable's value.
    Value(ExprId),
}

impl MapKey {
    #[must_use]
    pub const fn is_name(&self) -> bool {
        matches!(self, Self::Name(_))
    }
}

/// One HIR expression (Compiler → 10. The front end → Bodies).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Expr {
    /// A value lost to an error. A part of a list, a map, a record or braces that was lost as a whole, like
    /// the `...todo` of `Todo { ...todo, done: true }`, is `Missing`, with the missing name where parts have
    /// names. It may have stood for several, so what isn't there may be what was lost.
    Missing,
    /// A declaration where a value stands, like `let user = find()` in an `if`'s condition or
    /// `user := find()` in any value: the names it would have declared, and its value. As with
    /// [`Stmt::Refused`], the syntax error there is the only one, so a use of one of them from
    /// here on is no second one.
    Refused {
        names: Vec<Name>,
        value: ExprId,
    },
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
    /// Parentheses that end a chain with a `?.` or a `?` in it, where a member, a call, an index or a
    /// postfix `?` follows: the `(a?.b)` of `(a?.b).c`, and the `(a()?)` of `(a()?).c`. In `a?.b.c`, a
    /// `null` before the `?.` skips `.c` too, and here it doesn't (Language specification → Expressions →
    /// Member access and indexing, rule 2). Behind a `?`, nothing goes on without them (Errors → The ?
    /// operator, rule 9). No other parentheses are kept: they change nothing.
    ChainEnd(ExprId),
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
    /// Braces with entries in them: a map, or the fields of an npm package's object or of a form's
    /// start. Only the expected type tells which (Language specification → Expressions → Literals).
    Map(Vec<(MapKey, ExprId)>),
    EmptyBraces,
    Record {
        ty: TypeRefId,
        fields: Vec<(Name, ExprId)>,
    },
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

/// One HIR pattern (Compiler → 10. The front end → Bodies).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Pat {
    Missing,
    Wildcard,
    Bind(LocalId),
    Typed {
        ty: TypeRefId,
        local: LocalId,
    },
    /// `Circle(r)`, or `Circle` alone, without `args`, which takes the case whatever it holds.
    Case {
        path: Path,
        args: Option<Vec<PatId>>,
    },
    Lit(Literal),
    Null,
    Or(Vec<PatId>),
}

impl Pat {
    /// The patterns in its parentheses, or the sides of its `|`.
    #[must_use]
    pub fn inside(&self) -> &[PatId] {
        match self {
            Self::Case { args, .. } => args.as_deref().unwrap_or_default(),
            Self::Or(sides) => sides,
            Self::Missing
            | Self::Wildcard
            | Self::Bind(_)
            | Self::Typed { .. }
            | Self::Lit(_)
            | Self::Null => &[],
        }
    }
}
