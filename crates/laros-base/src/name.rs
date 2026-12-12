//! Position-free identifier names used in `ItemTree`, HIR, types, and the graph.

use std::borrow::Borrow;
use std::fmt;
use std::sync::Arc;

/// An immutable, position-free identifier string.
///
/// The representation is intentionally private so it can later move to inline
/// small-string storage (e.g., `SmolStr`) or interned symbols without breaking callers.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Name(Arc<str>);

impl Name {
    /// Sentinel text used when syntax recovery omitted a required identifier.
    pub const MISSING_STR: &'static str = "<missing>";

    /// Creates a new [`Name`] from any string slice.
    #[must_use]
    pub fn new(text: &str) -> Self {
        Self(Arc::from(text))
    }

    /// Returns the sentinel [`Name`] representing a missing identifier after error recovery.
    #[must_use]
    pub fn missing() -> Self {
        Self::new(Self::MISSING_STR)
    }

    /// Returns `true` if this name is the error-recovery missing sentinel.
    #[must_use]
    pub fn is_missing(&self) -> bool {
        self.as_str() == Self::MISSING_STR
    }

    /// Returns the identifier text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Returns `true` if the name starts with an ASCII uppercase letter (`A`..=`Z`).
    ///
    /// Per `docs/design.md` (Language specification -> Lexical structure),
    /// Laros uses a name's first letter to distinguish type/case names from
    /// value/element names.
    #[must_use]
    pub fn is_capitalized(&self) -> bool {
        self.0
            .as_bytes()
            .first()
            .is_some_and(u8::is_ascii_uppercase)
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
        Self(Arc::from(value))
    }
}

impl fmt::Display for Name {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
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
}
