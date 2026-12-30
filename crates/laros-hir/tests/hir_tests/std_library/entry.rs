//! One function or fact of the standard library, as a table of the spec or a library file has it, and when
//! the two are the same.

use std::fmt;

use laros_hir::Expr;

/// A function or a fact. A type that a table leaves out is `None`, and fits every type.
#[derive(Debug, Clone, Default)]
pub(super) struct Entry {
    /// For one of the spec, its chapter and its text: "1.4 `T? find(test)`".
    pub(super) row: String,
    /// What it's found through: `List`, `T?` for every `T?`, nothing for what's called by its name alone.
    pub(super) owner: String,
    /// The type of the value it's called on, like `List<T>`; `None` when it's called on no value.
    pub(super) receiver: Option<String>,
    pub(super) name: String,
    /// The type parameters that no argument tells, so a call writes them: the `T` of `json.parse<T>(text)`.
    pub(super) type_args: String,
    pub(super) returns: Option<String>,
    /// `None` for a fact.
    pub(super) params: Option<Vec<Param>>,
    /// What it takes any number of: the `T items…` of `Set(T items…)`. In `math.max(a, b, …)` they're like the last
    /// parameter, and have no name.
    pub(super) takes_many: Option<Param>,
    /// The name that changes a `mut`: `append` for `appended`.
    pub(super) updates: Option<String>,
    /// What its `where` asks of a type parameter: `T is Comparable`.
    pub(super) asks: Option<String>,
    /// Whether the spec says that it runs on a server only.
    pub(super) is_for_servers: bool,
    /// Whether the spec says that it's a tool of the tests.
    pub(super) is_for_tests: bool,
}

#[derive(Debug, Clone, Default)]
pub(super) struct Param {
    pub(super) name: String,
    /// A callback's is `(T a, T b) => number`.
    pub(super) ty: Option<String>,
    pub(super) default: Option<Expr>,
    /// Whether it's a callback that takes the position, too.
    pub(super) takes_the_position: bool,
}

/// Whether `ty` is the type that the spec `says`. One without its arguments, as in "Members of `Result`", is
/// the type with them.
fn is_type(says: Option<&str>, ty: Option<&str>) -> bool {
    let without_arguments = ty.and_then(|ty| ty.split('<').next());
    says.is_none() || says == ty || says == without_arguments
}

impl Entry {
    /// Whether the table leaves out a type of it.
    pub(super) fn is_open(&self) -> bool {
        let mut params = self.params.iter().flatten();
        self.returns.is_none() || params.any(|param| param.ty.is_none())
    }

    /// Whether the table has its name alone, like `Duration.parse` or `math.pi`.
    fn is_a_name(&self) -> bool {
        self.receiver.is_none() && self.returns.is_none() && self.params.is_none()
    }

    /// Whether this one, of the spec, says what a library file has `declared`.
    pub(super) fn fits(&self, declared: &Self) -> bool {
        if self.is_a_name() {
            return self.name == declared.name;
        }
        let params = self.params.iter().flatten();
        let mut params = params.zip(declared.params.iter().flatten());
        self.name == declared.name
            && self.receiver.is_some() == declared.receiver.is_some()
            && is_type(self.receiver.as_deref(), declared.receiver.as_deref())
            && self.returns_what(declared)
            && self.type_args == declared.type_args
            && match (&self.takes_many, &declared.takes_many) {
                (None, None) => true,
                (Some(many), Some(declared)) => many.name == "…" || many.fits(declared),
                (None, Some(_)) | (Some(_), None) => false,
            }
            && self.updates == declared.updates
            && self.asks == declared.asks
            && self.params.as_ref().map(Vec::len) == declared.params.as_ref().map(Vec::len)
            && params.all(|(param, declared)| param.fits(declared))
    }

    /// Whether it gives what's `declared`. A call that waits is an `Async` in a library file, and a server has its
    /// `Result`, so that's what the spec says of `push.send`.
    fn returns_what(&self, declared: &Self) -> bool {
        let gives = declared.returns.as_deref();
        let waited_for = gives.and_then(|it| it.strip_prefix("Async"));
        let waited_for = waited_for.filter(|_| self.is_for_servers);
        let waited_for = waited_for.map(|of| format!("Result{of}"));
        let says = self.returns.as_deref();
        is_type(says, gives) || is_type(says, waited_for.as_deref())
    }

    /// It for one of the types that its row says in words: on a list of `ty`, or with a first argument of it.
    pub(super) fn for_type(mut self, ty: &str) -> Self {
        if self.receiver.is_some() {
            self.receiver = Some(format!("{}<{ty}>", self.owner));
            return self.with_type("T", ty);
        }
        let first = self.params.iter_mut().flatten().next();
        first.expect("a parameter").ty = Some(ty.to_owned());
        self
    }

    /// It with the type `to` where its type is `from`, and `to?` where it's `from?`.
    pub(super) fn with_type(mut self, from: &str, to: &str) -> Self {
        let params = self.params.iter_mut().flatten().map(|it| &mut it.ty);
        for ty in params.chain([&mut self.returns]).flatten() {
            match ty.strip_prefix(from) {
                Some("") => to.clone_into(ty),
                Some("?") => *ty = format!("{to}?"),
                _ => {}
            }
        }
        self
    }
}

impl Param {
    fn fits(&self, declared: &Self) -> bool {
        // A callback's type, where the table has it, says all that it takes.
        let takes = self.ty.is_some() || self.takes_the_position == declared.takes_the_position;
        takes
            && self.name == declared.name
            && self.default == declared.default
            && is_type(self.ty.as_deref(), declared.ty.as_deref())
    }
}

/// All of it in a line, with a `…` for each type that's left out.
impl fmt::Display for Entry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let said = |before: &str, it: &Option<String>| match it {
            Some(it) => format!("{before}{it}"),
            None => String::new(),
        };
        let params = self.params.as_ref().map(|params| {
            let mut params: Vec<String> = params.iter().map(ToString::to_string).collect();
            params.extend(self.takes_many.iter().map(|many| format!("{many}…")));
            format!("({})", params.join(", "))
        });
        let returns = self.returns.as_deref().unwrap_or("…");
        write!(f, "{returns} {}{}", self.name, params.unwrap_or_default())?;
        f.write_str(&said(" on a ", &self.receiver))?;
        f.write_str(&said(", updating as ", &self.updates))?;
        f.write_str(&said(" where ", &self.asks))?;
        let type_args = Some(&self.type_args).filter(|it| !it.is_empty());
        f.write_str(&said(", called with a written ", &type_args.cloned()))
    }
}

impl fmt::Display for Param {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let left_out = ["…", "(…, number position) => …"][usize::from(self.takes_the_position)];
        write!(
            f,
            "{} {}",
            self.ty.as_deref().unwrap_or(left_out),
            self.name
        )?;
        match &self.default {
            Some(default) => write!(f, " = {default:?}"),
            None => Ok(()),
        }
    }
}
