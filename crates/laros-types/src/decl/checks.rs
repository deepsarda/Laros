//! Declaration-level checks (`decl_checks`): strictly reads declarations and signatures, NEVER
//! function/component bodies!

use std::collections::BTreeMap;

use laros_base::{ItemKey, ItemKind, Name};
use laros_diagnostics::{
    Anchor, Arg, BodyNode, Diagnostic, ItemPart,
    messages::{T003, T004, T005, T006, T007, T008, T009},
};
use laros_hir::Resolution;

use crate::stdlib::StdLib;
use crate::ty::TypeDefId;

use super::DeclDb;
use super::lower_ty::{item_kind_label, signature_body_ref};
use super::signature::{ConstraintSig, ItemSignatureKind, ParamSig};
use super::type_decl::TypeDeclKind;

/// Computes all declaration-level diagnostics for `key`.
#[must_use]
pub fn compute_decl_checks(db: &dyn DeclDb, key: &ItemKey) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    let Some(item) = db.item(key) else {
        return out;
    };

    // 1. Written-type diagnostics from `signature(key)`.
    let sig = db.signature(key);
    out.extend(sig.diagnostics.iter().cloned());

    // 2. Written-type diagnostics from `type_decl(key)`.
    if let Some(decl) = db.type_decl(key) {
        out.extend(decl.diagnostics.iter().cloned());
    }

    // 3. Signature-level checks by item kind.
    match &sig.kind {
        ItemSignatureKind::Function(fn_sig) => {
            check_default_param_order(key, &fn_sig.params, &mut out);
            check_constraints(db, key, &fn_sig.constraints, &mut out);
        }
        ItemSignatureKind::Component(_)
        | ItemSignatureKind::Page(_)
        | ItemSignatureKind::Layout(_) => {
            // Components, pages, and layouts receive props by name, so props with defaults may
            // precede required props or callback signatures (e.g. `number price = 5, void onSave()`).
        }
        ItemSignatureKind::Tag { params } => {
            check_default_param_order(key, params, &mut out);
        }
        ItemSignatureKind::Impl {
            interface,
            target_def,
            ..
        } => {
            check_impl(
                db,
                key,
                &item.inner,
                interface.as_ref(),
                target_def.as_ref(),
                &mut out,
            );
        }
        ItemSignatureKind::Record { .. }
        | ItemSignatureKind::Union { .. }
        | ItemSignatureKind::Newtype => {
            check_inhabited(db, key, &mut out);
            check_type_impl_members(db, key, &mut out);
        }
        ItemSignatureKind::Interface
        | ItemSignatureKind::Collection
        | ItemSignatureKind::Constant { .. }
        | ItemSignatureKind::Cookie { .. }
        | ItemSignatureKind::Metric { .. }
        | ItemSignatureKind::Session { .. }
        | ItemSignatureKind::Store
        | ItemSignatureKind::Config
        | ItemSignatureKind::Tokens
        | ItemSignatureKind::Theme
        | ItemSignatureKind::Test
        | ItemSignatureKind::Setup
        | ItemSignatureKind::Missing => {}
    }

    out
}

/// Checks that no required parameter appears after a parameter with a default (`T007`).
fn check_default_param_order(key: &ItemKey, params: &[ParamSig], out: &mut Vec<Diagnostic>) {
    let mut first_default: Option<(usize, &Name)> = None;
    for (idx, param) in params.iter().enumerate() {
        if param.is_lost || param.name.is_missing() {
            continue;
        }
        if param.has_default {
            if first_default.is_none() {
                first_default = Some((idx, &param.name));
            }
        } else if let Some((_, default_name)) = first_default {
            out.push(Diagnostic::new(
                T007 {
                    name: default_name.clone(),
                    required: param.name.clone(),
                },
                Anchor::Item {
                    item: key.clone(),
                    part: ItemPart::Param(idx as u32),
                },
            ));
        }
    }
}

