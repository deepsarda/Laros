//! A type named as in another language, and found nowhere: `int`, `Record<string, number>`.
//! Importing it would never help, so its error says how Laros writes that type (Language
//! specification → Declarations → Scope).

use laros_base::Name;
use laros_diagnostics::{Arg, Code, NoteId};
use laros_syntax::{TypeInLaros, type_in_laros};

use crate::body::{TypeRef, TypeRefId};

use super::ResolveAnchor;
use super::ctx::ResolveCtx;
use super::nearest::Wanted;

/// The type that stands in what an error says to write for one only the reader knows.
const EXAMPLE: &str = "string";

/// What Laros has for the type `word`, written with so many type arguments, if that's another
/// language's.
///
/// A program may well call a type of its own `Record`, `Vec` or `Pick`, and miss only its import. So
/// such a name is another language's where its type arguments are that language's too. `HashMap` and
/// its like are nobody's own, whatever follows them.
fn foreign_type(word: &str, written: usize) -> Option<TypeInLaros> {
    let in_laros = type_in_laros(word)?;
    let is_foreign = match in_laros {
        TypeInLaros::AnyValue | TypeInLaros::Named { args: 0, .. } => true,
        TypeInLaros::Named { args, .. } => {
            let is_nobodys_own = matches!(
                word,
                "Array" | "ReadonlyArray" | "ArrayList" | "HashMap" | "HashSet"
            );
            is_nobodys_own || written == args
        }
        TypeInLaros::ItsArgument | TypeInLaros::MadeOfAnother => written > 0,
    };
    is_foreign.then_some(in_laros)
}

/// A type as Laros writes it.
#[derive(Default)]
struct WrittenOut {
    text: String,
    /// The types of another language that it writes as Laros's, and those it leaves out.
    mended: Vec<TypeRefId>,
    /// Whether [`EXAMPLE`] stands in it for a type.
    has_example: bool,
    /// Whether a part of the type is one the parser refused, like `int[]`.
    has_refused: bool,
}

impl WrittenOut {
    fn push_example(&mut self) {
        self.text.push_str(EXAMPLE);
        self.has_example = true;
    }

    fn push_name(&mut self, name: &Name) {
        if name.is_missing() {
            self.push_refused();
        } else {
            self.text.push_str(name.as_str());
        }
    }

    fn push_refused(&mut self) {
        self.text.push('…');
        self.has_refused = true;
    }
}

