//! The unions of a package's types (API reference → 7.3 → Naming a package's union members).

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use laros_base::{ItemKind, Name};
use laros_oxc::js::JsType;

use crate::decl::{
    CaseFieldDecl, ItemSignatureKind, TypeDeclKind, UnionMemberDecl, UnionMemberKind,
};
use crate::ty::{Ty, TypeDefId, print_ty};

use super::translate::{InScope, Translator, no_mistakes};

impl Translator<'_> {
    pub(super) fn union(&mut self, members: &[JsType], in_scope: &InScope<'_>) -> Ty {
        let is_null =
            |member: &JsType| matches!(member, JsType::Null | JsType::Undefined | JsType::Void);
        let mut tys: Vec<Ty> = Vec::new();
        let mut texts: Vec<&str> = Vec::new();
        for member in members.iter().filter(|member| !is_null(member)) {
            if let JsType::Text(text) = member {
                texts.push(text);
                continue;
            }
            let ty = self.ty(member, in_scope);
            if !tys.contains(&ty) {
                tys.push(ty);
            }
        }
        if tys.contains(&Ty::Unknown) {
            return Ty::Unknown;
        }
        // Any text may stand there.
        if tys.contains(&Ty::STRING) {
            texts.clear();
        }
        let has_no_shape = |ty: &Ty| *ty == Ty::JsValue || ty.contains_param();
        let value = match (&tys[..], &texts[..]) {
            ([one], []) => one.clone(),
            ([], []) => return Ty::JsValue,
            (many, _) if many.iter().any(has_no_shape) => Ty::JsValue,
            (many, texts) => self.cases(many, texts),
        };
        if members.iter().any(is_null) {
            Ty::nullable(value)
        } else {
            value
        }
    }

    /// The union of the `texts` and the types `tys`.
    fn cases(&mut self, tys: &[Ty], texts: &[&str]) -> Ty {
        let mut members = cases_of_texts(texts);
        let has_texts = !members.is_empty();
        members.extend(tys.iter().map(|ty| UnionMemberDecl {
            kind: UnionMemberKind::TypeCase { ty: ty.clone() },
            tag: print_ty(ty),
            attrs: Vec::new(),
        }));
        let printed = members.iter().map(|member| match member.kind {
            UnionMemberKind::NewCase { .. } => format!("{:?}", member.tag),
            UnionMemberKind::TypeCase { .. } => member.tag.to_string(),
        });
        let printed: Vec<String> = printed.collect();
        let name = Name::new(&printed.join(" | "));
        members.extend(has_texts.then(unlisted));
        let decl = no_mistakes(TypeDeclKind::Union {
            type_params: Vec::new(),
            members,
        });
        self.unions.insert(name.clone(), Arc::new(decl));
        let kind = ItemSignatureKind::Union {
            type_params: Vec::new(),
        };
        self.sign(name.as_str(), ItemKind::Union, kind);
        let key = self.key_of_type(ItemKind::Union, name.as_str());
        Ty::adt(TypeDefId::Item(key), [])
    }
}

/// The cases that the `texts` of a union are. One that has no
/// name, or no name of its own, goes by itself: `"2d"`.
fn cases_of_texts(texts: &[&str]) -> Vec<UnionMemberDecl> {
    let mut seen = BTreeSet::new();
    let texts = texts.iter().filter(|text| seen.insert(**text));
    let texts: Vec<(&str, String)> = texts.map(|text| (*text, case_name(text))).collect();
    let mut with_name = BTreeMap::from([(UNLISTED, 1)]);
    for (_, name) in &texts {
        *with_name.entry(name.as_str()).or_default() += 1;
    }
    let cases = texts.iter().map(|(text, name)| {
        let is_name = name.starts_with(char::is_alphabetic) && with_name[name.as_str()] == 1;
        let name = if is_name {
            Name::new(name)
        } else {
            Name::new(&format!("{text:?}"))
        };
        let fields = Vec::new();
        UnionMemberDecl {
            kind: UnionMemberKind::NewCase { name, fields },
            tag: (*text).into(),
            attrs: Vec::new(),
        }
    });
    cases.collect()
}

/// `CheckoutSessionCompleted` for `checkout.session.completed`.
fn case_name(text: &str) -> String {
    let words = text.split(|c: char| !c.is_alphanumeric());
    let words = words.flat_map(|word| {
        let mut rest = word.chars();
        let first = rest.next().into_iter().flat_map(char::to_uppercase);
        first.chain(rest)
    });
    words.collect()
}

const UNLISTED: &str = "Unlisted";

/// The case of a union of texts for a value that the package's types don't list.
fn unlisted() -> UnionMemberDecl {
    let field = |name: &str, ty: Ty| CaseFieldDecl {
        name: Name::new(name),
        ty,
        attrs: Vec::new(),
    };
    let fields = vec![field("tag", Ty::STRING), field("value", Ty::JsValue)];
    let name = Name::new(UNLISTED);
    UnionMemberDecl {
        kind: UnionMemberKind::NewCase { name, fields },
        tag: UNLISTED.into(),
        attrs: Vec::new(),
    }
}
