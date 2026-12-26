//! Where a word of the table stands.

use crate::Code;

/// Where a word of the table stands. The same word may mean something else in another place, so a row is
/// for one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Place {
    /// Where a value goes, called or not.
    Name,
    /// Where a function is called. By itself, `len` or `range` may be a variable that nobody declared.
    CalledName,
    /// One of Laros's own words, called as if it were a function: `effect(() => { … })`.
    CalledWord,
    /// Alone on its line.
    Line,
    /// Before a string, as its tag.
    Tag,
    /// The name of an element.
    Element,
    /// Behind `is`, where a type goes.
    BehindIs,
    Type,
    /// Behind a type: `string[]`.
    BehindType,
    /// At the start of a statement.
    Statement,
    /// At the start of a declaration.
    Declaration,
    /// At the start of an arm of a `match`.
    Arm,
    Import,
    /// The path of an import, of a package that nobody needs.
    Package,
    /// At the top of a file.
    Top,
    /// Before a value, or in its place: `new Date()`, `$state(0)`.
    Before,
    /// Between two values: `a === b`.
    Between,
    /// Behind a value: `count++`.
    Behind,
    /// Before what a lambda or an arm of a `match` gives, where `=>` goes.
    Lambda,
    /// Before an item of a list.
    List,
    /// Before a field of a record.
    Record,
    /// Before an argument of a call.
    Call,
    /// The name of a parameter.
    Parameter,
    /// A word behind an `@` in markup, or a tag with no name.
    MarkupWord,
    /// In the text of a page.
    PageText,
    Attribute,
    /// Behind a number.
    Unit,
    /// At the start of a comment.
    Comment,
}

impl Place {
    /// Its name in the tests' data.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Name => "name",
            Self::CalledName => "called name",
            Self::CalledWord => "called word",
            Self::Line => "line",
            Self::Tag => "tag",
            Self::Element => "element",
            Self::BehindIs => "behind is",
            Self::Type => "type",
            Self::BehindType => "behind type",
            Self::Statement => "statement",
            Self::Declaration => "declaration",
            Self::Arm => "arm",
            Self::Import | Self::Package => "import",
            Self::Top => "top",
            Self::Before => "before",
            Self::Between => "between",
            Self::Behind => "behind",
            Self::Lambda => "lambda",
            Self::List => "list",
            Self::Record => "record",
            Self::Call => "call",
            Self::Parameter => "parameter",
            Self::MarkupWord => "markup word",
            Self::PageText => "page text",
            Self::Attribute => "attribute",
            Self::Unit => "unit",
            Self::Comment => "comment",
        }
    }

    /// How a page about a word says which of its places is meant.
    pub(super) const fn heading(self) -> &'static str {
        match self {
            Self::Name => "As a value",
            Self::CalledName | Self::CalledWord => "As a function",
            Self::Line => "On a line of its own",
            Self::Tag => "Before a string",
            Self::Element => "As an element",
            Self::BehindIs => "Behind `is`",
            Self::Type => "As a type",
            Self::BehindType => "Behind a type",
            Self::Statement => "At the start of a statement",
            Self::Declaration => "At the start of a declaration",
            Self::Arm => "In a `match`",
            Self::Import | Self::Package => "In an import",
            Self::Top => "At the top of a file",
            Self::Before => "Before a value",
            Self::Between => "Between two values",
            Self::Behind => "Behind a value",
            Self::Lambda => "In a lambda or a `match`",
            Self::List => "In a list",
            Self::Record => "In a record",
            Self::Call => "In a call",
            Self::Parameter => "As a parameter",
            Self::MarkupWord => "In markup",
            Self::PageText => "In the text of a page",
            Self::Attribute => "As an attribute",
            Self::Unit => "Behind a number",
            Self::Comment => "Before a comment",
        }
    }

    /// The code of an error about a word there.
    #[must_use]
    pub const fn code(self) -> Code {
        match self {
            Self::Name
            | Self::CalledName
            | Self::Line
            | Self::Tag
            | Self::Element
            | Self::BehindIs => Code::F008,
            Self::CalledWord => Code::F056,
            Self::Type => Code::F034,
            Self::Import | Self::Package => Code::F024,
            Self::Parameter => Code::S188,
            Self::BehindType => Code::S152,
            Self::Comment => Code::S003,
            Self::Statement
            | Self::Declaration
            | Self::Arm
            | Self::Top
            | Self::Before
            | Self::Between
            | Self::Behind
            | Self::Lambda
            | Self::List
            | Self::Record
            | Self::Call
            | Self::MarkupWord
            | Self::Attribute
            | Self::Unit => Code::S159,
            Self::PageText => Code::S191,
        }
    }
}
