//! Lists, maps and records that are written out: `[]`, `{ ... }`, `{}`, `Record { ... }`.

use std::collections::BTreeMap;
use std::slice::from_ref;

use laros_base::{ItemKind, Name};
use laros_diagnostics::messages::{T010, T015};
use laros_diagnostics::{Arg, BodyNode, Message, NoteId};
use laros_hir::{ExprId, MapKey, Path, TypeRef, TypeRefId};

use crate::cases::Union;
use crate::decl::{
    DeclDb, FieldDecl, TypeDeclKind, generic_object_of_literal, generic_record_of_literal,
    join_segments,
};
use crate::fits::{as_list_ty, std_adt_named};
use crate::library::is_written_with_braces;
use crate::ty::Ty;

use super::super::InferCtx;
use super::super::call::TypeParams;
use super::super::near_names::{left_of, name_in};
use super::super::pat::Matched;
use super::said_by;

impl InferCtx<'_> {
    /// The type of an item where the list `expected` is wanted, if it's one or unknown. In a `string | List<Part>`,
    /// that's a `Part`: no other member is a list. What goes as a `JsValue` has only parts that go as one.
    pub(in crate::infer) fn expected_item(&self, expected: Option<&Ty>) -> Option<Ty> {
        let list = self.expected_of_written(expected)?;
        if list.is_unknown() || list == Ty::JsValue {
            return Some(list);
        }
        if let Some(union) = Union::of(self.db, &list) {
            let members = union.cases().filter_map(|case| case.member);
            let mut items = members.filter_map(|ty| as_list_ty(&ty).cloned());
            return items.next().filter(|_| items.next().is_none());
        }
        as_list_ty(&list).cloned()
    }

    pub(in crate::infer::expr) fn type_list(
        &mut self,
        expr_id: ExprId,
        items: &[ExprId],
        expected: Option<&Ty>,
    ) -> Ty {
        let elem_exp = self.expected_item(expected);

        if items.is_empty() {
            if let Some(elem) = elem_exp {
                return std_adt_named("List", [elem]);
            }
            if let Some(exp) = expected {
                let orig = self.unifier.resolve_deep(exp);
                if !orig.contains_unknown() && !matches!(Matched::of(&orig).ty, Ty::Var(_)) {
                    self.emit_expr(
                        expr_id,
                        T010::Mismatch {
                            found: Arg::Ty("List".into()),
                            expected: Arg::Ty(self.print_ty(&orig)),
                        },
                    );
                    return Ty::Unknown;
                }
            } else {
                self.emit_expr(expr_id, T010::UnreadableEmptyList {});
                return std_adt_named("List", [Ty::Unknown]);
            }
            return std_adt_named("List", [Ty::Var(self.unifier.fresh())]);
        }

        let item_type = self.type_as_one(
            items.len(),
            elem_exp.as_ref(),
            |at| from_ref(&items[at]),
            |this, at, expected| this.type_or_check(items[at], expected),
        );
        match item_type {
            Ok(elem) => std_adt_named("List", [elem]),
            Err((first, second)) => {
                self.emit_expr(
                    expr_id,
                    T010::ListJoinMismatch {
                        first: Arg::Ty(self.print_ty(&first)),
                        second: Arg::Ty(self.print_ty(&second)),
                    },
                );
                std_adt_named("List", [Ty::Unknown])
            }
        }
    }

    pub(in crate::infer::expr) fn type_map(
        &mut self,
        expr_id: ExprId,
        entries: &[(MapKey, ExprId)],
        expected: Option<&Ty>,
    ) -> Ty {
        let expected = expected.map(|e| self.unifier.resolve_deep(e));
        let object = expected.as_ref();
        if let Some(object) = object.and_then(|ty| self.build_object(expr_id, entries, ty)) {
            return object;
        }
        let (key_exp, val_exp) = match self.expected_of_written(expected.as_ref()) {
            Some(Ty::Adt(adt)) if adt.def.is_std_named("Map") && adt.args.len() == 2 => {
                (Some(adt.args[0].clone()), Some(adt.args[1].clone()))
            }
            Some(Ty::Unknown) => (Some(Ty::Unknown), Some(Ty::Unknown)),
            Some(Ty::JsValue) => (None, Some(Ty::JsValue)),
            Some(_) | None => (None, None),
        };

        let keys = entries.iter().filter_map(|(key, _)| match key {
            MapKey::Value(key) => Some(*key),
            MapKey::Name(_) => None,
        });
        let keys: Vec<ExprId> = keys.collect();

        // An object of a package with any names is a map, and a bare name in its braces is a key.
        let takes_names = key_exp.as_ref() == Some(&Ty::STRING) && self.is_for_package(expr_id);
        // A type that isn't known may be a package's, and then braces with a bare name are its object.
        let has_names = !takes_names && keys.len() < entries.len();
        let object = expected.as_ref();
        let object = object.filter(|ty| has_names && ty.behind_null().is_unknown());
        if object.is_some() || has_names {
            let value_ty = key_exp
                .and(val_exp)
                .or_else(|| expected.as_ref().map(|_| Ty::Unknown));
            // One error is enough.
            let mut has_an_error = object.is_some();
            for (at, (key, value)) in (0..).zip(entries) {
                match key {
                    MapKey::Name(name) => {
                        if !has_an_error {
                            self.refuse_bare_key(expr_id, at, name);
                        }
                        has_an_error = true;
                    }
                    MapKey::Value(key) => {
                        let _ = self.type_expr(*key, Some(&Ty::Unknown));
                    }
                }
                let _ = self.type_expr(*value, value_ty.as_ref());
            }
            return object.cloned().unwrap_or(Ty::Unknown);
        }

        let key = self.type_as_one(
            keys.len(),
            key_exp.as_ref(),
            |at| from_ref(&keys[at]),
            |this, at, expected| this.type_or_check(keys[at], expected),
        );
        let key = key.unwrap_or_else(|(first, second)| {
            let [first, second] = [first, second].map(|ty| Arg::Ty(self.print_ty(&ty)));
            self.emit_expr(expr_id, T010::MapKeyJoinMismatch { first, second });
            Ty::Unknown
        });
        let value = self.type_as_one(
            entries.len(),
            val_exp.as_ref(),
            |at| from_ref(&entries[at].1),
            |this, at, expected| this.type_or_check(entries[at].1, expected),
        );
        let value = value.unwrap_or_else(|(first, second)| {
            let [first, second] = [first, second].map(|ty| Arg::Ty(self.print_ty(&ty)));
            self.emit_expr(expr_id, T010::MapValueJoinMismatch { first, second });
            Ty::Unknown
        });
        let map = std_adt_named("Map", [key, value]);
        if key_exp.is_none() {
            let from = keys
                .into_iter()
                .chain(entries.iter().map(|(_, value)| *value));
            self.check_made_keys(expr_id, &map, from, None);
        }
        map
    }

    /// Whether `{}` is a value where `expected` is: a map, or a package's object.
    pub(in crate::infer) fn takes_braces(&self, expected: &Ty) -> bool {
        let ty = Matched::of(&self.unifier.resolve_deep(expected)).ty;
        matches!(&ty, Ty::Adt(adt) if adt.def.is_std_named("Map"))
            || self.object_of_braces(&ty, &[]).is_some()
            || ty.contains_unknown()
            || ty.contains_var()
    }

    /// "Where a map is meant, a key is a value, so a bare name there is an error" (Language specification →
    /// Expressions → Literals): `name`, in front of the entry `at` of the map `expr_id`.
    fn refuse_bare_key(&mut self, expr_id: ExprId, at: u32, name: &Name) {
        let name = name.clone();
        let message: Message = if name.is_capitalized() {
            T010::BareCaseKey { name }.into()
        } else {
            T010::BareKey { name }.into()
        };
        let node = BodyNode::ExprName {
            expr: expr_id.into_raw(),
            name: at,
        };
        self.emit_at_node(node, message);
    }

    pub(in crate::infer::expr) fn type_empty_braces(
        &mut self,
        expr_id: ExprId,
        expected: Option<&Ty>,
    ) -> Ty {
        if let Some(exp) = expected {
            let r = self.unifier.resolve_deep(exp);
            if let Some(object) = self.build_object(expr_id, &[], &r) {
                return object;
            }
            if self.takes_braces(&r) {
                return r;
            }
            if Matched::of(&r).ty == Ty::JsValue {
                return std_adt_named("Map", [Ty::STRING, Ty::JsValue]);
            }
            // Concrete non-Map expected type (e.g. `number x = {}` or zero-field record `Empty e = {}`).
            self.emit_expr(
                expr_id,
                T010::Mismatch {
                    found: Arg::Ty("Map".into()),
                    expected: Arg::Ty(self.print_ty(&r)),
                },
            );
            return Ty::Unknown;
        }
        self.emit_expr(expr_id, T010::UnreadableEmptyMap {});
        Ty::Unknown
    }

    pub(in crate::infer::expr) fn type_record_lit(
        &mut self,
        expr_id: ExprId,
        ty_ref: TypeRefId,
        fields: &[(Name, ExprId)],
        expected: Option<&Ty>,
    ) -> Ty {
        if let Some(union) = self.build_case(expr_id, ty_ref, fields, expected) {
            return union;
        }
        let left_open = generic_record_of_literal(self.db, self.body, self.res, ty_ref);
        let rec_ty = if let Some(def) = left_open {
            let signature = def.key().map(|key| self.db.signature(key));
            let targs = self.fresh_type_args(signature.as_ref().map_or(&[], |it| it.type_params()));
            let record = Ty::adt(def, targs);
            if let Some(expected) = said_by(expected) {
                self.unifier.solve_vars(&record, expected);
            }
            record
        } else {
            self.lower_type_ref(ty_ref)
        };
        let rec_r = self.unifier.resolve_deep(&rec_ty);
        if let Ty::Adt(adt) = &rec_r
            && is_written_with_braces(&adt.def)
            && let Some(key) = adt.def.key()
            && let Some(decl) = self.db.type_decl(key)
            && let TypeDeclKind::Record {
                fields: decl_fields,
                ..
            } = &decl.kind
        {
            let of_error = self.fields_of_field_error(expr_id, &adt.def, decl_fields, fields);
            let decl_fields = of_error.as_deref().unwrap_or(decl_fields);
            let type_of = |name: &Name| {
                let field = decl_fields.iter().find(|field| field.name == *name)?;
                Some(field.ty.subst_params(&adt.args))
            };
            let values = fields.iter();
            let values: Vec<(ExprId, Ty)> = values
                .filter_map(|(name, value)| Some((*value, type_of(name)?)))
                .collect();
            let mut read = BTreeMap::new();
            let signature = self.db.signature(key);
            let type_params = TypeParams {
                of: adt.def.name(),
                params: signature.type_params(),
                tys: &adt.args,
                without_code: None,
            };
            for mistake in self.solve_type_params(&type_params, &values, &mut read) {
                self.emit_expr(expr_id, mistake);
            }

            let has_lost_part = decl.has_lost_part;
            self.check_fields(expr_id, &rec_r, decl_fields, fields, &read, has_lost_part);
            return rec_r;
        }
        if let Some(object) = self.build_generic(expr_id, ty_ref, fields, expected) {
            return object;
        }
        if let Some(object) = self.build_named(expr_id, &rec_r, fields, expected) {
            return object;
        }
        if let TypeRef::Named { path, .. } = &self.body.types[ty_ref]
            && !rec_r.is_unknown()
        {
            self.emit_expr(expr_id, self.not_made_with_braces(path, &rec_r));
        }
        for (_, value) in fields {
            let _ = self.type_expr(*value, Some(&Ty::Unknown));
        }
        rec_r
    }

    /// Builds the object of a package whose type stands in front of its braces without `< >`, like `Column { … }`: its
    /// fields say what the type arguments are. One that none of them says is what it is by default.
    fn build_generic(
        &mut self,
        expr_id: ExprId,
        ty_ref: TypeRefId,
        fields: &[(Name, ExprId)],
        expected: Option<&Ty>,
    ) -> Option<Ty> {
        let (ty, open) = generic_object_of_literal(self.db, self.body, self.res, ty_ref)?;
        let mut args = ty.args.to_vec();
        for param in &open {
            args[param.id.0 as usize] = Ty::Var(self.unifier.fresh());
        }
        let object = Ty::adt(ty.def.clone(), args.clone());
        let object = self.build_named(expr_id, &object, fields, expected);
        for param in open {
            let arg = self.unifier.resolve_deep(&args[param.id.0 as usize]);
            if let (Ty::Var(var), Some(by_default)) = (arg, param.left_open) {
                self.unifier.bind(var, by_default.subst_params(&args));
            }
        }
        object
    }

    /// What's said where the braces behind the name `written` can't make a `ty`: how code makes one.
    fn not_made_with_braces(&self, written: &Path, ty: &Ty) -> Message {
        let name = join_segments(&written.segments);
        if let Some(union) = Union::of(self.db, ty) {
            let cases = Arg::names(NoteId::Names, union.names_to_write());
            return T015::BracesForUnion { name, cases }.into();
        }
        if let Ty::Adt(adt) = ty
            && (adt.def.key()).is_some_and(|key| key.kind == ItemKind::Newtype)
        {
            return T015::BracesForCall { name }.into();
        }
        T010::TypeForAValue { name }.into()
    }

    /// Checks the fields that braces give an `object` which declares `declared`: that each is one of them and fits,
    /// and that none is missing. What `read` has is typed already, and a name of an object that `has_lost_part` may
    /// be the lost one.
    pub(in crate::infer) fn check_fields(
        &mut self,
        expr_id: ExprId,
        object: &Ty,
        declared: &[FieldDecl],
        written: &[(Name, ExprId)],
        read: &BTreeMap<ExprId, Ty>,
        has_lost_part: bool,
    ) {
        let field_of = |name: &Name| declared.iter().find(|field| field.name == *name);
        let names = || written.iter().map(|(name, _)| name);
        let fields: Vec<Name> = declared.iter().map(|field| field.name.clone()).collect();
        let left = left_of(fields.iter(), names());
        // The fields that the written names mean, also where one is misspelled.
        let mut meant = Vec::new();
        for (at, (name, value)) in written.iter().enumerate() {
            let mut name = name.clone();
            if field_of(&name).is_none() && !has_lost_part {
                let node = name_in(expr_id, at);
                let near = self.emit_no_field(node, object, &name, &fields, &left);
                name = near.unwrap_or(name);
            }
            if let Some(field) = field_of(&name) {
                self.check_value(*value, &field.ty_in(object), read);
            } else {
                let _ = self.type_expr(*value, None);
            }
            meant.push(name);
        }
        for field in declared {
            let is_written = meant.contains(&field.name);
            if !is_written && !field.has_default && !field.name.is_missing() {
                self.emit_expr(
                    expr_id,
                    T015::MissingField {
                        record: Arg::Ty(self.print_ty(object)),
                        field: field.name.clone(),
                    },
                );
            }
        }
    }
}
