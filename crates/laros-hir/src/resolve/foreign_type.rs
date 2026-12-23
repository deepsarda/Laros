//! A type named as in another language, and found nowhere: `int`, `Array<string>`. Importing it
//! would never help, so its error says how Laros writes that type (Language specification →
//! Declarations → Scope).

use laros_base::Name;
use laros_diagnostics::{Arg, Code, NoteId};
use laros_syntax::laros_name_in_type;

use crate::body::{TypeRef, TypeRefId};

use super::ResolveAnchor;
use super::ctx::ResolveCtx;
use super::nearest::Wanted;

/// The type that stands in what an error says to write for one only the reader knows.
const EXAMPLE: &str = "string";

/// What Laros has for a type's name from another language.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum InLaros {
    /// The same type under this name, which takes type arguments or doesn't.
    Named { name: &'static str, generic: bool },
    /// Nothing: it's the type of any value, and each value here has a type of its own.
    AnyValue,
}

impl InLaros {
    fn of(name: &Name, has_args: bool) -> Option<Self> {
        let word = name.as_str();
        // The table of names has a type for these too, for a message that has to write one out.
        if matches!(word, "any" | "unknown" | "object" | "Object") {
            return Some(Self::AnyValue);
        }
        // It's asked for the name as written, and then the other way: `Array` lacks its type
        // argument, and `Number<T>` has one that nothing takes.
        [has_args, !has_args].into_iter().find_map(|generic| {
            laros_name_in_type(word, generic).map(|name| Self::Named { name, generic })
        })
    }
}

/// A type as Laros writes it.
#[derive(Default)]
struct WrittenOut {
    text: String,
    /// The types whose names from another language it gives Laros's names.
    renamed: Vec<TypeRefId>,
    /// Whether [`EXAMPLE`] stands in it for a type.
    has_example: bool,
}

impl WrittenOut {
    fn push_example(&mut self) {
        self.text.push_str(EXAMPLE);
        self.has_example = true;
    }

    fn push_name(&mut self, name: &Name) {
        self.text.push_str(if name.is_missing() {
            "…"
        } else {
            name.as_str()
        });
    }
}

impl ResolveCtx<'_> {
    /// Reports the type `name` at `at`, found nowhere, when it's another language's name for a
    /// type, and says whether it is. The fix writes out the whole type, `List<number>` for
    /// `Array<int>`, so the names in it that this mends get no error of their own.
    pub(super) fn report_foreign_type(&mut self, name: &Name, at: ResolveAnchor) -> bool {
        let ResolveAnchor::TypeRef(ty) = at else {
            return false;
        };
        if self.written_out.contains(&ty) {
            return true;
        }
        let Some(in_laros) = self.in_laros(ty) else {
            return false;
        };
        let fix = match in_laros {
            InLaros::AnyValue => Arg::Note(NoteId::NoTypeForAnyValue, Box::default()),
            InLaros::Named { .. } => {
                let mut laros = WrittenOut::default();
                self.write_out(ty, &mut laros);
                self.written_out.extend(laros.renamed);
                let note = if laros.has_example {
                    NoteId::WriteTypeAsIn
                } else {
                    NoteId::WriteType
                };
                Arg::Note(note, Box::new([Arg::Ty(laros.text.into())]))
            }
        };
        self.report(Code::F034, at, vec![Arg::Name(name.clone()), fix]);
        true
    }

    /// What Laros has for the type `ty`, when its name is another language's and no type of
    /// that name is in scope, or may be one an error lost.
    fn in_laros(&self, ty: TypeRefId) -> Option<InLaros> {
        let TypeRef::Named { path, args } = &self.body.types[ty] else {
            return None;
        };
        let [name] = path.segments.as_slice() else {
            return None; // a package's own type
        };
        let in_laros = InLaros::of(name, !args.is_empty())?;
        let is_own = self.find_type(name).is_some() || self.may_be_lost(name, Wanted::Type);
        (!is_own).then_some(in_laros)
    }

    /// Writes the type `ty` to `out` as Laros writes it, at any depth.
    fn write_out(&self, ty: TypeRefId, out: &mut WrittenOut) {
        laros_base::maybe_grow(|| match &self.body.types[ty] {
            TypeRef::Named { path, args } => match self.in_laros(ty) {
                Some(InLaros::AnyValue) => out.push_example(),
                Some(InLaros::Named { name, generic }) => {
                    out.renamed.push(ty);
                    out.text.push_str(name);
                    if generic && args.is_empty() {
                        out.text.push('<');
                        out.push_example();
                        out.text.push('>');
                    } else if generic {
                        self.write_out_list('<', args, '>', out);
                    }
                }
                None => {
                    for (at, segment) in path.segments.iter().enumerate() {
                        if at > 0 {
                            out.text.push('.');
                        }
                        out.push_name(segment);
                    }
                    if !args.is_empty() {
                        self.write_out_list('<', args, '>', out);
                    }
                }
            },
            // The `?` of `(number) => string?` is its return type's, so a function's own stands
            // after parentheses.
            TypeRef::Nullable(inner) if self.is_function_type(*inner) => {
                self.write_out_list('(', &[*inner], ')', out);
                out.text.push('?');
            }
            TypeRef::Nullable(inner) => {
                self.write_out(*inner, out);
                out.text.push('?');
            }
            TypeRef::Function { params, ret } => {
                self.write_out_list('(', params, ')', out);
                out.text.push_str(" => ");
                self.write_out(*ret, out);
            }
            TypeRef::Missing => out.text.push('…'),
        });
    }

    fn write_out_list(&self, open: char, types: &[TypeRefId], close: char, out: &mut WrittenOut) {
        out.text.push(open);
        for (at, &ty) in types.iter().enumerate() {
            if at > 0 {
                out.text.push_str(", ");
            }
            self.write_out(ty, out);
        }
        out.text.push(close);
    }

    fn is_function_type(&self, ty: TypeRefId) -> bool {
        matches!(self.body.types[ty], TypeRef::Function { .. })
    }
}