/// Checks whether `def` is a usable interface (not `Live<T>`, not a non-interface type, module,
/// function, or currency), emitting `T003` at `anchor` if not. Returns `true` when usable.
fn check_is_usable_interface(
    def: &TypeDefId,
    display_name: &str,
    anchor: Anchor,
    out: &mut Vec<Diagnostic>,
) -> bool {
    match def {
        TypeDefId::Item(k) if k.kind == ItemKind::Interface => true,
        TypeDefId::Item(_) | TypeDefId::Currency(_) => {
            out.push(Diagnostic::new(
                T003::NotAnInterface {
                    name: display_name.to_owned(),
                },
                anchor,
            ));
            false
        }
        TypeDefId::Std(std_id) => match StdLib::get().lookup_type(*std_id) {
            Some(entry) if entry.is_interface && entry.is_constraint => true,
            Some(entry) if entry.is_interface => {
                out.push(Diagnostic::new(T003::LiveNotAConstraint {}, anchor));
                false
            }
            Some(_) | None => {
                out.push(Diagnostic::new(
                    T003::NotAnInterface {
                        name: display_name.to_owned(),
                    },
                    anchor,
                ));
                false
            }
        },
    }
}

/// Checks `where T is Interface` constraints (`T003`), staying silent on unresolved names
/// (`Resolution::Unknown` already carries `F034`).
fn check_constraints(
    db: &dyn DeclDb,
    key: &ItemKey,
    constraints: &[ConstraintSig],
    out: &mut Vec<Diagnostic>,
) {
    if constraints.is_empty() {
        return;
    }
    let sig_res = db.signature_resolution(key);
    let body_ref = signature_body_ref(key);
    for c in constraints {
        let anchor = Anchor::Body {
            body: body_ref.clone(),
            node: BodyNode::Type(c.interface_ty_ref.into_raw()),
        };
        if let Some(iface_def) = &c.interface {
            check_is_usable_interface(iface_def, c.interface_name.as_str(), anchor, out);
        } else if !c.interface_name.is_missing()
            && matches!(
                sig_res.type_resolutions.get(c.interface_ty_ref),
                Some(
                    Resolution::TypeParam(_)
                        | Resolution::SelfType
                        | Resolution::Local(_)
                        | Resolution::External(_)
                )
            )
        {
            out.push(Diagnostic::new(
                T003::NotAnInterface {
                    name: c.interface_name.clone(),
                },
                anchor,
            ));
        }
    }
}

