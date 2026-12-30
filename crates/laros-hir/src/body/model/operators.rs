//! The operators of an assignment and of an expression.

/// Assignment operator (Compiler → 10. The front end → Bodies).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AssignOp {
    Assign,
    AddAssign,
    SubAssign,
    MulAssign,
    DivAssign,
    RemAssign,
}

impl AssignOp {
    /// The operator whose result it assigns: the `+` of `+=`. A plain `=` has none.
    #[must_use]
    pub fn operator(self) -> Option<BinaryOp> {
        match self {
            Self::Assign => None,
            Self::AddAssign => Some(BinaryOp::Add),
            Self::SubAssign => Some(BinaryOp::Sub),
            Self::MulAssign => Some(BinaryOp::Mul),
            Self::DivAssign => Some(BinaryOp::Div),
            Self::RemAssign => Some(BinaryOp::Rem),
        }
    }
}

/// Prefix unary operator (Compiler → 10. The front end → Bodies).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum UnaryOp {
    Not,
    Neg,
    Await,
    /// Refused JS prefix operator (`~`, `++`, `--`) preserved as error recovery.
    Invalid,
}

/// Infix binary operator (Compiler → 10. The front end → Bodies).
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

impl BinaryOp {
    /// How it's written. A refused one has no text.
    #[must_use]
    pub fn text(self) -> &'static str {
        match self {
            Self::Mul => "*",
            Self::Div => "/",
            Self::Rem => "%",
            Self::Add => "+",
            Self::Sub => "-",
            Self::Lt => "<",
            Self::Le => "<=",
            Self::Gt => ">",
            Self::Ge => ">=",
            Self::Eq => "==",
            Self::Ne => "!=",
            Self::And => "&&",
            Self::Or => "||",
            Self::Nullish => "??",
            Self::Invalid => "",
        }
    }
}
