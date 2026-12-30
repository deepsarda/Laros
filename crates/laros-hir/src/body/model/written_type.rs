//! A type as its place writes it, for a message that repeats it.

use laros_base::Name;

use super::{Body, TypeRef, TypeRefId};

impl Body {
    /// The type `id` as it's written: `Admin`, `Cart?`. `None` where a part of it is lost to an error.
    #[must_use]
    pub fn written_type(&self, id: TypeRefId) -> Option<String> {
        let all = |types: &[TypeRefId]| -> Option<String> {
            let types: Option<Vec<String>> =
                types.iter().map(|&ty| self.written_type(ty)).collect();
            Some(types?.join(", "))
        };
        laros_base::maybe_grow(|| match &self.types[id] {
            TypeRef::Missing => None,
            TypeRef::Nullable(inner) => Some(format!("{}?", self.written_type(*inner)?)),
            TypeRef::Named { path, args } => {
                let segments: Vec<&str> = path.segments.iter().map(Name::as_str).collect();
                let base = segments.join(".");
                if args.is_empty() {
                    Some(base)
                } else {
                    Some(format!("{base}<{}>", all(args)?))
                }
            }
            TypeRef::Function { params, ret } => Some(format!(
                "({}) => {}",
                all(params)?,
                self.written_type(*ret)?
            )),
        })
    }
}