/// Checks an `impl` block's target kind, generic restriction, interface validity, duplicate `impl`,
/// and missing interface methods.
fn check_impl(
    db: &dyn DeclDb,
    key: &ItemKey,
    methods: &[laros_hir::Item],
    interface: Option<&TypeDefId>,
    target_def: Option<&TypeDefId>,
    out: &mut Vec<Diagnostic>,
) {
    let sig_body = db.signature_body(key);
    let sig_res = db.signature_resolution(key);
    let target_anchor = Anchor::Item {
        item: key.clone(),
        part: ItemPart::Name,
    };

    // 1. Validate target (`T005`, complementing `F061` for cross-file/built-in/external types).
    match target_def {
        Some(TypeDefId::Item(target_key))
            if !matches!(
                target_key.kind,
                ItemKind::Record | ItemKind::Union | ItemKind::Newtype
            ) =>
        {
            out.push(Diagnostic::new(
                T005::NotAType {
                    name: target_key
                        .name
                        .ident()
                        .map_or("<missing>", |n| n.as_str())
                        .to_owned(),
                    kind: item_kind_label(target_key.kind),
                },
                target_anchor,
            ));
            return;
        }
        Some(TypeDefId::Item(target_key)) => {
            if target_key.file == key.file && db.signature(target_key).type_param_count() > 0 {
                out.push(Diagnostic::new(
                    T005::Generic {
                        name: target_key
                            .name
                            .ident()
                            .map_or("<missing>", |n| n.as_str())
                            .to_owned(),
                    },
                    target_anchor,
                ));
                return;
            }
        }
        Some(TypeDefId::Currency(c)) => {
            out.push(Diagnostic::new(
                T005::NotAType {
                    name: c.name().to_owned(),
                    kind: "a built-in currency",
                },
                target_anchor,
            ));
            return;
        }
        Some(TypeDefId::Std(std_id))
            if *std_id != laros_hir::StdId::DOM
                && !matches!(std_id.kind(), laros_hir::StdKind::Type) =>
        {
            out.push(Diagnostic::new(
                T005::NotAType {
                    name: std_id.name().to_owned(),
                    kind: match std_id.kind() {
                        laros_hir::StdKind::Api => "a built-in function",
                        laros_hir::StdKind::Type => "a built-in type",
                        laros_hir::StdKind::Component => "a built-in component",
                        laros_hir::StdKind::Module => "a module",
                    },
                },
                target_anchor,
            ));
            return;
        }
        Some(TypeDefId::Std(_)) | None => {}
    }

    // 2. Validate interface (`T003`), including unresolved type-param interface names.
    let body_ref = signature_body_ref(key);
    let Some(iface_ty_ref) = sig_body.signature_types.interface else {
        return;
    };
    let iface_anchor = Anchor::Body {
        body: body_ref,
        node: BodyNode::Type(iface_ty_ref.into_raw()),
    };

    let Some(iface_def) = interface else {
        match sig_res.type_resolutions.get(iface_ty_ref) {
            Some(Resolution::TypeParam(name)) => {
                out.push(Diagnostic::new(
                    T003::NotAnInterface { name: name.clone() },
                    iface_anchor,
                ));
            }
            Some(Resolution::External(_)) => {
                let name = match &sig_body.types[iface_ty_ref] {
                    laros_hir::TypeRef::Named { path, .. } => {
                        super::lower_ty::join_segments(&path.segments)
                    }
                    laros_hir::TypeRef::Nullable(_)
                    | laros_hir::TypeRef::Function { .. }
                    | laros_hir::TypeRef::Missing => "<missing>".to_owned(),
                };
                out.push(Diagnostic::new(T003::NotAnInterface { name }, iface_anchor));
            }
            Some(
                Resolution::Item(_)
                | Resolution::Local(_)
                | Resolution::SelfType
                | Resolution::Std(_)
                | Resolution::Currency(_)
                | Resolution::CaseWaiting
                | Resolution::FieldWaiting
                | Resolution::Unknown,
            )
            | None => {}
        }
        return;
    };

    if !check_is_usable_interface(iface_def, iface_def.name(), iface_anchor, out) {
        return;
    }

    let Some(target_def @ TypeDefId::Item(target_key)) = target_def else {
        return;
    };
    if target_key.file != key.file {
        return;
    }

    // 3. Duplicate `impl Interface for Type` (`T004`).
    let impls = db.impls_of(target_def);
    if let Some(first_block) = impls
        .interfaces()
        .find(|b| b.interface.as_ref() == Some(iface_def))
        && first_block.impl_key != *key
    {
        let first_line = Arg::Line(Anchor::Item {
            item: first_block.impl_key.clone(),
            part: ItemPart::Whole,
        });
        out.push(Diagnostic::new(
            T004 {
                interface: iface_def.name().to_owned(),
                r#type: target_def.name().to_owned(),
                first: first_line,
            },
            Anchor::Item {
                item: key.clone(),
                part: ItemPart::Name,
            },
        ));
        return;
    }

    // 4. Missing interface methods (`T009`).
    let defined: BTreeMap<&str, ()> = methods
        .iter()
        .filter(|m| !m.name.is_missing())
        .map(|m| (m.name.as_str(), ()))
        .collect();

    if let TypeDefId::Item(iface_key) = iface_def
        && let Some(iface_decl) = db.type_decl(iface_key)
        && let TypeDeclKind::Interface {
            methods: req_methods,
        } = &iface_decl.kind
    {
        for req in req_methods {
            if !req.name.is_missing() && !defined.contains_key(req.name.as_str()) {
                out.push(Diagnostic::new(
                    T009 {
                        interface: iface_def.name().to_owned(),
                        r#type: target_def.name().to_owned(),
                        method: req.name.clone(),
                    },
                    Anchor::Item {
                        item: key.clone(),
                        part: ItemPart::Name,
                    },
                ));
            }
        }
    } else if let TypeDefId::Std(std_id) = iface_def
        && std_id.name() == "Comparable"
        && !defined.contains_key("compare")
    {
        out.push(Diagnostic::new(
            T009 {
                interface: iface_def.name().to_owned(),
                r#type: target_def.name().to_owned(),
                method: "compare",
            },
            Anchor::Item {
                item: key.clone(),
                part: ItemPart::Name,
            },
        ));
    }
}