impl ResolveCtx<'_> {
    /// Reports the type `name` at `at`, found nowhere, when it's another language's name for a
    /// type, and says whether it is. The fix writes out the whole type, `Map<string, number>` for
    /// `Record<string, int>`, so the names in it that this mends get no error of their own.
    ///
    /// Where the parser refused a part of the type, as in `Record<string, int[]>`, its error is the
    /// one error, and this one waits until that part can be written out too.
    pub(super) fn report_foreign_type(&mut self, name: &Name, at: ResolveAnchor) -> bool {
        let ResolveAnchor::TypeRef(ty) = at else {
            return false;
        };
        if self.written_out.contains(&ty) {
            return true;
        }
        if self.in_laros(ty).is_none() {
            return false;
        }
        let mut laros = WrittenOut::default();
        let has_question = self.has_question == Some(ty);
        let meant = self.meant(ty, has_question, &mut laros);
        let fix = match self.in_laros(meant) {
            Some(TypeInLaros::AnyValue) => {
                laros.mended.push(meant);
                Arg::Note(NoteId::NoTypeForAnyValue, Box::default())
            }
            Some(TypeInLaros::MadeOfAnother) => {
                laros.mended.push(meant);
                Arg::Note(NoteId::DeclareRecordWithItsFields, Box::default())
            }
            Some(TypeInLaros::Named { .. } | TypeInLaros::ItsArgument) | None => {
                if has_question {
                    self.write_out_before_question(meant, &mut laros);
                } else {
                    self.write_out(meant, &mut laros);
                }
                let note = if laros.has_example {
                    NoteId::WriteTypeAsIn
                } else {
                    NoteId::WriteType
                };
                Arg::Note(note, Box::new([Arg::Ty(laros.text.into())]))
            }
        };
        self.written_out.extend(laros.mended);
        if !laros.has_refused {
            self.report(Code::F034, at, vec![Arg::Name(name.clone()), fix]);
        }
        true
    }

    /// What Laros has for the type `ty`, when its name is another language's and no type of
    /// that name is in scope, or may be one an error lost.
    fn in_laros(&self, ty: TypeRefId) -> Option<TypeInLaros> {
        let TypeRef::Named { path, args } = &self.body.types[ty] else {
            return None;
        };
        let [name] = path.segments.as_slice() else {
            return None; // a package's own type
        };
        let in_laros = foreign_type(name.as_str(), args.len())?;
        let is_own = self.find_type(name).is_some() || self.may_be_lost(name, Wanted::Type);
        (!is_own).then_some(in_laros)
    }

    /// The type that `ty` is without each `Readonly<…>` around it, which Laros has no need of. A
    /// type takes one `?`, so where `ty` `has_question` after it, those inside go too:
    /// `Readonly<User?>?` is `User?`.
    fn meant(&self, mut ty: TypeRefId, has_question: bool, out: &mut WrittenOut) -> TypeRefId {
        loop {
            match &self.body.types[ty] {
                TypeRef::Named { args, .. }
                    if self.in_laros(ty) == Some(TypeInLaros::ItsArgument) && !args.is_empty() =>
                {
                    out.mended.push(ty);
                    ty = args[0];
                }
                TypeRef::Nullable(inside) if has_question => ty = *inside,
                TypeRef::Named { .. }
                | TypeRef::Nullable(_)
                | TypeRef::Function { .. }
                | TypeRef::Missing => return ty,
            }
        }
    }

    /// Writes the type `ty` to `out` as Laros writes it, at any depth. A `…` stands for one that has
    /// to be declared first, which has an error of its own.
    fn write_out(&self, ty: TypeRefId, out: &mut WrittenOut) {
        let ty = self.meant(ty, false, out);
        laros_base::maybe_grow(|| match &self.body.types[ty] {
            TypeRef::Named { path, args } => match self.in_laros(ty) {
                Some(TypeInLaros::AnyValue) => out.push_example(),
                Some(TypeInLaros::MadeOfAnother) => out.text.push('…'),
                Some(TypeInLaros::Named { name, args: takes }) => {
                    out.mended.push(ty);
                    out.mended.extend(args.iter().skip(takes));
                    out.text.push_str(name);
                    self.write_out_args(args, takes, out);
                }
                Some(TypeInLaros::ItsArgument) | None => {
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
            TypeRef::Nullable(inner) => {
                self.write_out_before_question(*inner, out);
                out.text.push('?');
            }
            TypeRef::Function { params, ret } => {
                self.write_out_list('(', params, ')', out);
                out.text.push_str(" => ");
                self.write_out(*ret, out);
            }
            TypeRef::Missing => out.push_refused(),
        });
    }

    /// [`Self::write_out`] for a type with a `?` after it. The `?` of `(number) => string?` is its
    /// return type's, so a function's own stands after parentheses.
    fn write_out_before_question(&self, ty: TypeRefId, out: &mut WrittenOut) {
        let ty = self.meant(ty, true, out);
        if matches!(self.body.types[ty], TypeRef::Function { .. }) {
            self.write_out_list('(', &[ty], ')', out);
        } else {
            self.write_out(ty, out);
        }
    }

    /// Writes the type arguments of a type that `takes` so many: those of `args`, and an example for
    /// each one that isn't there.
    fn write_out_args(&self, args: &[TypeRefId], takes: usize, out: &mut WrittenOut) {
        for at in 0..takes {
            out.text.push_str(if at == 0 { "<" } else { ", " });
            match args.get(at) {
                Some(&arg) => self.write_out(arg, out),
                None => out.push_example(),
            }
        }
        if takes > 0 {
            out.text.push('>');
        }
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
}
