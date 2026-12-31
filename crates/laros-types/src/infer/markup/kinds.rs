//! What each attribute of an HTML or SVG element takes (Language specification → Markup → What an HTML
//! attribute takes). The names are those of the HTML standard's index.

/// What an attribute takes. `null` leaves out any of them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    /// On by being there, like `disabled`: a `boolean`.
    OnOff,
    /// Written as `"true"` or `"false"`, like `aria-expanded`: a `boolean`, or a text where the attribute has
    /// more words, like the `"page"` of `aria-current`.
    TrueOrFalse,
    Address(Address),
    /// HTML in a text, the `srcdoc` of an `<iframe>`: only a `SafeHtml`, so a value never adds HTML.
    Html,
    /// Any other: a text value.
    Text,
}

/// Which address an attribute takes. Each takes a `Link`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Address {
    /// Where a link leads: also a file that's imported.
    Page,
    /// Where a `<form>` sends what's in it: also a `Form`.
    Form,
    /// Where a picture, a sound or a film comes from.
    Source,
    /// The `srcset` of a picture: several sources in one text, each with its width.
    Sources,
    Other,
}

impl Address {
    /// The library's types that it takes beside a `Link`.
    pub(super) const fn also(self) -> &'static [&'static str] {
        match self {
            Self::Page => &["ImageAsset", "FileAsset"],
            Self::Form => &["Form"],
            Self::Source | Self::Sources => &["Url", "ImageAsset", "FileAsset", "Upload"],
            Self::Other => &[],
        }
    }
}

/// Every attribute that takes something else than a text, sorted by its name.
#[rustfmt::skip]
const KINDS: &[(&str, Kind)] = &[
    ("action", Kind::Address(Address::Form)),
    ("allowfullscreen", Kind::OnOff),
    ("alpha", Kind::OnOff),
    ("async", Kind::OnOff),
    ("autofocus", Kind::OnOff),
    ("autoplay", Kind::OnOff),
    ("checked", Kind::OnOff),
    ("cite", Kind::Address(Address::Other)),
    ("contenteditable", Kind::TrueOrFalse),
    ("controls", Kind::OnOff),
    ("default", Kind::OnOff),
    ("defer", Kind::OnOff),
    ("disabled", Kind::OnOff),
    ("draggable", Kind::TrueOrFalse),
    ("formaction", Kind::Address(Address::Other)),
    ("formnovalidate", Kind::OnOff),
    ("hidden", Kind::OnOff),
    ("href", Kind::Address(Address::Page)),
    ("inert", Kind::OnOff),
    ("ismap", Kind::OnOff),
    ("itemscope", Kind::OnOff),
    ("loop", Kind::OnOff),
    ("multiple", Kind::OnOff),
    ("muted", Kind::OnOff),
    ("nomodule", Kind::OnOff),
    ("novalidate", Kind::OnOff),
    ("open", Kind::OnOff),
    ("ping", Kind::Address(Address::Other)),
    ("playsinline", Kind::OnOff),
    ("poster", Kind::Address(Address::Source)),
    ("readonly", Kind::OnOff),
    ("required", Kind::OnOff),
    ("reversed", Kind::OnOff),
    ("selected", Kind::OnOff),
    ("shadowrootclonable", Kind::OnOff),
    ("shadowrootdelegatesfocus", Kind::OnOff),
    ("shadowrootserializable", Kind::OnOff),
    ("spellcheck", Kind::TrueOrFalse),
    ("src", Kind::Address(Address::Source)),
    ("srcdoc", Kind::Html),
    ("srcset", Kind::Address(Address::Sources)),
    ("switch", Kind::OnOff),
    ("writingsuggestions", Kind::TrueOrFalse),
    ("xlink:href", Kind::Address(Address::Other)),
];

/// Whether the attribute `name` of a `<tag>` takes an address, as `href` does.
#[must_use]
pub fn takes_an_address(tag: &str, name: &str) -> bool {
    matches!(Kind::of(tag, name), Kind::Address(_))
}

/// [`takes_an_address`], and no more than one in a text, as `srcset` does.
#[must_use]
pub fn takes_one_address(tag: &str, name: &str) -> bool {
    takes_an_address(tag, name) && Kind::of(tag, name) != Kind::Address(Address::Sources)
}

impl Kind {
    /// The kind of the attribute `name` on a `<tag>`. Letter case doesn't count, as in HTML.
    pub(super) fn of(tag: &str, name: &str) -> Self {
        let name = name.to_ascii_lowercase();
        if name.starts_with("aria-") {
            return Self::TrueOrFalse;
        }
        // Elsewhere `data` is no attribute of HTML's.
        if name == "data" && tag == "object" {
            return Self::Address(Address::Other);
        }
        KINDS
            .binary_search_by_key(&name.as_str(), |&(known, _)| known)
            .map_or(Self::Text, |at| KINDS[at].1)
    }
}