/// Checks method-vs-field, method-vs-method, and method-vs-built-in collisions across all `impl`
/// blocks of a user type (`T006`) in written source order.
fn check_type_impl_members(db: &dyn DeclDb, key: &ItemKey, out: &mut Vec<Diagnostic>) {
    let def = TypeDefId::Item(key.clone());
    let impls = db.impls_of(&def);
    if impls.blocks.is_empty() {
        return;
    }

    let type_name = key.name.ident().map_or("<missing>", |n| n.as_str());
    let decl = db.type_decl(key);
    let field_names: Vec<&Name> = match decl.as_deref().map(|d| &d.kind) {
        Some(TypeDeclKind::Record { fields, .. }) => fields.iter().map(|f| &f.name).collect(),
        Some(
            TypeDeclKind::Union { .. }
            | TypeDeclKind::Newtype { .. }
            | TypeDeclKind::Interface { .. }
            | TypeDeclKind::Collection { .. },
        )
        | None => Vec::new(),
    };
    let builtin_member: Option<&'static str> = match key.kind {
        ItemKind::Record => Some("with"),
        ItemKind::Newtype => Some("value"),
        ItemKind::Function
        | ItemKind::Component
        | ItemKind::Page
        | ItemKind::Layout
        | ItemKind::Store
        | ItemKind::Union
        | ItemKind::Interface
        | ItemKind::Impl
        | ItemKind::Collection
        | ItemKind::Tag
        | ItemKind::Session
        | ItemKind::Cookie
        | ItemKind::Metric
        | ItemKind::Config
        | ItemKind::Tokens
        | ItemKind::Theme
        | ItemKind::Test
        | ItemKind::Constant
        | ItemKind::Setup => None,
    };

    let mut seen_methods: BTreeMap<Name, ItemKey> = BTreeMap::new();
    for block in &impls.blocks {
        for method in &block.methods {
            if method.name.is_missing() {
                continue;
            }
            if field_names.contains(&&method.name) {
                out.push(Diagnostic::new(
                    T006::Field {
                        r#type: type_name.to_owned(),
                        name: method.name.clone(),
                    },
                    Anchor::Item {
                        item: method.key.clone(),
                        part: ItemPart::Name,
                    },
                ));
                continue;
            }
            if builtin_member == Some(method.name.as_str()) {
                out.push(Diagnostic::new(
                    T006::BuiltIn {
                        r#type: type_name.to_owned(),
                        name: method.name.clone(),
                    },
                    Anchor::Item {
                        item: method.key.clone(),
                        part: ItemPart::Name,
                    },
                ));
                continue;
            }
            if let Some(first_key) = seen_methods.get(&method.name) {
                out.push(Diagnostic::new(
                    T006::Method {
                        r#type: type_name.to_owned(),
                        name: method.name.clone(),
                        first: Arg::Line(Anchor::Item {
                            item: first_key.clone(),
                            part: ItemPart::Name,
                        }),
                    },
                    Anchor::Item {
                        item: method.key.clone(),
                        part: ItemPart::Name,
                    },
                ));
            } else {
                seen_methods.insert(method.name.clone(), method.key.clone());
            }
        }
    }
}

/// Checks whether a user-declared `record`, `union`, or `newtype` is uninhabited (`T008`).
fn check_inhabited(db: &dyn DeclDb, key: &ItemKey, out: &mut Vec<Diagnostic>) {
    let def = TypeDefId::Item(key.clone());
    if !db.inhabited(&def).is_trivially_false() {
        return;
    }
    let name = key
        .name
        .ident()
        .map_or("<missing>", |n| n.as_str())
        .to_owned();
    let msg = match key.kind {
        ItemKind::Record => laros_diagnostics::Message::from(T008::Record { name }),
        ItemKind::Union => laros_diagnostics::Message::from(T008::Union { name }),
        ItemKind::Newtype => laros_diagnostics::Message::from(T008::Newtype { name }),
        ItemKind::Function
        | ItemKind::Component
        | ItemKind::Page
        | ItemKind::Layout
        | ItemKind::Store
        | ItemKind::Interface
        | ItemKind::Impl
        | ItemKind::Collection
        | ItemKind::Tag
        | ItemKind::Session
        | ItemKind::Cookie
        | ItemKind::Metric
        | ItemKind::Config
        | ItemKind::Tokens
        | ItemKind::Theme
        | ItemKind::Test
        | ItemKind::Constant
        | ItemKind::Setup => return,
    };
    out.push(Diagnostic::new(
        msg,
        Anchor::Item {
            item: key.clone(),
            part: ItemPart::Name,
        },
    ));
}
