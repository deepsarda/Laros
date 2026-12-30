//! The unions of a package's types (API reference → 7.3 → Naming a package's union members).

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use laros_base::{Container, ItemKey, ItemKind, Name};
use laros_oxc::js::{JsObject, JsType};

use crate::cases::{Union, text_that_is};
use crate::decl::{
    CaseFieldDecl, ItemSignatureKind, TypeDeclKind, UnionMemberDecl, UnionMemberKind,
};
use crate::ty::{Ty, TypeDefId, print_ty};

use super::is_binding_file;
use super::translate::{InScope, Translator, no_mistakes, signature_of};

/// What's between two `|` of a union, without `null`.
#[derive(PartialEq)]
enum Member {
    Text(Box<str>),
    Ty(Ty),
}

impl Translator<'_> {
    pub(super) fn union(&mut self, members: &[JsType], in_scope: &InScope<'_>) -> Ty {
        let is_null =
            |member: &JsType| matches!(member, JsType::Null | JsType::Undefined | JsType::Void);
        let mut may_be_null = members.iter().any(is_null);
        let mut left: Vec<Member> = Vec::new();
        for member in members.iter().filter(|member| !is_null(member)) {
            left.push(if let JsType::Text(text) = member {
                Member::Text(text.as_str().into())
            } else {
                let ty = self.ty(member, in_scope);
                may_be_null |= matches!(ty, Ty::Nullable(_));
                Member::Ty(ty.behind_null().clone())
            });
        }
        // A union in a union has its members there, as in JavaScript. Alone, it's the one that another file has.
        if left.iter().any(|member| *member != left[0]) {
            left = left
                .into_iter()
                .flat_map(|it| self.members_in(it))
                .collect();
        }
        let mut tys: Vec<Ty> = Vec::new();
        let mut texts: Vec<Box<str>> = Vec::new();
        for member in left {
            match member {
                Member::Text(text) => texts.push(text),
                Member::Ty(ty) if tys.contains(&ty) => {}
                Member::Ty(ty) => tys.push(ty),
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
        if may_be_null {
            Ty::nullable(value)
        } else {
            value
        }
    }

    /// The members of the union of a package that `member` is, without the case for what isn't listed. Any other is alone.
    fn members_in(&self, member: Member) -> Vec<Member> {
        let Member::Ty(Ty::Adt(adt)) = &member else {
            return vec![member];
        };
        let key = adt.def.key().filter(|key| key.kind == ItemKind::Union);
        let decl = key.and_then(|key| {
            let of_a_package = || self.imports.filter(|_| !is_binding_file(&key.file));
            let known = self.unions.get(key).cloned();
            known.or_else(|| of_a_package()?.type_decl(key))
        });
        let Some(TypeDeclKind::Union { members, .. }) = decl.as_ref().map(|it| &it.kind) else {
            return vec![member];
        };
        let members = members.iter().filter_map(|member| {
            let text = || text_that_is(member).map(|text| Member::Text(text.into()));
            member.kind.ty().cloned().map(Member::Ty).or_else(text)
        });
        members.collect()
    }

    /// The union of the `texts` and the types `tys`.
    fn cases(&mut self, tys: &[Ty], texts: &[Box<str>]) -> Ty {
        let mut seen = BTreeSet::new();
        let mut texts: Vec<&str> = texts.iter().map(|text| &**text).collect();
        texts.retain(|text| seen.insert(*text));
        let printed = texts.iter().map(|text| format!("{text:?}"));
        let printed = printed.chain(tys.iter().map(|ty| print_ty(ty).into()));
        let name = printed.collect::<Vec<_>>().join(" | ");
        let key = ItemKey {
            container: self.files_elsewhere(tys),
            ..self.key_of_type(ItemKind::Union, &name)
        };

        let tagged = if texts.is_empty() {
            self.tagged(tys)
        } else {
            None
        };
        let has_unlisted = tagged.is_some() || !texts.is_empty();
        let mut members = tagged.unwrap_or_else(|| {
            let types = tys.iter().map(|ty| {
                let kind = UnionMemberKind::TypeCase { ty: ty.clone() };
                member(kind, &print_ty(ty))
            });
            cases_of_texts(&texts).chain(types).collect()
        });
        members.extend(has_unlisted.then(unlisted));
        let decl = no_mistakes(TypeDeclKind::Union {
            type_params: Vec::new(),
            members,
        });
        self.unions.insert(key.clone(), Arc::new(decl));
        let kind = ItemSignatureKind::Union {
            type_params: Vec::new(),
        };
        self.signatures.insert(key.clone(), signature_of(kind));
        Ty::adt(TypeDefId::Item(key), [])
    }

    /// The files that the types in `tys` are from, if one isn't from this file.
    fn files_elsewhere(&self, tys: &[Ty]) -> Option<Container> {
        let files = RefCell::new(Vec::new());
        let note = |ty: &Ty| {
            let key = if let Ty::Adt(adt) = ty {
                adt.def.key()
            } else {
                None
            };
            files.borrow_mut().extend(key.map(|key| {
                if let Some(Container::Union(files)) = &key.container {
                    format!("{}({files})", key.file.as_str())
                } else if key.file == *self.file {
                    String::new()
                } else {
                    key.file.as_str().to_owned()
                }
            }));
            false
        };
        for ty in tys {
            ty.any_node(&note);
        }
        let files = files.into_inner();
        let is_elsewhere = files.iter().any(|file| !file.is_empty());
        is_elsewhere.then(|| Container::Union(Name::new(&files.join(" "))))
    }

    /// The objects `tys` as cases, where one field has another text in each, like `type: "payment.done"`, and each text
    /// has a name.
    fn tagged(&self, tys: &[Ty]) -> Option<Vec<UnionMemberDecl>> {
        let objects: Vec<_> = tys.iter().map(|ty| self.texts_of(ty)).collect();
        let (first, _) = objects.split_first()?;
        first.iter().find_map(|(field, _)| {
            let texts = objects.iter().map(|texts| {
                let text = texts.iter().find(|(name, _)| name == field);
                text.map(|(_, text)| text.as_str())
            });
            let texts: Vec<&str> = texts.collect::<Option<_>>()?;
            let names: Vec<Name> = names_of(&texts).into_iter().collect::<Option<_>>()?;
            let members = names
                .into_iter()
                .zip(tys)
                .zip(texts)
                .map(|((name, ty), text)| {
                    let (field, ty) = (field.clone(), ty.clone());
                    member(UnionMemberKind::TaggedObject { name, field, ty }, text)
                });
            Some(members.collect())
        })
    }

    /// The fields of `ty` that are one text each. It has none if it's no object.
    fn texts_of(&self, ty: &Ty) -> Vec<(Name, String)> {
        let key = if let Ty::Adt(adt) = ty {
            adt.def.key()
        } else {
            None
        };
        let Some((key, name)) = key.and_then(|key| Some((key, key.name.ident()?))) else {
            return Vec::new();
        };
        if key.file == *self.file {
            return texts_in(self.types, name.as_str());
        }
        let Some(db) = self.imports else {
            return Vec::new();
        };
        if let Some(file) = db.binding_exports(&key.file) {
            return texts_in(&file.types, name.as_str());
        }
        // Another package's.
        let decl = db.type_decl(key);
        let Some(TypeDeclKind::Foreign { fields, .. }) = decl.as_ref().map(|it| &it.kind) else {
            return Vec::new();
        };
        let texts = fields.iter().filter_map(|field| {
            let union = Union::of(db, &field.ty)?;
            let mut texts = union.texts();
            let text = texts.next().filter(|_| union.len() == 2)?;
            Some((field.name.clone(), text.to_owned()))
        });
        texts.collect()
    }
}

fn member(kind: UnionMemberKind, tag: &str) -> UnionMemberDecl {
    let (tag, attrs) = (tag.into(), Vec::new());
    UnionMemberDecl { kind, tag, attrs }
}

/// The cases that the `texts` of a union are. One that has no name of its own goes by itself: `"2d"`.
fn cases_of_texts(texts: &[&str]) -> impl Iterator<Item = UnionMemberDecl> {
    texts.iter().zip(names_of(texts)).map(|(text, name)| {
        let name = name.unwrap_or_else(|| Name::new(&format!("{text:?}")));
        let fields = Vec::new();
        member(UnionMemberKind::NewCase { name, fields }, text)
    })
}

/// The name of the case that each of the `texts` stands for. `None` where a digit is in front, or another has it too.
fn names_of(texts: &[&str]) -> Vec<Option<Name>> {
    let names: Vec<String> = texts.iter().map(|text| case_name(text)).collect();
    let mut with_name = BTreeMap::from([(UNLISTED, 1)]);
    for name in &names {
        *with_name.entry(name.as_str()).or_default() += 1;
    }
    let is_name =
        |name: &&String| name.starts_with(char::is_alphabetic) && with_name[name.as_str()] == 1;
    let names = names.iter();
    names
        .map(|name| Some(Name::new(Some(name).filter(is_name)?)))
        .collect()
}

/// The fields of the object `name` that are one text each, also those of what it extends.
fn texts_in(types: &BTreeMap<String, JsObject>, name: &str) -> Vec<(Name, String)> {
    let mut texts = Vec::new();
    let mut names = BTreeSet::new();
    let mut objects = vec![name];
    let mut at = 0;
    while let Some(name) = objects.get(at) {
        at += 1;
        let Some(object) = types.get(*name) else {
            continue;
        };
        for field in &object.fields {
            // A name that an object says anew is its own.
            if names.insert(&field.name)
                && let (JsType::Text(text), false) = (&field.ty, field.optional)
            {
                texts.push((Name::new(&field.name), text.clone()));
            }
        }
        for parent in &object.parents {
            if let JsType::Named { name, .. } = parent
                && !objects.contains(&name.as_str())
            {
                objects.push(name);
            }
        }
    }
    texts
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

/// Whether `member` of a package's union is the case for a value that the package's types don't list.
pub(crate) fn is_unlisted(member: &UnionMemberDecl) -> bool {
    matches!(&member.kind, UnionMemberKind::NewCase { name, .. } if name.as_str() == UNLISTED)
}

/// The case for a value that the package's types don't list.
fn unlisted() -> UnionMemberDecl {
    let field = |name: &str, ty: Ty| CaseFieldDecl {
        name: Name::new(name),
        ty,
        attrs: Vec::new(),
    };
    let fields = vec![field("tag", Ty::STRING), field("value", Ty::JsValue)];
    let name = Name::new(UNLISTED);
    member(UnionMemberKind::NewCase { name, fields }, UNLISTED)
}
