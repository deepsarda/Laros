//! Lowering syntactic `TypeRef` nodes from a signature body into Salsa-free [`Ty`] values.

use laros_base::{ItemKey, ItemKind, Name};
use laros_diagnostics::{
    Anchor, Arg, BodyNode, BodyPart, BodyRef, Code, Diagnostic,
    messages::{L001, S035, T001, T002, T010, T014, T045},
    nearest_name,
};
use laros_hir::{
    Body, BodyResolution, CurrencyId, FileBinding, ImportTarget, Resolution, StdId, StdKind,
    StdStatus, TypeRef, TypeRefId,
};

use crate::cases::Union;
use crate::library::{
    is_an_interface, is_written_with_braces, left_off, members_of, type_of_the_language,
    type_params_of,
};
use crate::packages::{
    is_of_a_package, names_of_types, path_of_binding_file, type_named, type_of_browser,
};
use crate::ty::{Ty, TypeDefId, TypeParamId};

use super::DeclDb;

/// Context for lowering written types inside one declaration's signature body.
pub(super) struct TyLowerCtx<'a> {
    pub(super) db: &'a dyn DeclDb,
    pub(super) body_ref: BodyRef,
    pub(super) body: &'a Body,
    pub(super) resolution: &'a BodyResolution,
    pub(super) type_params: &'a [Name],
    /// The whole type of the component's prop that's being lowered, without its `?`.
    pub(super) prop: Option<TypeRefId>,
    pub(super) diagnostics: &'a mut Vec<Diagnostic>,
}

/// Resolves a namespace-imported Laros item (`import * as m from "./m"`; `m.Foo`) strictly
/// through `file_exports` so the cross-file Salsa firewall is preserved.
pub(super) fn resolve_namespace_item(
    db: &dyn DeclDb,
    ext: &FileBinding,
    segments: &[Name],
) -> Option<ItemKey> {
    let FileBinding::ImportedNamespace {
        target: ImportTarget::LarosFile { file, .. },
    } = ext
    else {
        return None;
    };
    if segments.len() != 2 {
        return None;
    }
    let member_name = &segments[1];
    let exports = db.file_exports(file)?;
    exports.get(member_name).map(|entry| entry.item.clone())
}

/// Whether `name` is a case of `of`, as `Expired` is in `OrderError.Expired`, or a type by itself, as `Usd` is in
/// `Currency.Usd`. `None` where `of` has neither. It reads what the declaration writes, and not what that
/// means, so a declaration may ask it about itself.
fn is_a_case(db: &dyn DeclDb, of: &TypeDefId, name: &Name) -> Option<bool> {
    if is_of_a_package(of) {
        let (_, case) = Union::of(db, &Ty::adt(of.clone(), []))?.case_named(name.as_str())?;
        return Some(!case.is_a_type());
    }
    if of.is_std(StdId::CURRENCY) {
        return CurrencyId::of(name.as_str()).map(|_| false);
    }
    let key = of.key()?;
    let body = db.signature_body(key);
    let mut types = body.signature_types.members.iter().filter_map(|it| it.ty);
    let is_type = types.any(|ty| body.written_type(ty).as_deref() == Some(name.as_str()));
    (key.kind == ItemKind::Union).then_some(!is_type)
}

