//! The settings of `app.config.lr`: the [table](SETTINGS) of all of them, and the check that a config
//! is written as it says (API reference → 17. Configuration, setting by setting).

mod check;
mod table;
mod written;

pub use check::{ConfigCheck, check_config};
pub use table::SETTINGS;

/// One setting, or one field or argument of a built-in value that a setting takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SettingRow {
    /// What it's written in: `config`, a setting's own block, or a value like `Destination` or `Node`.
    pub block: &'static str,
    pub name: &'static str,
    pub takes: Takes,
    pub default: Default,
    pub status: Status,
    /// What an `env` variable is declared as to be its value, like `public string`. `None` where none
    /// can be.
    pub env: Option<&'static str>,
    /// How it's written, from the top of `config`.
    pub example: &'static str,
    /// What it's for, in a sentence.
    pub about: &'static str,
    /// What other tools call it.
    pub elsewhere: &'static [&'static str],
}

/// What a setting is when it isn't written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Default {
    /// Its block needs it.
    Required,
    /// A call needs it, and writes it first, without its name: the address of `Redis(…)`.
    Leading,
    /// This value, as Laros writes it.
    Is(&'static str),
    /// No value: its row in the documentation says what that means.
    Nothing,
}

/// Whether a setting is in the first version of Laros.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    V1,
    Later,
}

/// What may be written for a setting.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Takes {
    /// A block of settings, whose rows stand under its name.
    Block,
    /// A block in which you choose the names, and each takes this: `redirects { "/old": "/new" }`.
    WithNames(&'static Self),
    /// The block of `env`.
    EnvBlock,
    Boolean,
    /// A whole number, from the first to the second, or with no upper limit.
    Whole(u32, Option<u32>),
    /// A length of time from this many milliseconds, which are written like that.
    Lasting(u32, &'static str),
    Size,
    Percent,
    Null,
    /// One of these built-in values, as they're shown: one with a `(…)` takes settings of its own,
    /// whose rows stand under its name.
    OneOf(&'static [&'static str]),
    /// This built-in record, whose rows stand under its name.
    Record(&'static str),
    /// Either of two.
    Or(&'static Self, &'static Self),
    /// A list of this, and how the list is called in a message.
    List(&'static Self, &'static str),
    /// A map from names to reasons.
    Reasons,
    Text,
    /// Text of at most this many characters.
    TextUpTo(usize),
    /// A path in the app, like `/login`.
    Path,
    /// A path in the app, or an address with a scheme.
    Link,
    /// The path of a file in the project, from its root.
    ProjectPath,
    /// An `https://` address with no path.
    Address,
    /// An address with a scheme, and maybe a path, but no query and no password.
    Url,
    /// The address of a Redis server. One with a user name or a password in it comes from `env`.
    StoreAddress,
    /// A host with a scheme and maybe `*.` before it, or a text that starts with one of these.
    Host(&'static [&'static str]),
    /// A `mailto:` or an `https:` address.
    Contact,
    /// A language's tag, like `en-US`.
    Language,
    Colour,
    /// An imported image.
    Image,
    /// What only a variable of `env` holds.
    Key,
    /// The name of one of the config's `destinations`.
    DestinationName,
    /// What Vite's plugins give, which no one but Vite can check.
    Plugins,
    /// Nothing more: a value of its own, like `Netlify`.
    Case,
    /// Nothing more, for a host whose runtime isn't Node.
    OwnRuntime,
}

impl SettingRow {
    /// The rows of `block`, in the table's order.
    pub fn of_block(block: &str) -> impl Iterator<Item = &'static Self> {
        SETTINGS.iter().filter(move |row| row.block == block)
    }

    /// The row of `name` in `block`.
    #[must_use]
    pub fn find(block: &str, name: &str) -> Option<&'static Self> {
        Self::of_block(block).find(|row| row.name == name)
    }

    #[must_use]
    pub fn is_later(&self) -> bool {
        self.status == Status::Later
    }
}

impl Takes {
    /// Says what it is after "takes", for a setting whose variable is declared as `env`.
    #[must_use]
    pub fn words(self, env: Option<&str>) -> String {
        match self {
            Self::Block | Self::WithNames(_) | Self::EnvBlock => "a block, with no `:`".to_owned(),
            Self::Boolean => "`true` or `false`".to_owned(),
            Self::Whole(from, None) => format!("a whole number from {from}"),
            Self::Whole(from, Some(to)) => format!("a whole number from {from} to {to}"),
            Self::Lasting(_, from) => format!("a length of time from `{from}`"),
            Self::Size => "a size, like `64MB`".to_owned(),
            Self::Percent => "a percentage from `0pct` to `100pct`".to_owned(),
            Self::Null => "`null`".to_owned(),
            Self::OneOf(cases) => any_of(cases.iter().map(|case| format!("`{case}`"))),
            Self::Record(ty) => {
                let starts_with_a_vowel = ty.starts_with(['A', 'E', 'I', 'O', 'U']);
                let article = if starts_with_a_vowel { "an" } else { "a" };
                format!("{article} `{ty} {{ … }}`")
            }
            Self::Or(one, other) => format!("{}, or {}", one.words(env), other.words(env)),
            Self::List(_, words) => words.to_owned(),
            Self::Reasons => "names and reasons in braces, after a `:`".to_owned(),
            Self::Text => "text in quotes".to_owned(),
            Self::TextUpTo(most) => format!("text of at most {most} characters"),
            Self::Path => "a path in quotes that starts with `/`".to_owned(),
            Self::Link => "a path that starts with `/`, or a full address, in quotes".to_owned(),
            Self::ProjectPath => "a path in the project".to_owned(),
            Self::Address => "an `https://` address with no path".to_owned(),
            Self::Url => {
                "an address with its scheme, like `https://`, and with no query or password"
                    .to_owned()
            }
            Self::StoreAddress => {
                "an address like `\"redis://localhost:6379\"`; one with a password goes in `env`, `@masked`"
                    .to_owned()
            }
            Self::Host(_) => "a host with a scheme and no path".to_owned(),
            Self::Contact => "a `mailto:` or `https:` address".to_owned(),
            Self::Language => "a language's tag, like `\"en\"` or `\"en-US\"`".to_owned(),
            Self::Colour => "a CSS colour in quotes".to_owned(),
            Self::Image => {
                "an imported image, like `import appIcon from \"./app-icon.png\"`".to_owned()
            }
            Self::Key => format!("a `{}` variable from `env`", env.unwrap_or("string")),
            Self::DestinationName => "the name of one of your `destinations`".to_owned(),
            Self::Plugins => "a list of plugins".to_owned(),
            Self::Case | Self::OwnRuntime => "nothing".to_owned(),
        }
    }
}

/// The `items` with an "or" before the last.
fn any_of(items: impl Iterator<Item = String>) -> String {
    let mut items: Vec<String> = items.collect();
    let last = items.pop().unwrap_or_default();
    if items.is_empty() {
        last
    } else {
        format!("{} or {last}", items.join(", "))
    }
}
