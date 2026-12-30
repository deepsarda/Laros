//! The settings of `app.config.lr`: the [table](SETTINGS) of all of them, and the check that a config
//! is written as it says (API reference → 17. Configuration, setting by setting).

mod check;
mod explain;
mod table;
mod written;

pub use check::{ConfigCheck, check_config};
pub use explain::explain_setting;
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
    /// A text that Laros fills in: `@{min}` in it is one of the values that it has for the text.
    FilledText,
    /// The value that picks a form of `plural(…)`.
    Count,
    /// Text of at most this many characters.
    TextUpTo(usize),
    /// What Nitro calls a host, or the path of a file for one that it doesn't know.
    Preset,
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
    /// Says what it is after "needs", for a setting whose variable is declared as `env`.
    #[must_use]
    pub fn words(self, env: Option<&str>) -> String {
        let words = match self {
            Self::Block | Self::WithNames(_) | Self::EnvBlock => "a block",
            Self::Boolean => "`true` or `false`",
            Self::Whole(from, None) => return format!("a whole number, {from} or more"),
            Self::Whole(from, Some(to)) => return format!("a whole number from {from} to {to}"),
            Self::Lasting(_, from) => return format!("a length of time, `{from}` or longer"),
            Self::Size => "a size with its unit, for example `64MB`",
            Self::Percent => "a percentage from `0pct` to `100pct`",
            Self::Null => "`null`",
            Self::OneOf(cases) => return any_of(cases.iter().map(|case| format!("`{case}`"))),
            Self::Record(ty) => return format!("the word `{ty}` with braces after it"),
            Self::Or(one, other) => {
                return format!("{}, or {}", one.words(env), other.words(env));
            }
            Self::List(_, words) => words,
            Self::Reasons => "braces with a name and a reason in them, both in quotes",
            Self::Text | Self::FilledText => "text in quotes",
            Self::Count => "the name of a value",
            Self::TextUpTo(most) => return format!("a text of at most {most} characters"),
            Self::Preset => {
                "the name of a Nitro preset, or a path that starts with `./`, in quotes"
            }
            Self::Path => "a path of your app in quotes, and it has to start with `/`",
            Self::Link => "a path that starts with `/`, or a whole address, in quotes",
            Self::ProjectPath => "a path in the project",
            Self::Address => {
                "an address in quotes that starts with `https://` and has no path, or a `public` variable from `env`"
            }
            Self::Url => {
                "an address in quotes that starts with `https://` or the like. It can't have a `?` or a password in it"
            }
            Self::StoreAddress => {
                "a `@masked string` from `env`, for example `env.cacheRedisUrl`. Only an address without a user name and a password can be written here, in quotes"
            }
            Self::Host(_) => "an address in quotes, with its `https://` and no path",
            Self::Contact => {
                "an email address that starts with `mailto:`, or a page that starts with `https://`, in quotes"
            }
            Self::Language => {
                "the short name of a language in quotes, for example `\"en\"` or `\"en-US\"`"
            }
            Self::Colour => "a CSS color in quotes",
            Self::Image => "an imported image, like `import appIcon from \"./app-icon.png\"`",
            Self::Key => {
                let env = env.unwrap_or("string");
                return format!("a variable from `env` that's declared as `{env}`");
            }
            Self::DestinationName => "the name of one of your `destinations`",
            Self::Plugins => "a list of plugins",
            Self::Case => "nothing",
        };
        words.to_owned()
    }
}

/// The `items` with an "or" before the last.
pub(crate) fn any_of(items: impl Iterator<Item = String>) -> String {
    let mut items: Vec<String> = items.collect();
    let last = items.pop().unwrap_or_default();
    if items.is_empty() {
        last
    } else {
        format!("{} or {last}", items.join(", "))
    }
}
