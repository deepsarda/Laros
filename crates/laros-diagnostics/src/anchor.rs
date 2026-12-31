//! Where a diagnostic points (Compiler → 12. Diagnostics → Anchors: where a diagnostic points).
//!
//! An anchor names the spot by id: a declaration by its [`ItemKey`], an import by its
//! [`ImportKey`], a node of a body by its arena index. Only [`Anchor::Syntax`] and
//! [`Anchor::Text`] hold a range, for text that has no id to name. Every other anchor becomes a
//! file, line and column only when the list is printed, through [`crate::Locate`], so an answer
//! that holds a diagnostic comes out equal after an edit that only moves code.

use laros_base::{FilePath, ImportKey, ItemKey, TextRange};

/// Which part of a declaration an [`Anchor::Item`] points at.
///
/// Each part is counted in written order within its declaration, so its index changes only with
/// the declaration's signature.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ItemPart {
    /// The whole declaration.
    Whole,
    /// The name it declares.
    Name,
    /// The word that says what it is, like `component`, or its name where no such word stands.
    Word,
    /// The `export` or the `expose` before it.
    Sharing,
    /// The same word with the spaces and line breaks after it, up to the next word or comment. An
    /// edit takes them away with it: a blank line left in its place would part the declaration from
    /// the comment above, which is its documentation.
    SharingAndSpace,
    /// Its `n`th parameter, from `0`.
    Param(u32),
    /// Its `n`th field (a record's or a collection's), from `0`.
    Field(u32),
    /// Its own `n`th attribute, from `0`.
    Attr(u32),
    /// The name of its `n`th type parameter, from `0`.
    TypeParam(u32),
    /// The name of its `n`th member (a union's), from `0`: a case's name. All of a case without one.
    Member(u32),
    /// The name of the `field`th field of its `member`th member, a union's case with fields,
    /// each from `0`. All of a field without one.
    MemberField { member: u32, field: u32 },
    /// The name of its `n`th setting (a config's), from `0`, a setting counted before the ones
    /// nested in it.
    Setting(u32),
    /// The `:` after the name of its `n`th setting, counted like [`Self::Setting`].
    SettingColon(u32),
    /// The name of its `n`th `env` entry (a config's), from `0`, across its `env` blocks.
    Env(u32),
    /// The type of its `n`th `env` entry, counted like [`Self::Env`].
    EnvType(u32),
    /// The word `env` before the block that its `n`th `env` entry stands in, counted like
    /// [`Self::Env`].
    EnvBlockOf(u32),
    /// The name of its `n`th group (a `tokens` or `theme` block's), from `0`.
    TokenGroup(u32),
    /// The name of the `token`th token of its `group`th group, each from `0`.
    Token { group: u32, token: u32 },
}

/// Which part of an import an [`Anchor::Import`] points at.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ImportPart {
    /// The whole `import` declaration.
    Whole,
    /// The path it imports, the string after `from`.
    Path,
    /// All that it names: its one name, its `* as` with the name, or its `{ ... }`.
    Names,
    /// Its `n`th name in `{ ... }`, from `0`, with its `as`.
    Specifier(u32),
    /// What its `n`th name in `{ ... }` imports, from `0`: the name or the string before `as`.
    Imported(u32),
}

/// Which of a declaration's two bodies a body anchor is in (The front end → Bodies).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum BodyPart {
    /// The code of its block.
    Block,
    /// Its signature body: its attributes' arguments and its defaults, kept apart from its
    /// block so an edit inside the block never changes them.
    Signature,
}

/// One body of one declaration.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BodyRef {
    pub item: ItemKey,
    pub part: BodyPart,
}

