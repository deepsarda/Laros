//! Types, patterns and values as the check of a `match` sees them: numbers and lists, without a
//! program behind them.

use std::collections::BTreeMap;
use std::rc::Rc;

/// The values of a type. The types of one check are a list, and name each other by their index.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Values {
    /// They can't be listed, like numbers and texts, or no pattern looks inside.
    Endless,
    Cases {
        cases: Vec<CaseValues>,
        /// Whether an arm that names one of the cases asks for the others too (Patterns → Name
        /// every case).
        name_all: bool,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CaseValues {
    /// The type of each field.
    pub fields: Vec<usize>,
    /// Whether there's a value of this case. One that holds a `never` has none.
    pub exists: bool,
}

/// What a pattern takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Shape {
    /// Whatever comes: `_` or a name.
    Any,
    Case {
        case: usize,
        fields: Vec<Shape>,
    },
    /// One value of a type whose values can't be listed: equal numbers are equal values.
    One(u32),
    /// What one of them takes: nothing, when there's none.
    Or(Vec<Shape>),
}

/// Exactly the values that it says, as far as the arms tell them apart.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Value {
    /// Any value: no arm looks at it.
    Any,
    One(u32),
    Case {
        case: usize,
        fields: Vec<Value>,
    },
    /// Every value of a type whose values can't be listed, but for these.
    AllBut(Rc<[u32]>),
}

/// A case that no arm names at its place, though one names another case there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Caught {
    /// The way to the place from the matched value: a case, and which of its fields.
    pub way: Vec<(usize, usize)>,
    pub case: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Coverage {
    /// The values that no arm takes, each in one of these, in the order of the cases.
    pub left_out: Vec<Value>,
    /// The arms that never take a value.
    pub never_match: Vec<usize>,
    /// By arm, the unnamed cases of the values it takes, in the order of the cases.
    pub caught: BTreeMap<usize, Vec<Caught>>,
}
