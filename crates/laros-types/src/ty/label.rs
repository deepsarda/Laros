//! How the label of personal data, `Pii<T>`, stands in a type (Language specification → Types → Labels).

use std::sync::Arc;

use super::{LABEL, Ty};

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
        if self.holds() & LABEL == 0 {
            return self.clone();
        }
        laros_base::maybe_grow(|| match self {
            Self::Pii(inner) => inner.without_labels(),
            Self::Nullable(inner) => Self::nullable(inner.without_labels()),
            Self::Owned(inner) => Self::owned(inner.without_labels()),
            Self::Adt(adt) => {
                let args: Box<[Self]> = adt.args.iter().map(Self::without_labels).collect();
                Self::adt(adt.def.clone(), args)
            }
            Self::Prim(_)
            | Self::Void
            | Self::Never
            | Self::Unknown
            | Self::JsValue
            | Self::SelfTy
            | Self::Param(_)
            | Self::Var(_)
            | Self::Package(_)
            | Self::CatchErr(_)
            | Self::Fn(_) => self.clone(),
        })
    }
}