impl TyLowerCtx<'_> {
    pub(super) fn lower(&mut self, ty_id: TypeRefId) -> Ty {
        let ty = laros_base::maybe_grow(|| self.lower_inner(ty_id));
        if ty.is_too_large() && !is_told(self.diagnostics) {
            self.emit_body(T045 {}, ty_id);
        }
        ty
    }

    /// The type that is written as `segments`, like `Stripe.Checkout.Session`, where the first one is what the import
    /// path `path` exports as `first`, or all that it exports. `Unknown` where nobody has saved its types.
    fn lower_import(
        &mut self,
        ty_id: TypeRefId,
        path: &str,
        first: Option<&Name>,
        segments: &[Name],
        args: &[TypeRefId],
    ) -> Ty {
        let args: Vec<Ty> = args.iter().map(|&arg| self.lower(arg)).collect();
        let Some(exports) = self.db.package_exports(path) else {
            return Ty::Unknown;
        };
        let names = first.into_iter().chain(&segments[1..]).map(Name::as_str);
        let names: Vec<&str> = names.collect();
        let name = names.join(".");
        if exports.get(path, &name).is_none() {
            // The first of them that isn't in the one before it. The import has its own error for the very first.
            let missing = (1..names.len()).find(|&at| {
                let front = names[..at].join(".");
                let mut inside = exports.names_in(path, &front);
                at + 1 == names.len() || !inside.any(|it| it == names[at])
            });
            if let Some(at) = missing {
                let front = names[..at].join(".");
                let inside: Vec<&str> = exports.names_in(path, &front).collect();
                // Nothing is known about what's in a type that couldn't be read.
                let front = exports.get(path, &front).and_then(|it| it.ty.as_ref());
                if !inside.is_empty() || front.is_some_and(|ty| !ty.is_unknown()) {
                    let of = &segments[..segments.len() - names.len() + at];
                    let ty = Arg::Ty(join_segments(of).into());
                    // One that only holds types is no type itself.
                    let others = inside.into_iter().filter(|it| *it != names[at]);
                    self.report_no_type(ty_id, ty, Name::new(names[at]), others);
                }
            }
        }
        exports.type_with(path, &name, args)
    }

    fn lower_inner(&mut self, ty_id: TypeRefId) -> Ty {
        match &self.body.types[ty_id] {
            TypeRef::Missing => Ty::Unknown,
            TypeRef::Nullable(inner) => Ty::nullable(self.lower(*inner)),
            TypeRef::Function { params, ret } => {
                let lowered_params: Box<[Ty]> = params.iter().map(|&p| self.lower(p)).collect();
                let lowered_ret = self.lower(*ret);
                Ty::func(lowered_params, lowered_ret)
            }
            TypeRef::Named { path, args } => self.lower_named(ty_id, &path.segments, args),
        }
    }

    fn lower_named(&mut self, ty_id: TypeRefId, segments: &[Name], args: &[TypeRefId]) -> Ty {
        let Some(res) = self.resolution.type_resolutions.get(ty_id) else {
            return Ty::Unknown;
        };
        // A type of the project or of the library has no dot (Types → Writing types, rule 6), nor has a case of a
        // package's union.
        let is_import = matches!(res, Resolution::External(_));
        let is_type = is_import
            || matches!(res, Resolution::Item(key) if key.kind.is_type())
            || matches!(res, Resolution::Std(id) if id.kind() == StdKind::Type);
        let front = if is_import {
            segments.len().saturating_sub(1)
        } else {
            1
        };
        if let Some((of @ [_, behind @ ..], [last, ..])) = segments.split_at_checked(front)
            && let Some(def) = type_named(self.db, res, behind).filter(|_| is_type)
        {
            let (of, name) = (Name::new(&join_segments(of)), join_segments(segments));
            let last = last.clone();
            match is_a_case(self.db, &def, &last) {
                Some(true) => self.emit_body(T002::Case { name, union: of }, ty_id),
                Some(false) => self.emit_body(T002::Alone { name: last, of }, ty_id),
                None => self.emit_body(T002::NothingInIt { name: last, of }, ty_id),
            }
            return Ty::Unknown;
        }

        match res {
            Resolution::TypeParam(name) => {
                if !args.is_empty() {
                    self.emit_body(T001::HigherKinded { name: name.clone() }, ty_id);
                    return Ty::Unknown;
                }
                self.type_params
                    .iter()
                    .rposition(|tp| tp == name)
                    .map_or(Ty::Unknown, |idx| Ty::Param(TypeParamId(idx as u32)))
            }
            Resolution::SelfType => {
                if !args.is_empty() {
                    self.emit_arity_error(ty_id, "Self".to_owned(), 0, 0, args.len());
                    return Ty::Unknown;
                }
                Ty::SelfTy
            }
            Resolution::Currency(currency) => {
                if !args.is_empty() {
                    self.emit_arity_error(ty_id, currency.name().to_owned(), 0, 0, args.len());
                    return Ty::Unknown;
                }
                Ty::adt(TypeDefId::Currency(*currency), [])
            }
            // `dom.HTMLCanvasElement`
            Resolution::Std(StdId::DOM) if segments.len() > 1 => {
                let args: Vec<Ty> = args.iter().map(|&arg| self.lower(arg)).collect();
                let name = Name::new(&join_segments(&segments[1..]));
                let ty = type_of_browser(self.db, name.as_str(), args);
                ty.unwrap_or_else(|| {
                    if !name.is_missing() {
                        self.report_no_type(ty_id, Arg::Ty("dom".into()), name, names_of_types());
                    }
                    Ty::Unknown
                })
            }
            Resolution::Std(std_id) => self.lower_std(ty_id, *std_id, segments, args),
            Resolution::Item(item_key) => self.lower_item(ty_id, item_key, segments, args),
            Resolution::External(ext) => {
                if let Some(target_key) = resolve_namespace_item(self.db, ext, segments) {
                    return self.lower_item(ty_id, &target_key, segments, args);
                }
                match ext {
                    FileBinding::ImportedNamespace {
                        target: ImportTarget::LarosFile { .. },
                    } if segments.len() == 1 => {
                        self.emit_body(
                            T002::AnythingElse {
                                name: join_segments(segments),
                                kind: "a module",
                            },
                            ty_id,
                        );
                        Ty::Unknown
                    }
                    FileBinding::Asset { .. } => {
                        self.emit_body(
                            T002::AnythingElse {
                                name: join_segments(segments),
                                kind: "an asset",
                            },
                            ty_id,
                        );
                        Ty::Unknown
                    }
                    FileBinding::PackageImport {
                        package,
                        export_name,
                    } => {
                        let name = export_name.clone();
                        let name = name.unwrap_or_else(|| Name::new("default"));
                        self.lower_import(ty_id, package, Some(&name), segments, args)
                    }
                    FileBinding::ImportedNamespace {
                        target: ImportTarget::Package(package),
                    } => self.lower_import(ty_id, package, None, segments, args),
                    FileBinding::BindingFileExport { file, export_name } => {
                        let path = path_of_binding_file(file);
                        self.lower_import(ty_id, &path, Some(export_name), segments, args)
                    }
                    FileBinding::ImportedNamespace {
                        target: ImportTarget::BindingFile(file),
                    } => {
                        let path = path_of_binding_file(file);
                        self.lower_import(ty_id, &path, None, segments, args)
                    }
                    FileBinding::LocalItem(_)
                    | FileBinding::ImportedItem(_)
                    | FileBinding::ImportedNamespace { .. }
                    | FileBinding::ImportError => Ty::Unknown,
                }
            }
            Resolution::Local(_) => {
                let name = join_segments(segments);
                self.emit_body(
                    T002::AnythingElse {
                        name,
                        kind: "a value",
                    },
                    ty_id,
                );
                Ty::Unknown
            }
            Resolution::CaseWaiting | Resolution::FieldWaiting | Resolution::Unknown => Ty::Unknown,
        }
    }

    /// Says that nothing in `ty` is called `name`, where the types that it has are `names`.
    fn report_no_type<'n>(
        &mut self,
        ty_id: TypeRefId,
        ty: Arg,
        name: Name,
        names: impl IntoIterator<Item = &'n str>,
    ) {
        if let Some(near) = nearest_name(name.as_str(), names) {
            let near = Name::new(near);
            self.emit_body(T014::Near { ty, name, near }, ty_id);
        } else {
            self.emit_body(T014::NoSuchMember { ty, name }, ty_id);
        }
    }

    fn lower_std(
        &mut self,
        ty_id: TypeRefId,
        std_id: StdId,
        segments: &[Name],
        args: &[TypeRefId],
    ) -> Ty {
        // Dotted `content.Recipe` resolves to module `StdId` at head.
        if std_id == StdId::CONTENT && segments.len() > 1 {
            return Ty::Unknown;
        }
        let name = std_id.name();
        if let Some(own) = type_of_the_language(std_id) {
            if args.is_empty() {
                return own;
            }
            self.emit_arity_error(ty_id, name.to_owned(), 0, 0, args.len());
            return Ty::Unknown;
        }

        if std_id.status() == StdStatus::Later {
            match name {
                "Component" => self.emit_body(S035::Component {}, ty_id),
                _ => self.emit_body(S035::Type { name }, ty_id),
            }
            return Ty::Unknown;
        }

        let Some(params) = type_params_of(std_id) else {
            self.emit_body(
                T002::AnythingElse {
                    name: join_segments(segments),
                    kind: std_kind_label(std_id.kind()),
                },
                ty_id,
            );
            return Ty::Unknown;
        };

        if is_an_interface(std_id) {
            let name = join_segments(segments);
            self.emit_body(T002::Interface { name }, ty_id);
            return Ty::Unknown;
        }

        let max = params.len();
        let may_be_left_off = |param: &Name| std_id.is_live() && left_off(param).is_some();
        let min = params
            .iter()
            .take_while(|param| !may_be_left_off(param))
            .count();
        let found = args.len();

        if found < min || found > max {
            self.emit_arity_error(ty_id, name.to_owned(), min, max, found);
            return Ty::Unknown;
        }

        let mut lowered: Vec<Ty> = args.iter().map(|&a| self.lower(a)).collect();
        lowered.extend(params[found..].iter().filter_map(left_off));

        // Its type argument is one currency, or `Currency` (Types → Money and Currency, rule 1).
        if std_id == StdId::MONEY
            && let ([currency], [at]) = (&mut lowered[..], args)
            && !matches!(currency, Ty::Param(_))
            && !currency.contains_unknown()
            && members_of(currency).is_none_or(|(def, _)| !def.is_std(StdId::CURRENCY))
            && let Some(found) = self.body.written_type(*at)
        {
            let [found, expected] = [found.as_str(), "Currency"].map(|ty| Arg::Ty(ty.into()));
            self.emit_body(T010::Mismatch { found, expected }, *at);
            *currency = Ty::Unknown;
        }

        if name == "Pii" {
            let inner = lowered.into_iter().next().unwrap_or(Ty::Unknown);
            if let Ty::Nullable(non_null) = inner {
                let inner_printed = crate::ty::print_ty(&non_null);
                self.emit_body(
                    L001 {
                        inner: Arg::Ty(inner_printed),
                    },
                    ty_id,
                );
                return Ty::nullable(Ty::pii(non_null.as_ref().clone()));
            }
            return Ty::pii(inner);
        }
        if name == "Field" && self.prop != Some(ty_id) {
            self.emit_body(T001::FieldIsAProp {}, ty_id);
            return Ty::Unknown;
        }
        if name == "Owned" {
            return Ty::owned(lowered.into_iter().next().unwrap_or(Ty::Unknown));
        }

        Ty::adt(TypeDefId::Std(std_id), lowered)
    }

    fn lower_item(
        &mut self,
        ty_id: TypeRefId,
        item_key: &ItemKey,
        segments: &[Name],
        args: &[TypeRefId],
    ) -> Ty {
        if !item_key.kind.is_type() {
            self.emit_body(
                T002::AnythingElse {
                    name: join_segments(segments),
                    kind: item_kind_label(item_key.kind),
                },
                ty_id,
            );
            return Ty::Unknown;
        }

        if item_key.kind == ItemKind::Interface {
            let name = join_segments(segments);
            self.emit_body(T002::Interface { name }, ty_id);
            return Ty::Unknown;
        }

        // Firewall: reads ONLY `signature(item_key)` (type parameter count), never `type_decl`!
        let target_sig = self.db.signature(item_key);
        let expected = target_sig.type_param_count();
        let found = args.len();

        if found != expected {
            let item = self.db.item(item_key);
            if !item.is_some_and(|item| item.has_lost_part) {
                self.emit_arity_error(ty_id, join_segments(segments), expected, expected, found);
            }
            return Ty::Unknown;
        }

        let lowered: Box<[Ty]> = args.iter().map(|&a| self.lower(a)).collect();
        Ty::adt(TypeDefId::Item(item_key.clone()), lowered)
    }

    fn emit_arity_error(
        &mut self,
        ty_id: TypeRefId,
        name: String,
        min: usize,
        max: usize,
        found: usize,
    ) {
        if max == 0 {
            self.emit_body(
                T001::TakesNone {
                    name,
                    count: Arg::Count(found as u32),
                },
                ty_id,
            );
        } else {
            let expected = if min == max {
                if min == 1 {
                    "1 type".to_owned()
                } else {
                    format!("{min} types")
                }
            } else {
                format!("{min} to {max} types")
            };
            self.emit_body(
                T001::Range {
                    name,
                    expected,
                    found: Arg::Count(found as u32),
                },
                ty_id,
            );
        }
    }

    fn emit_body(&mut self, msg: impl Into<laros_diagnostics::Message>, ty_id: TypeRefId) {
        self.diagnostics.push(Diagnostic::new(
            msg,
            Anchor::Body {
                body: self.body_ref.clone(),
                node: BodyNode::Type(ty_id.into_raw()),
            },
        ));
    }
}

