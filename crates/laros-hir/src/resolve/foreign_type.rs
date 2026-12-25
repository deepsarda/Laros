//! A type named as in another language, and found nowhere: `int`, `Record<string, number>`,
//! `React.ReactNode`. Importing it would never help, so its error says how Laros writes that type
//! (Language specification → Declarations → Scope). Which names those are, and how Laros writes a
//! type with them, is the parser's to say: it reads the same types in TypeScript's order.

use std::borrow::Cow;
use std::collections::BTreeMap;

use laros_base::Name;
use laros_diagnostics::{Arg, Code, NoteId};
use laros_syntax::{TypeInLaros, TypeTokens, foreign_type};

use crate::body::{Path, TypeRef, TypeRefId};
use crate::file_kind::FileKind;

use super::ResolveAnchor;
use super::ctx::ResolveCtx;
use super::lookup::Namespace;
use super::nearest::Wanted;

/// The types that hold values of another, so they have no text form.
const HOLDS_OTHERS: [&str; 3] = ["List", "Map", "Set"];

/// The advice for a variable of `env` whose type has no text form.
fn write_with_text_form() -> Arg {
    let like = Arg::Text("string".into());
    Arg::Note(NoteId::WriteTypeWithTextForm, [like].into())
}

/// A type for the writer of Laros's types, token by token.
#[derive(Default)]
struct Spelled {
    tokens: TypeTokens,
    /// The types whose names stand in it, by their places there.
    places: BTreeMap<usize, TypeRefId>,
    /// The type arguments of each type that goes away whole.
    go_away: Vec<TypeRefId>,
}

