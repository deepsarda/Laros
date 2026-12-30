//! The object types and the functions that a TypeScript file writes, member by member.

use std::collections::BTreeMap;

use oxc_ast::ast::{
    FormalParameters, PropertyKey, TSInterfaceHeritage, TSMethodSignatureKind, TSSignature,
    TSTupleElement, TSType, TSTypeParameterDeclaration,
};
use oxc_span::{GetSpan, Span};

use super::types::{Meanings, Reader, TypeParams, Written};
use crate::js::{JsField, JsFunction, JsObject, JsParam, JsSignature, JsType, JsTypeParam};

/// What calls a function: its type parameters and its parameters.
type Params<'a> = (TypeParams<'a>, &'a FormalParameters<'a>);

impl<'a> Reader<'a> {
    /// The type of the function `name`, which can be called in each way of `calls`.
    pub(super) fn function(&mut self, name: &str, calls: Vec<JsSignature>) -> JsType {
        let object = JsObject {
            calls,
            ..JsObject::default()
        };
        self.value_of_type(name, object)
    }

    /// The type of the value `name`, which is that `object`.
    pub(super) fn value_of_type(&mut self, name: &str, object: JsObject) -> JsType {
        let is_type = self.file.types.contains_key(name);
        let name = if is_type {
            format!("typeof {name}")
        } else {
            name.to_owned()
        };
        self.objects.insert(name.clone(), object);
        JsType::Named {
            name,
            args: Vec::new(),
        }
    }

    pub(super) fn signature(
        &mut self,
        (of_it, params): Params<'a>,
        returns: Written<'a>,
        around: &Meanings<'a>,
        nothrow: bool,
    ) -> JsSignature {
        let mut meanings = around.to_vec();
        let type_params = self.type_params(of_it, &mut meanings);
        let mut read = Vec::new();
        for param in &params.items {
            let name = param.pattern.get_identifier_name();
            read.push(JsParam {
                // `{ id, title }: Draft` has none.
                name: name.map_or("value", |name| name.as_str()).to_owned(),
                ty: self.written_or_said(
                    param.type_annotation.as_deref(),
                    param.initializer.as_deref(),
                    &meanings,
                ),
                optional: param.optional || param.initializer.is_some(),
                rest: false,
            });
        }
        if let Some(rest) = &params.rest {
            let name = rest.rest.argument.get_identifier_name();
            read.push(JsParam {
                name: name.map_or("values", |name| name.as_str()).to_owned(),
                ty: self.written(rest.type_annotation.as_deref(), &meanings),
                optional: false,
                rest: true,
            });
        }
        JsSignature {
            type_params,
            params: read,
            returns: self.written(returns, &meanings),
            nothrow,
        }
    }