/// The generic record that a literal names without its type arguments: `Page` in `Page { items: users }`.
pub fn generic_record_of_literal(
    db: &dyn DeclDb,
    body: &Body,
    resolution: &BodyResolution,
    ty_id: TypeRefId,
) -> Option<TypeDefId> {
    let TypeRef::Named { path, args } = &body.types[ty_id] else {
        return None;
    };
    let named = resolution.type_resolutions.get(ty_id)?;
    let def = match named {
        Resolution::Item(key) => TypeDefId::Item(key.clone()),
        Resolution::Std(id) => TypeDefId::Std(*id),
        Resolution::External(binding) => {
            TypeDefId::Item(resolve_namespace_item(db, binding, &path.segments)?)
        }
        Resolution::Local(_)
        | Resolution::TypeParam(_)
        | Resolution::SelfType
        | Resolution::Currency(_)
        | Resolution::CaseWaiting
        | Resolution::FieldWaiting
        | Resolution::Unknown => return None,
    };
    let key = def.key()?;
    let is_record = key.kind == ItemKind::Record && is_written_with_braces(&def);
    let is_generic = is_record && !db.signature(key).type_params().is_empty();
    (args.is_empty() && is_generic).then_some(def)
}

/// Lowers a single [`TypeRefId`] inside a declaration's block body using the shared `TyLowerCtx`.
pub fn lower_body_type_ref(
    db: &dyn DeclDb,
    body_ref: BodyRef,
    body: &Body,
    resolution: &BodyResolution,
    type_params: &[Name],
    ty_id: TypeRefId,
    diagnostics: &mut Vec<Diagnostic>,
) -> Ty {
    let mut ctx = TyLowerCtx {
        db,
        body_ref,
        body,
        resolution,
        type_params,
        prop: None,
        diagnostics,
    };
    ctx.lower(ty_id)
}

