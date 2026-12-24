//! What the writer of a type keeps: the pieces of its text, and what's open around them.

use std::borrow::Cow;

use laros_base::TextRange;

/// A part of what's written, in order.
#[derive(Debug)]
pub(super) struct Piece<'a> {
    /// What stands before it, the last first: a type is known to be a list once it's written.
    pub(super) before: Vec<&'static str>,
    pub(super) text: Cow<'a, str>,
}

/// A type that's written, up to what may still follow it.
#[derive(Debug, Clone, Copy)]
pub(super) struct Written {
    /// Its first piece.
    pub(super) first: usize,
    pub(super) kind: Kind,
    /// Whether it allows `null`. Its `?` is written once nothing more can follow it.
    pub(super) nullable: bool,
}

/// What Laros calls the type before a `<`.
#[derive(Debug, Clone, Copy)]
pub(super) struct Meant {
    pub(super) name: &'static str,
    /// How many type arguments it takes.
    pub(super) args: usize,
    /// Whether it's meant whatever number of them is written.
    pub(super) is_nobodys_own: bool,
    /// Where the other language's name stands.
    pub(super) written: TextRange,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    /// `string`, `number` or `boolean`.
    OfLanguage,
    /// A name alone.
    Name,
    /// `"draft"` or `1`, by its token: the one value TypeScript's type has.
    OneValue(usize),
    Function,
    /// Anything else that a union can have for a member as it is.
    Other,
    /// None that a union can have for a member.
    NoMember,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Bracket {
    /// Outside them all.
    None,
    /// `< >`.
    Angle,
    /// `( )`, or the `< >` of `Readonly<T>`, which says as little.
    Paren,
    /// After a function's `=>`, up to the end of what it stands in.
    Result,
    /// `{ }` or `[ ]`.
    Record,
    /// The `{ }` of `{ [key: string]: number }`, written as the `< >` of a map.
    Keys,
}

/// What's open, and what's written in it since it opened or since its last `,`.
#[derive(Debug)]
pub(super) struct Open<'a> {
    pub(super) bracket: Bracket,
    /// The first piece of the type it's part of.
    pub(super) first: usize,
    /// Where it was opened.
    pub(super) from: usize,
    /// Where the type being written in it starts.
    pub(super) start: Option<usize>,
    /// The types before each `|` there.
    pub(super) members: Vec<Written>,
    /// Whether `null` is one of them.
    pub(super) nullable: bool,
    /// The name TypeScript writes before that type, and whether a `?` follows it.
    pub(super) label: Option<(&'a str, bool)>,
    /// How many types ended in it.
    pub(super) count: usize,
    /// The type before a `<`.
    pub(super) owner: Option<Written>,
    /// What Laros calls that type.
    pub(super) meant: Option<Meant>,
    /// Where the type arguments end that Laros's type takes, once more of them follow: the piece
    /// and the place in the text.
    pub(super) enough: Option<(usize, usize)>,
    /// Whether these are the `< >` of `Readonly<T>`.
    pub(super) is_argument: bool,
    /// The fields of a record.
    pub(super) fields: Vec<String>,
}

impl Open<'_> {
    pub(super) const fn new(bracket: Bracket, first: usize) -> Self {
        Self {
            bracket,
            first,
            from: 0,
            start: None,
            members: Vec::new(),
            nullable: false,
            label: None,
            count: 0,
            owner: None,
            meant: None,
            enough: None,
            is_argument: false,
            fields: Vec::new(),
        }
    }
}
