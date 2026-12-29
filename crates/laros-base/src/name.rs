//! Position-free identifier names used in `ItemTree`, HIR, types, and the graph.

use std::borrow::Borrow;
use std::cmp::Ordering;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::sync::Arc;

/// An immutable, position-free identifier string, or the *missing* name that error recovery
/// leaves where a required identifier was not written.
///
/// **Missing is out of band.** A written identifier is never empty, so a missing name is
/// represented by its own variant and every constructor maps the empty string to it. No text a
/// user writes can ever equal a missing name, and [`Name::as_str`] of a missing name is `""`
/// (the one string no written identifier has), which keeps [`Borrow<str>`] lookups consistent
/// with equality, ordering and hashing.
///
/// The representation is private so it can later move to inline small-string storage or
/// interned symbols without breaking callers.
#[derive(Clone)]
pub struct Name(Repr);

#[derive(Clone)]
enum Repr {
    Missing,
    Text(Arc<str>),
}

impl Name {
    /// Text [`fmt::Display`] and [`fmt::Debug`] print for a missing name.
    ///
    /// It is only a rendering: [`Name::new`] of this text is an ordinary, non-missing name.
    pub const MISSING_STR: &'static str = "<missing>";

    /// Creates a new [`Name`] from any string slice. The empty string is the missing name.
    #[must_use]
    pub fn new(text: &str) -> Self {
        if text.is_empty() {
            Self::missing()
        } else {
            Self(Repr::Text(Arc::from(text)))
        }
    }

    /// Returns the [`Name`] representing an identifier that error recovery found missing.
    #[must_use]
    pub const fn missing() -> Self {
        Self(Repr::Missing)
    }

    /// Returns `true` if this is the missing name left by error recovery.
    #[must_use]
    pub const fn is_missing(&self) -> bool {
        matches!(self.0, Repr::Missing)
    }

    /// Returns the identifier text (`""` for a missing name).
    #[must_use]
    pub fn as_str(&self) -> &str {
        match &self.0 {
            Repr::Missing => "",
            Repr::Text(text) => text,
        }
    }

    /// Returns `true` if the name starts with an ASCII uppercase letter (`A`..=`Z`).
    ///
    /// Per `docs/design.md` (Language specification -> Lexical structure),
    /// Laros uses a name's first letter to distinguish type/case names from
    /// value/element names. A missing name is never capitalized.
    #[must_use]
    pub fn is_capitalized(&self) -> bool {
        self.as_str()
            .as_bytes()
            .first()
            .is_some_and(u8::is_ascii_uppercase)
    }
}

// Equality, ordering and hashing all go through `as_str()`, so they agree with the
// `Borrow<str>` implementation below (missing is `""`, which no written name can be).
impl PartialEq for Name {
    fn eq(&self, other: &Self) -> bool {
        self.as_str() == other.as_str()
    }
}

impl Eq for Name {}

impl PartialOrd for Name {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Name {
    fn cmp(&self, other: &Self) -> Ordering {
        self.as_str().cmp(other.as_str())
    }
}

impl Hash for Name {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.as_str().hash(state);
    }
}

impl AsRef<str> for Name {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl Borrow<str> for Name {
    fn borrow(&self) -> &str {
        self.as_str()
    }
}

impl From<&str> for Name {
    fn from(value: &str) -> Self {
        Self::new(value)
    }
}

impl From<String> for Name {
    fn from(value: String) -> Self {
        if value.is_empty() {
            Self::missing()
        } else {
            Self(Repr::Text(Arc::from(value)))
        }
    }
}

impl fmt::Display for Name {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.0 {
            Repr::Missing => f.write_str(Self::MISSING_STR),
            Repr::Text(text) => f.write_str(text),
        }
    }
}

impl fmt::Debug for Name {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.0 {
            Repr::Missing => f.write_str("Name(<missing>)"),
            Repr::Text(text) => f.debug_tuple("Name").field(text).finish(),
        }
    }
}

