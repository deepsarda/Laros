//! The errors for a name behind a `.` that isn't a member of the value: what Laros calls it, where it's a name of
//! another language, or the nearest of the members that there are.

use laros_base::Name;
use laros_diagnostics::messages::T014;
use laros_diagnostics::words::{MemberWord, member_word};
use laros_diagnostics::{Arg, BodyNode, NoteId, nearest_name};
use laros_hir::{Body, Expr, ExprId, LibraryFile, LibraryOwner, Resolution, StdId};

use crate::cases::Union;
use crate::decl::{DeclDb, TypeDeclKind, UnionMemberKind};
use crate::library::{
    functions_of, is_of_library, is_written_with_braces, members_of, type_of_module,
};
use crate::packages::word_of_browser;
use crate::ty::{Ty, TypeDefId};

use super::super::InferCtx;
use super::super::cases_left::CasesLeft;
use super::every_case::InCases;

impl InferCtx<'_> {
    /// Says at `expr_id` that `base`, of the type `ty`, which may stand behind a `Pii`, has no member `name`.
    pub(super) fn report_no_member(
        &mut self,
        expr_id: ExprId,
        base: ExprId,
        (ty, is_pii): (&Ty, bool),
        left: &CasesLeft,
        name: &Name,
    ) {
        let mut members = self.names_of_members(base, ty, left);
        if is_pii {
            let of_the_label = LibraryOwner::Std(StdId::PII);
            members.extend(LibraryFile::names_of_functions(of_the_label, true).cloned());
        }
        // `members` are the cases behind the name of a union, and the library's functions there.
        let is_name_of_union = self.union_without_value(base).is_some();
        let in_cases = if is_name_of_union {
            InCases::default()
        } else {
            self.in_every_case(ty, left, name, false)
        };
        let near = nearest_name(name.as_str(), members.iter().map(Name::as_str)).map(Name::new);
        let near = near.filter(|_| !in_cases.is_in_some());

        // The one that tests have left: `shape.side` behind `shape is Circle`.
        let union = Union::of(self.db, ty);
        let case = left.only().and_then(|at| union.as_ref()?.case(at));
        // `plan.Free`, where code asks with `is` which case it is.
        let named = union.as_ref().map(|union| union.case_named(name.as_str()));
        let is_a_case = named.flatten().is_some();

        let is_live = ty.is_live();
        // An object that a package's types write out, like `{ ok: true; id: string }`, has no name to ask for.
        let is_nameless = union.as_ref().is_some_and(|union| {
            let mut cases = union.cases();
            cases.any(|case| case.is_a_type() && case.name.as_str().starts_with('{'))
        });
        let written = self.as_written(base, ty).map(String::into_boxed_str);
        let of = ty;
        let ty = Arg::Ty(written.unwrap_or_else(|| self.print_ty(ty)));
        let name = name.clone();
        if let Some(near) = near {
            self.emit_expr(expr_id, T014::Near { ty, name, near });
        } else if is_name_of_union {
            let cases = Arg::names(NoteId::Names, members);
            let error = T014::NoSuchCase {
                r#type: ty,
                name,
                cases,
            };
            self.emit_expr(expr_id, error);
        } else if union.is_some() && is_live {
            self.emit_expr(expr_id, T014::FieldNotOnLive { r#type: ty, name });
        } else if let Some(case) = case {
            let ty = Arg::Ty(case.name.as_str().into());
            self.emit_expr(expr_id, T014::NoSuchMember { ty, name });
        } else if is_nameless {
            self.emit_expr(expr_id, T014::FieldNotOnNameless { r#type: ty, name });
        } else if in_cases.is_in_some() || is_a_case {
            let node = BodyNode::Expr(expr_id.into_raw());
            self.report_in_cases(node, base, of, &name, in_cases);
        } else {
            self.emit_expr(expr_id, T014::NoSuchMember { ty, name });
        }
    }

    /// Says at `expr_id` what Laros has for a member of `base` with a name of another language, `names.push(x)`.
    /// Returns whether `name` is one.
    pub(in crate::infer) fn report_member_word(
        &mut self,
        expr_id: ExprId,
        base: ExprId,
        ty: &Ty,
        name: &Name,
    ) -> bool {
        // The table is about the types of the library and of the browser. A project may have a `record Cookie` of its own.
        let Some((def, _)) = members_of(ty) else {
            return false;
        };
        let laros = if is_of_library(&def) {
            member_word(def.name(), name.as_str())
        } else {
            let file = def.key().map(|key| &key.file);
            file.and_then(|file| word_of_browser(file, name.as_str()))
        };
        let Some(laros) = laros else {
            return false;
        };
        let owner = self.as_written(base, ty);
        let owner = owner.unwrap_or_else(|| match def.as_item() {
            Some(_) => self.print_ty(ty).into_string(),
            None => def.name().to_owned(),
        });
        // `Map.from` for `ages.fromEntries(pairs)`: it stands behind the name of the type only.
        if let MemberWord::Member(member) = laros
            && let Some(functions) = functions_of(&def)
            && !LibraryFile::forms(functions, &Name::new(member), false).is_empty()
        {
            let foreign = name.as_str().to_owned();
            let message = T014::ForeignOnType {
                owner,
                foreign,
                member,
            };
            self.emit_expr(expr_id, message);
        } else {
            self.emit_member_word(expr_id, owner, name, laros);
        }
        true
    }

    /// Says at `expr_id` that the function, the type or the module `base` of the library has no `name` behind its
    /// own name: `todo.id`, `Map.fromEntries(pairs)`, `List.rang(0, 5)`. A function has no members at all. A library
    /// file without functions doesn't say what there is, so nothing is said there. Where the name has a type, like
    /// `session`, its members are that type's.
    pub(in crate::infer) fn report_on_library_name(
        &mut self,
        expr_id: ExprId,
        base: ExprId,
        name: &Name,
    ) {
        let Some(&Resolution::Std(id)) = self.res.expr_resolutions.get(base) else {
            return;
        };
        if id.is_function() {
            let (function, name) = (id.name(), name.clone());
            self.emit_expr(expr_id, T014::OnFunction { function, name });
            return;
        }
        let owner = LibraryOwner::Std(id);
        let file = LibraryFile::of(owner);
        let has_none = file.is_none_or(|file| file.functions().is_empty())
            && LibraryFile::constants(owner).next().is_none();
        if has_none || type_of_module(self.db, id).is_some() {
            return;
        }
        if let Some(laros) = member_word(id.name(), name.as_str()) {
            self.emit_member_word(expr_id, id.name().to_owned(), name, laros);
            return;
        }
        let constants = LibraryFile::constants(owner).map(|constant| &constant.name);
        let names = constants.chain(LibraryFile::names_of_functions(owner, false));
        let mut names: Vec<Name> = names.cloned().collect();
        names.extend(self.names_behind_union(base));
        let near = nearest_name(name.as_str(), names.iter().map(Name::as_str)).map(Name::new);
        let ty = Arg::Ty(id.name().into());
        let name = name.clone();
        if let Some(near) = near {
            self.emit_expr(expr_id, T014::Near { ty, name, near });
        } else {
            self.emit_expr(expr_id, T014::NoSuchMember { ty, name });
        }
    }

    fn emit_member_word(
        &mut self,
        expr_id: ExprId,
        owner: String,
        foreign: &Name,
        laros: MemberWord,
    ) {
        let foreign = foreign.as_str().to_owned();
        match laros {
            MemberWord::Member(member) => self.emit_expr(
                expr_id,
                T014::ForeignMember {
                    owner,
                    foreign,
                    member,
                },
            ),
            MemberWord::Guidance(guidance) => self.emit_expr(
                expr_id,
                T014::ForeignGuidance {
                    owner,
                    foreign,
                    guidance,
                },
            ),
            MemberWord::Either(first, second) => self.emit_expr(
                expr_id,
                T014::ForeignEither {
                    owner,
                    foreign,
                    first,
                    second,
                },
            ),
            MemberWord::Parts => self.emit_expr(expr_id, T014::ForeignParts { owner, foreign }),
        }
    }

    /// The text of `base`, where its type has no name that code can write: of the cookie `currency`, of the
    /// collection `content.Recipe`, of `http.browser`, and of the `f` in `Failed(e, f)`. The same goes for the name of a
    /// module, like `dom`.
    fn as_written(&self, base: ExprId, ty: &Ty) -> Option<String> {
        let (def, _) = members_of(ty)?;
        let has_no_name = matches!(def, TypeDefId::Item(_)) && is_of_library(&def);
        let is_module = matches!(
            self.res.expr_resolutions.get(base),
            Some(&Resolution::Std(StdId::DOM))
        );
        (has_no_name || is_module)
            .then(|| written_path(self.body, base))
            .flatten()
    }

    /// Every name that `resolve_instance_member` finds a member by.
    pub(in crate::infer) fn names_of_members(
        &self,
        base: ExprId,
        ty: &Ty,
        left: &CasesLeft,
    ) -> Vec<Name> {
        let mut names = self.names_behind_union(base);
        // `code` is a member of one currency, and `Currency.code` is nothing.
        if !names.is_empty() && self.union_without_value(base).is_some() {
            return names;
        }
        let (def, args) = members_of(ty).unzip();
        if let Some(def) = &def {
            names.extend(self.declared_names(def, None));
            names.extend(self.names_of_form_fields(def, args.unwrap_or_default()));
            let impls = self.db.impls_of(def);
            let methods = impls.blocks.iter().flat_map(|block| &block.methods);
            names.extend(methods.map(|method| method.name.clone()));
            if Union::of(self.db, ty).is_some() {
                let is_in_each = |name: &Name| {
                    let cases = self.in_every_case(ty, left, name, false);
                    cases.member(false).is_some()
                };
                let first = (0..).find(|&case| left.at(&[case]).is_some());
                let of_the_first = self.declared_names(def, first).into_iter();
                names.extend(of_the_first.filter(is_in_each));
            }
        }
        let owner = def.as_ref().and_then(functions_of);
        let owners = owner.into_iter().chain([LibraryOwner::AnyValue]);
        let functions = owners.flat_map(|owner| LibraryFile::names_of_functions(owner, true));
        names.extend(functions.cloned());
        if self.types.field_reads.contains(&base) {
            names.extend(self.names_of_a_field());
        }
        names
    }

    /// What code may write behind `base`, where that's the name of a union: its cases, like `Circle` in
    /// `Shape.Circle`, and the library's functions on its name.
    fn names_behind_union(&self, base: ExprId) -> Vec<Name> {
        let union = self.union_named(base);
        let Some(union) = union.and_then(|def| Union::of(self.db, &Ty::adt(def, []))) else {
            return Vec::new();
        };
        let owner = functions_of(union.def()).into_iter();
        let functions = owner.flat_map(|owner| LibraryFile::names_of_functions(owner, false));
        let cases = union.cases().map(|case| case.name);
        cases.chain(functions.cloned()).collect()
    }

    /// Every name that `declared_member` finds a member by. Of a union, those in this `case`.
    pub(in crate::infer) fn declared_names(
        &self,
        def: &TypeDefId,
        case: Option<usize>,
    ) -> Vec<Name> {
        let Some(decl) = def.key().and_then(|key| self.db.type_decl(key)) else {
            return Vec::new();
        };
        match &decl.kind {
            TypeDeclKind::Record { fields, .. } => {
                let with = is_written_with_braces(def).then(|| Name::new("with"));
                let fields = fields.iter().map(|field| field.name.clone());
                fields.chain(with).collect()
            }
            TypeDeclKind::Collection { fields } => {
                fields.iter().map(|field| field.name.clone()).collect()
            }
            TypeDeclKind::Store { values, functions } => {
                let values = values.iter().map(|value| value.name.clone());
                let functions = functions.iter().map(|function| function.name.clone());
                values.chain(functions).collect()
            }
            TypeDeclKind::Newtype { .. } => vec![Name::new("value")],
            TypeDeclKind::Union { members, .. } => {
                let case = case.and_then(|case| members.get(case));
                if let Some(UnionMemberKind::NewCase { fields, .. }) = case.map(|case| &case.kind) {
                    fields.iter().map(|field| field.name.clone()).collect()
                } else {
                    // Where the case is a type, it has the names of that.
                    let of = case.and_then(|case| members_of(case.kind.ty()?));
                    of.map_or_else(Vec::new, |(def, _)| self.declared_names(&def, None))
                }
            }
            TypeDeclKind::Interface { .. } => Vec::new(),
            TypeDeclKind::Foreign {
                fields, functions, ..
            } => {
                let fields = fields.iter().map(|field| field.name.clone());
                let functions = functions.iter().filter(|function| function.on_a_value);
                let functions = functions.filter_map(|it| it.key.name.ident().cloned());
                fields.chain(functions).collect()
            }
        }
    }
}

/// The text of a name with dots, `content.Recipe`.
pub(in crate::infer) fn written_path(body: &Body, expr: ExprId) -> Option<String> {
    if let Expr::Field { base, name, .. } = &body.exprs[expr] {
        Some(format!("{}.{name}", written_path(body, *base)?))
    } else if let Expr::Path(path) = &body.exprs[expr] {
        let segments: Vec<&str> = path.segments.iter().map(Name::as_str).collect();
        Some(segments.join("."))
    } else {
        (body.exprs[expr] == Expr::SelfValue).then(|| "self".to_owned())
    }
}