/// Whether one of the `errors` is about a type that's too large. The types that it's a part of are, too.
pub(crate) fn is_told(errors: &[Diagnostic]) -> bool {
    errors.iter().any(|error| error.code() == Code::T045)
}

pub(super) fn signature_body_ref(item: &ItemKey) -> BodyRef {
    BodyRef {
        item: item.clone(),
        part: BodyPart::Signature,
    }
}

pub(crate) fn join_segments(segments: &[Name]) -> String {
    let mut out = String::new();
    for (i, seg) in segments.iter().enumerate() {
        if i > 0 {
            out.push('.');
        }
        out.push_str(seg.as_str());
    }
    out
}

pub(crate) const fn item_kind_label(kind: ItemKind) -> &'static str {
    match kind {
        ItemKind::Function => "a function",
        ItemKind::Component => "a component",
        ItemKind::Page => "a page",
        ItemKind::Layout => "a layout",
        ItemKind::Store => "a store",
        ItemKind::Record => "a record",
        ItemKind::Union => "a union",
        ItemKind::Newtype => "a newtype",
        ItemKind::Interface => "an interface",
        ItemKind::Impl => "an impl",
        ItemKind::Collection => "a collection",
        ItemKind::Tag => "a tag",
        ItemKind::Session => "a session",
        ItemKind::Cookie => "a cookie",
        ItemKind::Metric => "a metric",
        ItemKind::Config => "a config",
        ItemKind::Tokens => "a tokens block",
        ItemKind::Theme => "a theme",
        ItemKind::Test => "a test",
        ItemKind::Constant => "a value",
        ItemKind::Setup => "a setup statement",
    }
}

/// What a name of the library is that no library file declares as a type. One that the table lists as a type, like
/// `Optimistic`, only stands in front of a dot, as a module does.
const fn std_kind_label(kind: StdKind) -> &'static str {
    match kind {
        StdKind::Api => "a built-in function",
        StdKind::Component => "a built-in component",
        StdKind::Type | StdKind::Module => "a module",
    }
}