/// Whether the variable `name` of the environment is called like a secret, `apiKey` as well as `API_KEY`, so it's
/// declared with `@masked`: the names that the lint `unmaskedKey` asks it for (API reference → 20.3
/// Diagnostics → Lints).
#[must_use]
pub fn looks_like_a_secret(name: &str) -> bool {
    let lowercase = name.to_ascii_lowercase();
    ["key", "secret", "token", "password", "passphrase"]
        .iter()
        .any(|word| lowercase.contains(word))
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, HashSet};

    use super::*;

    #[test]
    fn capitalization_checks_first_ascii_byte_only() {
        for capitalized in ["Product", "A", "Z", "A_1"] {
            assert!(
                Name::new(capitalized).is_capitalized(),
                "expected `{capitalized}` to be capitalized"
            );
        }

        // Includes camelCase (`fooBar`), ASCII punctuation adjacent to `A`/`Z`, digits,
        // empty string, and non-ASCII uppercase (`Übung`) to verify ASCII-only first-byte check.
        for not_capitalized in [
            "product", "fooBar", "_Unused", "@foo", "[foo", "0Foo", "", "Übung",
        ] {
            assert!(
                !Name::new(not_capitalized).is_capitalized(),
                "expected `{not_capitalized}` NOT to be capitalized"
            );
        }
    }

    #[test]
    fn conversions_display_hash_and_borrow_preserve_exact_text() {
        let from_new = Name::new("TodoItem");
        let from_str = Name::from("TodoItem");
        let from_string = Name::from(String::from("TodoItem"));

        assert_eq!(from_new.as_str(), "TodoItem");
        assert_eq!(from_str.as_str(), "TodoItem");
        assert_eq!(from_string.as_str(), "TodoItem");
        assert_eq!(from_new.as_ref(), "TodoItem");
        assert_eq!(from_new.to_string(), "TodoItem");
        assert_eq!(from_new, from_str);
        assert_eq!(from_str, from_string);

        let mut set = HashSet::new();
        set.insert(from_new);
        assert!(set.contains("TodoItem"));
        assert!(!set.contains("todoItem"));

        let mut map = BTreeMap::new();
        map.insert(from_str, 7);
        assert_eq!(map.get("TodoItem"), Some(&7));
    }

    #[test]
    fn deterministic_ordering_is_exact_case() {
        let mut names = [
            Name::new("b"),
            Name::new("B"),
            Name::new("a"),
            Name::new("A"),
        ];
        names.sort();
        let strs: Vec<&str> = names.iter().map(Name::as_str).collect();
        assert_eq!(strs, vec!["A", "B", "a", "b"]);
    }

    #[test]
    fn missing_is_out_of_band_empty_text_and_renders_as_missing() {
        let missing = Name::missing();
        assert!(missing.is_missing());
        assert_eq!(missing.as_str(), "");
        assert_eq!(missing.as_ref(), "");
        assert_eq!(missing.to_string(), Name::MISSING_STR);
        assert_eq!(missing.to_string(), "<missing>");
        assert_eq!(format!("{missing:?}"), "Name(<missing>)");
        assert!(!missing.is_capitalized());

        // Every constructor maps the empty string to the missing name.
        assert!(Name::new("").is_missing());
        assert!(Name::from("").is_missing());
        assert!(Name::from(String::new()).is_missing());
        assert_eq!(missing, Name::new(""));

        // `<missing>` is only a rendering: as text, it is an ordinary name.
        let written = Name::new(Name::MISSING_STR);
        assert!(!written.is_missing());
        assert_eq!(written.as_str(), "<missing>");
        assert_ne!(missing, written);
        assert_eq!(format!("{written:?}"), "Name(\"<missing>\")");

        for ordinary in ["missing", "Missing", "<missing> ", " <missing>", " "] {
            assert!(
                !Name::new(ordinary).is_missing(),
                "expected `{ordinary}` NOT to be the missing name"
            );
        }

        // Equality, ordering and hashing agree with `Borrow<str>`: missing is `""`, which
        // sorts before every written name.
        let mut set = HashSet::new();
        set.insert(Name::missing());
        assert!(set.contains(""));
        assert!(!set.contains("<missing>"));
        let mut names = [Name::new("a"), Name::missing(), Name::new("<missing>")];
        names.sort();
        assert_eq!(
            names,
            [Name::missing(), Name::new("<missing>"), Name::new("a")]
        );
    }
}