impl ResolveCtx<'_> {
    /// Reports the type at `at`, found nowhere, when it's another language's, and says whether it
    /// is. The fix writes out the whole type, `Map<string, number>` for `Record<string, int>`, so
    /// the names in it that this mends get no error of their own.
    ///
    /// Where the parser refused a part of the type, as in `Record<string, int[]>`, its error is the
    /// one error, and this one waits until that part can be written out too. A JavaScript global has
    /// [a message of its own](Self::report_word).
    pub(super) fn report_foreign_type(&mut self, at: ResolveAnchor) -> bool {
        let ResolveAnchor::TypeRef(ty) = at else {
            return false;
        };
        if self.written_out.contains(&ty) {
            return true;
        }
        if matches!(self.in_laros(ty), None | Some(TypeInLaros::Global { .. })) {
            return false;
        }
        let has_question = self.has_question == Some(ty);
        let meant = self.meant(ty, has_question);
        let fix = match self.in_laros(meant) {
            Some(TypeInLaros::AnyValue) => Arg::Note(NoteId::NoTypeForAnyValue, [].into()),
            Some(TypeInLaros::MadeOfAnother) => self.what_to_declare(ty),
            Some(TypeInLaros::OfReact) => {
                self.silence(meant);
                Arg::Note(NoteId::NoTypeOfReact, [].into())
            }
            // `Readonly<Date>`: with the `Readonly` gone, the global is what's wrong.
            Some(TypeInLaros::Global { ty: None, .. }) => {
                self.written_out.insert(meant);
                let head = self.path_of(meant).and_then(|path| path.segments.first());
                let head = head.cloned().unwrap_or_else(Name::missing);
                return self.report_word(&head, Namespace::Type, ResolveAnchor::TypeRef(meant));
            }
            // `Vec<string>` for a variable of `env`, which can't be a `List` either.
            Some(TypeInLaros::Named { name, .. })
                if self.is_env_type(ty) && HOLDS_OTHERS.contains(&name) =>
            {
                self.silence(meant);
                write_with_text_form()
            }
            Some(
                TypeInLaros::Named { .. }
                | TypeInLaros::OfDom
                | TypeInLaros::ItsArgument
                | TypeInLaros::Global { ty: Some(_), .. },
            )
            | None => match self.write_out(meant, has_question) {
                Some(fix) => fix,
                None => return true,
            },
        };
        // One that stays as it is still has to be found: the `Ordr` of `Readonly<Ordr>`.
        if self.in_laros(meant).is_some() {
            self.written_out.insert(meant);
        }
        let name = self.path_of(ty).map(written).unwrap_or_default();
        self.report(Code::F034, at, vec![Arg::Name(Name::new(&name)), fix]);
        true
    }

    /// The advice for the type `ty`, which another language makes out of a record's fields. A record
    /// has no text form, so an environment variable is none (API reference → 5.2 The text-form rule),
    /// and two kinds of files have no types of their own (Language specification → Modules → File
    /// kinds).
    fn what_to_declare(&self, ty: TypeRefId) -> Arg {
        if self.is_env_type(ty) {
            return write_with_text_form();
        }
        let advice = if matches!(self.file_kind, FileKind::Tokens | FileKind::Config) {
            NoteId::DeclareRecordInAnotherFile
        } else {
            NoteId::DeclareRecordWithItsFields
        };
        Arg::Note(advice, [].into())
    }

    /// Whether `ty` is the type of an environment variable, with a `?` after it or not.
    fn is_env_type(&self, ty: TypeRefId) -> bool {
        let body = self.body;
        body.signature_types.env.iter().any(|&whole| {
            whole == ty || matches!(body.types[whole], TypeRef::Nullable(inner) if inner == ty)
        })
    }

    /// What Laros has for the type `ty`, when its name is another language's and no type of
    /// that name is in scope, or may be one an error lost.
    fn in_laros(&self, ty: TypeRefId) -> Option<TypeInLaros> {
        let TypeRef::Named { path, args } = &self.body.types[ty] else {
            return None;
        };
        let first_arg = args.first().and_then(|&arg| self.path_of(arg)).map(written);
        let in_laros = foreign_type(&written(path), first_arg.as_deref())
            .filter(|in_laros| in_laros.is_meant_with(args.len()))?;
        let wanted = if path.segments.len() > 1 {
            Wanted::TypeHead
        } else {
            Wanted::Type
        };
        let head = path.segments.first()?;
        let is_own = self.find_type(head).is_some() || self.may_be_lost(head, wanted);
        (!is_own).then_some(in_laros)
    }

    fn path_of(&self, ty: TypeRefId) -> Option<&Path> {
        match &self.body.types[ty] {
            TypeRef::Named { path, .. } => Some(path),
            TypeRef::Nullable(_)
            | TypeRef::Function { .. }
            | TypeRef::Valueless(_)
            | TypeRef::Missing => None,
        }
    }

    /// The type that `ty` is without each `Readonly<…>` around it, which Laros has no need of. A
    /// type takes one `?`, so where `ty` `has_question` after it, those inside go too:
    /// `Readonly<User?>?` is `User?`.
    fn meant(&mut self, mut ty: TypeRefId, has_question: bool) -> TypeRefId {
        let body = self.body;
        loop {
            match &body.types[ty] {
                TypeRef::Named { args, .. }
                    if self.in_laros(ty) == Some(TypeInLaros::ItsArgument) && !args.is_empty() =>
                {
                    self.written_out.insert(ty);
                    self.left_out.extend(&args[1..]);
                    ty = args[0];
                }
                TypeRef::Nullable(inside) if has_question => ty = *inside,
                TypeRef::Named { .. }
                | TypeRef::Nullable(_)
                | TypeRef::Function { .. }
                | TypeRef::Valueless(_)
                | TypeRef::Missing => return ty,
            }
        }
    }

    /// The advice to write the type `ty` as Laros does, which `has_question` after it or not.
    /// `None` where a part of it is one the parser refused, like `int[]`.
    fn write_out(&mut self, ty: TypeRefId, has_question: bool) -> Option<Arg> {
        let mut out = Spelled::default();
        self.spell(ty, &mut out);
        let laros = out.tokens.in_laros();
        for range in &laros.mended {
            let places = usize::from(range.start())..usize::from(range.end());
            let mended = out.places.range(places).map(|(_, &ty)| ty);
            self.written_out.extend(mended);
        }
        for ty in out.go_away {
            self.silence(ty);
        }
        if laros.lacks_a_part {
            return None;
        }
        Some(laros.advice(has_question))
    }

    /// Notes that another language's names in the type `ty` are part of a mistake around it, which
    /// has its error. A name that nobody knows still gets its own.
    fn silence(&mut self, ty: TypeRefId) {
        let body = self.body;
        laros_base::maybe_grow(|| match &body.types[ty] {
            TypeRef::Named { args, .. } => {
                if self.in_laros(ty).is_some() {
                    self.written_out.insert(ty);
                }
                args.iter().for_each(|&arg| self.silence(arg));
            }
            TypeRef::Nullable(inner) | TypeRef::Valueless(inner) => self.silence(*inner),
            TypeRef::Function { params, ret } => {
                params.iter().for_each(|&param| self.silence(param));
                self.silence(*ret);
            }
            TypeRef::Missing => {}
        });
    }

    /// Writes the type `ty` to `out` as it stands, at any depth.
    fn spell(&self, ty: TypeRefId, out: &mut Spelled) {
        laros_base::maybe_grow(|| match &self.body.types[ty] {
            TypeRef::Named { path, args } => {
                let in_laros = self.in_laros(ty);
                if let Some(place) = spell_name(path, in_laros.is_none(), out) {
                    out.places.insert(place, ty);
                }
                let Some(&first) = args.first() else {
                    return;
                };
                out.tokens.open_args();
                if !in_laros.is_some_and(leaves_its_arguments_out) {
                    self.spell_list(args, out);
                } else if let Some(first) = self.path_of(first) {
                    // It may tell which type this is.
                    spell_name(first, true, out);
                }
                let goes_away = matches!(
                    in_laros,
                    Some(TypeInLaros::Global { ty: None, .. } | TypeInLaros::OfReact)
                );
                if goes_away {
                    out.go_away.extend(args);
                }
                out.tokens.close_args();
            }
            TypeRef::Nullable(inner) => {
                // The `?` of `(number) => string?` is its result's.
                let is_function = matches!(self.body.types[*inner], TypeRef::Function { .. });
                if is_function {
                    out.tokens.open_paren();
                }
                self.spell(*inner, out);
                if is_function {
                    out.tokens.close_paren();
                }
                out.tokens.push_question();
            }
            TypeRef::Function { params, ret } => {
                out.tokens.open_paren();
                self.spell_list(params, out);
                out.tokens.close_paren();
                out.tokens.push_arrow();
                self.spell(*ret, out);
            }
            TypeRef::Valueless(inner) => self.spell(*inner, out),
            TypeRef::Missing => out.tokens.push_left_out(),
        });
    }

    fn spell_list(&self, types: &[TypeRefId], out: &mut Spelled) {
        for (at, &ty) in types.iter().enumerate() {
            if at > 0 {
                out.tokens.push_comma();
            }
            self.spell(ty, out);
        }
    }
}