/// A node of a body, by its index in the body's arena of that kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum BodyNode {
    Expr(u32),
    Pat(u32),
    Element(u32),
    /// An element's name in its opening tag, like the `Card` of `<Card title="a">…</Card>`. It's placed
    /// from the element's node.
    ElementName(u32),
    /// An element's name in its closing tag, placed as the one before it is.
    ElementEndName(u32),
    /// An attribute's name in an element's opening tag, counted from `0`, like `onClick` in
    /// `<button onClick=@{save}>`. Placed from the element's recorded attribute names.
    AttrName {
        element: u32,
        attr: u32,
    },
    /// A text between an element's tags, without the white space around it: the child `child` of the
    /// element, counted from `0`.
    Text {
        element: u32,
        child: u32,
    },
    /// A local's declaration: a parameter's, a value's or a binding's name.
    Local(u32),
    /// A type written in the body.
    Type(u32),
    /// One part of the name of a type written in the body, counted from `0`: `Stripe` is part `0`
    /// of `Stripe.Checkout.Session`, and `list` of `list<string>`. A part is a name, not a node of its own, so it's placed
    /// from its type's node when the list is printed.
    TypeSegment {
        ty: u32,
        segment: u32,
    },
    /// A dotted type's name from its start to the part `last`, counted from `0`, without what
    /// follows it: `lib.Box` is the path to part `1` of `lib.Box<string>`.
    TypePath {
        ty: u32,
        last: u32,
    },
    /// A name an expression writes that is no node of its own, counted from `0`: the name after
    /// the `.` of `db.todos`, whose name `1` is the `.` or `?.` itself, a field a record literal
    /// sets, `title` being name `0` of `Todo { title: "Milk" }`, or the name of a call's argument,
    /// `port` being name `1` of `listen(app, port: 1)`. The sign of `a || b` counts as its name `0`, and
    /// all that's behind the `a` as its name `1`. The `?` of `save()?` is its name `0`. It's placed from the expression's node, as a type's part is.
    ExprName {
        expr: u32,
        name: u32,
    },
    /// The name of the field of `head { … }` that this expression is the value of. It's placed from the expression's
    /// node.
    HeadField(u32),
    /// One part of a case pattern's path, counted from `0`: `Circle` is part `1` of
    /// `Shape.Circle(r)`. It's placed from the pattern's node.
    PatSegment {
        pat: u32,
        segment: u32,
    },
    /// A case pattern's path from its start to the part `last`, counted from `0`: `lib.Shape`
    /// is the path to part `1` of `lib.Shape.Circle(r)`. It's placed from the pattern's node.
    PatPath {
        pat: u32,
        last: u32,
    },
    /// The name of the `param`th type parameter, from `0`, of the function declared inside the
    /// body whose index is `function`. It's placed from the function's node.
    TypeParam {
        function: u32,
        param: u32,
    },
    Stmt(u32),
    /// The word that starts a statement, like the `if` of `if (ok) { … }`.
    StmtWord(u32),
    /// A variable's declaration up to its name, without its attributes: `mut number total`. In
    /// `total: number = 4`, where the name comes first, that's the name alone. It's placed from the
    /// statement's node.
    StmtHead(u32),
}

/// Where a diagnostic points.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Anchor {
    /// Text the lexer or the parser couldn't place, or a structural error of the syntax tree. Also the top of
    /// a file, where an edit writes its first import.
    Syntax { file: FilePath, range: TextRange },
    /// Text outside a `.lr` tree: a binding file, Markdown and its frontmatter, a style block's
    /// CSS mapped back into its file.
    Text { file: FilePath, range: TextRange },
    /// A declaration, or a part of its signature.
    Item { item: ItemKey, part: ItemPart },
    /// An import, or a part of it.
    Import { import: ImportKey, part: ImportPart },
    /// A node of one of a declaration's bodies.
    Body { body: BodyRef, node: BodyNode },
    /// A whole file, like a file of a kind in the wrong folder.
    File(FilePath),
    /// Nothing in a file: a project-wide diagnostic.
    Project,
}

impl Anchor {
    /// The file this anchor is in, or `None` for [`Anchor::Project`].
    #[must_use]
    pub fn file(&self) -> Option<&FilePath> {
        match self {
            Self::Syntax { file, .. } | Self::Text { file, .. } | Self::File(file) => Some(file),
            Self::Item { item, .. } => Some(&item.file),
            Self::Import { import, .. } => Some(&import.file),
            Self::Body { body, .. } => Some(&body.item.file),
            Self::Project => None,
        }
    }

    /// The range this anchor holds itself: only a [`Anchor::Syntax`] or [`Anchor::Text`] one
    /// does. Every other anchor's range is found when it's placed.
    #[must_use]
    pub const fn direct_range(&self) -> Option<TextRange> {
        match self {
            Self::Syntax { range, .. } | Self::Text { range, .. } => Some(*range),
            Self::Item { .. }
            | Self::Import { .. }
            | Self::Body { .. }
            | Self::File(_)
            | Self::Project => None,
        }
    }
}
