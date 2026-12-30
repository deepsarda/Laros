//! How the label of personal data, `Pii<T>`, stands in a type (Language specification → Types → Labels).

use std::sync::Arc;

use super::Ty;

impl Ty {
    /// `inner` with the label. There's one way to write each labeled type, so two that mean the same are equal: the
    /// `?` stands outside the label, and nothing inside a labeled value has one of its own, since the one outside is
    /// on all of it. So the items of a `Pii<List<Pii<string>>>` are those of a `Pii<List<string>>`.
    ///
    /// What isn't known stays unknown, so it causes no further errors, and where there's no value, there's no label.
    #[must_use]
    pub fn pii(inner: Self) -> Self {
        if matches!(
            inner,
            Self::Unknown | Self::Void | Self::Never | Self::Pii(_)
        ) {
            return inner;
        }
        if let Self::Nullable(value) = &inner {
            return Self::nullable(Self::pii(value.as_ref().clone()));
        }
        Self::Pii(Arc::new(inner.without_labels()))
    }

    /// This type without the labels of the value and of its parts. What a function in it takes and gives keeps its
    /// own.
    #[must_use]
    pub(crate) fn without_labels(&self) -> Self {
        // What a function takes and gives isn't a part of the value.
        if !self.contains_label() || matches!(self, Self::Fn(_)) {
            return self.clone();
        }
        if let Self::Pii(inner) = self {
            return inner.without_labels();
        }
        self.map_parts(Self::without_labels)
    }
}