/// `path` as it's written, with its dots.
pub(super) fn written(path: &Path) -> Cow<'_, str> {
    match path.segments.as_slice() {
        [name] => name.as_str().into(),
        names => {
            let names: Vec<&str> = names.iter().map(Name::as_str).collect();
            names.join(".").into()
        }
    }
}

/// Writes the name `path` to `out`, and gives its place. A `…` stands for one with a part missing.
fn spell_name(path: &Path, is_own: bool, out: &mut Spelled) -> Option<usize> {
    if path.segments.iter().any(Name::is_missing) {
        out.tokens.push_left_out();
        return None;
    }
    let parts = path.segments.iter().map(Name::as_str);
    Some(out.tokens.push_name(parts, is_own))
}

/// Whether an advice has a `…` or an example for the type, whatever its type arguments are. They have
/// errors of their own then, and reading them for this one too, at every level, would take ever
/// longer.
const fn leaves_its_arguments_out(in_laros: TypeInLaros) -> bool {
    match in_laros {
        TypeInLaros::MadeOfAnother
        | TypeInLaros::AnyValue
        | TypeInLaros::Global { ty: None, .. }
        | TypeInLaros::OfReact => true,
        TypeInLaros::Named { .. }
        | TypeInLaros::OfDom
        | TypeInLaros::ItsArgument
        | TypeInLaros::Global { ty: Some(_), .. } => false,
    }
}