    /// Reads type parameters, whose names mean themselves from here on.
    pub(super) fn type_params(
        &mut self,
        params: TypeParams<'a>,
        meanings: &mut Vec<(&'a str, JsType)>,
    ) -> Vec<JsTypeParam> {
        let mut read = Vec::new();
        for param in params.into_iter().flat_map(|it| &it.params) {
            let name = param.name.name.as_str();
            meanings.push((name, JsType::Param(name.to_owned())));
            read.push(JsTypeParam {
                name: name.to_owned(),
                limit: param.constraint.as_ref().map(|it| self.ty(it, meanings)),
                default: param.default.as_ref().map(|it| self.ty(it, meanings)),
            });
        }
        read
    }

    pub(super) fn object(
        &mut self,
        params: Option<&'a TSTypeParameterDeclaration<'a>>,
        parents: &'a [TSInterfaceHeritage<'a>],
        members: &'a [TSSignature<'a>],
    ) -> JsObject {
        let mut meanings = Vec::new();
        let type_params = self.type_params(params, &mut meanings);
        let parents = parents.iter().map(|it| {
            let args = it.type_arguments.as_deref();
            self.reference(&it.type_name.to_string(), args, it.span, &meanings)
        });
        JsObject {
            type_params,
            parents: parents.collect(),
            ..self.members(members, &meanings)
        }
    }

    /// What the object type `ty` has: its own members, or those of each part of an `A & B`.
    pub(super) fn members_of_type(
        &mut self,
        ty: &'a TSType<'a>,
        meanings: &Meanings<'a>,
    ) -> JsObject {
        let TSType::TSIntersectionType(it) = ty else {
            return self.members(members_of(ty).unwrap_or_default(), meanings);
        };
        // Of two fields with one name, the last is the one that says more: `Row & { kind: "a" }`.
        let parts = it.types.iter().rev().map(|part| self.ty(part, meanings));
        JsObject {
            parents: parts.collect(),
            ..JsObject::default()
        }
    }

    pub(super) fn members(
        &mut self,
        members: &'a [TSSignature<'a>],
        meanings: &Meanings<'a>,
    ) -> JsObject {
        let mut object = JsObject::default();
        for member in members {
            match member {
                TSSignature::TSPropertySignature(it) => {
                    let ty = self.written(it.type_annotation.as_deref(), meanings);
                    self.add_field(&mut object, (&it.key, it.span), ty, it.optional);
                }
                TSSignature::TSMethodSignature(it) => {
                    let written = (it.type_parameters.as_deref(), &*it.params);
                    let returns = it.return_type.as_deref();
                    let nothrow = self.file.is_marked_nothrow(it.span.start);
                    let signature = self.signature(written, returns, meanings, nothrow);
                    self.add_method(&mut object, &it.key, it.kind, it.optional, signature);
                }
                TSSignature::TSCallSignatureDeclaration(it) => {
                    let written = (it.type_parameters.as_deref(), &*it.params);
                    let returns = it.return_type.as_deref();
                    let nothrow = self.file.is_marked_nothrow(it.span.start);
                    let signature = self.signature(written, returns, meanings, nothrow);
                    object.calls.push(signature);
                }
                TSSignature::TSConstructSignatureDeclaration(it) => {
                    let written = (it.type_parameters.as_deref(), &*it.params);
                    let returns = it.return_type.as_deref();
                    let nothrow = self.file.is_marked_nothrow(it.span.start);
                    let signature = self.signature(written, returns, meanings, nothrow);
                    object.news.push(signature);
                }
                TSSignature::TSIndexSignature(it) => {
                    let by = &it.parameter.type_annotation.type_annotation;
                    if matches!(by, TSType::TSNumberKeyword(_)) {
                        object.items = Some(self.written(Some(&it.type_annotation), meanings));
                    } else {
                        object.is_open = true;
                    }
                }
            }
        }
        object
    }

    /// Adds a field to `object`, unless Laros can't name it, like `[Symbol.toStringTag]` and `#code`.
    pub(super) fn add_field(
        &self,
        object: &mut JsObject,
        (key, span): (&PropertyKey<'_>, Span),
        mut ty: JsType,
        optional: bool,
    ) {
        if let JsType::Function(form) = &mut ty {
            form.nothrow |= self.file.is_marked_nothrow(span.start);
        }
        let name = name_of(key);
        object
            .fields
            .extend(name.map(|name| JsField { name, ty, optional }));
    }

    /// Adds a method to `object`, or the field that a getter or a setter is.
    pub(super) fn add_method(
        &self,
        object: &mut JsObject,
        key: &PropertyKey<'_>,
        kind: TSMethodSignatureKind,
        optional: bool,
        signature: JsSignature,
    ) {
        let Some(name) = name_of(key) else {
            // `[Symbol.iterator](): ArrayIterator<Node>`.
            if self.text_of(key.span()) == "Symbol.iterator" {
                let item = signature.returns.parts().first().map(|&item| item.clone());
                object.items.get_or_insert(item.unwrap_or(JsType::Unread));
            }
            return;
        };
        let ty = match kind {
            TSMethodSignatureKind::Get => {
                // Its setter may stand in front of it.
                object.fields.retain(|field| field.name != name);
                signature.returns
            }
            // Its getter says what it is.
            TSMethodSignatureKind::Set => {
                if object.fields.iter().any(|field| field.name == name) {
                    return;
                }
                JsType::Unread
            }
            TSMethodSignatureKind::Method if optional => JsType::Function(Box::new(signature)),
            TSMethodSignatureKind::Method => {
                object.functions.push(JsFunction { name, signature });
                return;
            }
        };
        object.fields.push(JsField { name, ty, optional });
    }

    /// The object that a tuple is, whose fields are called `0`, `1` and so on, as in JavaScript. `None` for one with
    /// any number of items, like `[string, ...number[]]`.
    pub(super) fn tuple(
        &mut self,
        items: &'a [TSTupleElement<'a>],
        meanings: &Meanings<'a>,
    ) -> Option<JsObject> {
        let mut object = JsObject::default();
        for mut item in items {
            let mut optional = false;
            if let TSTupleElement::TSNamedTupleMember(it) = item {
                (item, optional) = (&it.element_type, it.optional);
            }
            let ty = if let TSTupleElement::TSOptionalType(it) = item {
                optional = true;
                &it.type_annotation
            } else {
                item.as_ts_type()?
            };
            let name = object.fields.len().to_string();
            let ty = self.ty(ty, meanings);
            object.fields.push(JsField { name, ty, optional });
        }
        Some(object)
    }

    /// An object type that stands where a type is used, like that of `Promise<{ id: string }>`, with what `read` reads
    /// in it. The type parameters that it mentions become its own.
    pub(super) fn object_without_name(
        &mut self,
        span: Span,
        meanings: &Meanings<'a>,
        read: impl FnOnce(&mut Self, &Meanings<'a>) -> JsObject,
    ) -> JsType {
        let name = self.text_of(span);
        let is_mentioned = |param: &str| {
            let mut words = name.split(|c: char| !(c.is_alphanumeric() || c == '_' || c == '$'));
            words.any(|word| word == param)
        };
        let mut own: BTreeMap<&'a str, JsType> = BTreeMap::new();
        for (param, meaning) in meanings {
            if is_mentioned(param) {
                own.insert(param, self.copy(meaning));
            }
        }
        if !self.objects.contains_key(&name) {
            let itself = |param: &&'a str| (*param, JsType::Param((*param).to_owned()));
            let inside: Vec<_> = own.keys().map(itself).collect();
            let params = own.keys().map(|param| JsTypeParam {
                name: (*param).to_owned(),
                limit: None,
                default: None,
            });
            let object = JsObject {
                type_params: params.collect(),
                ..read(self, &inside)
            };
            self.objects.insert(name.clone(), object);
        }
        JsType::Named {
            name,
            args: own.into_values().collect(),
        }
    }
}

/// The members of the object type that `ty` is, if it is one.
pub(super) fn members_of<'a>(ty: &'a TSType<'a>) -> Option<&'a [TSSignature<'a>]> {
    if let TSType::TSTypeLiteral(it) = ty {
        Some(&it.members)
    } else {
        None
    }
}

/// Whether an object type says nothing but what its names hold, whatever they are: `{ [name: string]: number }`.
pub(super) fn has_no_names(members: &[TSSignature<'_>]) -> bool {
    let mut members = members.iter();
    members.all(|member| matches!(member, TSSignature::TSIndexSignature(_)))
}

/// Whether an object type has nothing but fields and methods.
pub(super) fn is_plain(members: &[TSSignature<'_>]) -> bool {
    let mut members = members.iter();
    members.all(|member| {
        matches!(
            member,
            TSSignature::TSPropertySignature(_) | TSSignature::TSMethodSignature(_)
        )
    })
}

pub(super) fn name_of(key: &PropertyKey<'_>) -> Option<String> {
    Some(key.static_name()?.into_cow_str()?.into_owned())
}
