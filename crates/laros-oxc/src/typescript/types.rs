//! The types that a TypeScript file writes. An alias is read through to what it names, unless that's an object type.

use std::collections::BTreeMap;

use oxc_ast::ast::{
    Expression, FormalParameters, PropertyKey, TSLiteral, TSMethodSignatureKind, TSSignature,
    TSType, TSTypeAnnotation, TSTypeOperatorOperator, TSTypeParameterDeclaration, TSTypeReference,
};
use oxc_span::{GetSpan, Span};

use super::{DeclaredType, DeclaredValue, File, TsFile};
use crate::js::{
    JsExport, JsField, JsFunction, JsObject, JsParam, JsSignature, JsType, JsTypeParam,
};

/// The types that TypeScript has for working out another one.
const UTILITIES: &str = "Awaited Capitalize ConstructorParameters Exclude Extract InstanceType \
    Lowercase NoInfer NonNullable Omit OmitThisParameter Parameters Partial Pick Readonly Record Required ReturnType \
    ThisParameterType ThisType Uncapitalize Uppercase";

/// How deep a type may be in others. One that's deeper isn't read.
const DEEPEST: usize = 100;

/// What the names of the type parameters mean at a place: themselves, or what a generic alias was given.
type Meanings<'a> = [(&'a str, JsType)];

type TypeParams<'a> = Option<&'a TSTypeParameterDeclaration<'a>>;

type Written<'a> = Option<&'a TSTypeAnnotation<'a>>;

pub(super) struct Reader<'a> {
    file: &'a File<'a>,
    objects: BTreeMap<String, JsObject>,
    /// The object types with a name that are still to be read.
    wanted: Vec<&'a str>,
    /// The aliases that are being read through.
    inside: Vec<&'a str>,
    /// How many levels deep the type is that's being read.
    depth: usize,
    /// How many more types are read. An alias can double its size with each other alias in it.
    left: usize,
}

impl<'a> Reader<'a> {
    pub(super) fn new(file: &'a File<'a>) -> Self {
        Self {
            file,
            objects: BTreeMap::new(),
            wanted: Vec::new(),
            inside: Vec::new(),
            depth: 0,
            left: 10_000 + 10 * file.text.len(),
        }
    }

    pub(super) fn read(mut self) -> TsFile {
        let file = self.file;
        let mut exports = BTreeMap::new();
        for (exported, name) in &file.exports {
            let is_type = file.types.contains_key(&**name) || file.imports.contains_key(&**name);
            let mut ty = is_type.then(|| self.named(name, Vec::new()));
            if let Some(DeclaredType::Alias(it)) = file.types.get(&**name)
                && it.type_parameters.is_some()
                && matches!(&ty, Some(JsType::Named { name: other, .. }) if other != name)
            {
                // `Rows<T> = Row<T>[]` depends on what it's given where it's used, which isn't read yet.
                ty = Some(JsType::Unread);
            }
            let value = file.values.get(&**name);
            let value = value.map(|value| self.value(name, value));
            let is_import = file.imports.contains_key(&**name);
            let value = value.or_else(|| is_import.then_some(JsType::Unread));
            exports.insert(exported.clone(), JsExport { ty, value });
        }
        while let Some(name) = self.wanted.pop() {
            let object = match file.types.get(name) {
                Some(DeclaredType::Interface(it)) => {
                    self.object(it.type_parameters.as_deref(), &it.body.body)
                }
                Some(DeclaredType::Alias(it)) => {
                    let members = members_of(&it.type_annotation).unwrap_or_default();
                    self.object(it.type_parameters.as_deref(), members)
                }
                Some(DeclaredType::Unread) | None => continue,
            };
            self.objects.insert(name.to_owned(), object);
        }
        TsFile {
            exports,
            exports_more: file.exports_more,
            types: self.objects,
        }
    }

    /// The type of the exported `value`, which is called `name` in the file: one that's written behind its name, or
    /// that of a function, which has its types in it.
    fn value(&mut self, name: &str, value: &'a DeclaredValue<'a>) -> JsType {
        let (ty, value, nothrow) = match value {
            DeclaredValue::Function(forms) => {
                let forms = forms.iter().map(|&(it, nothrow)| {
                    let params = (it.type_parameters.as_deref(), &*it.params);
                    self.signature(params, it.return_type.as_deref(), &[], nothrow)
                });
                let forms = forms.collect();
                return self.function(name, forms);
            }
            DeclaredValue::Constant { ty, value, nothrow } => (ty, value, *nothrow),
            DeclaredValue::Unread => return JsType::Unread,
        };
        let (params, returns) = if let Some(TSType::TSFunctionType(it)) = ty {
            let params = (it.type_parameters.as_deref(), &*it.params);
            (params, Some(&*it.return_type))
        } else if let Some(ty) = ty {
            return self.ty(ty, &[]);
        } else if let Some(Expression::ArrowFunctionExpression(it)) = value {
            let params = (it.type_parameters.as_deref(), &*it.params);
            (params, it.return_type.as_deref())
        } else if let Some(Expression::FunctionExpression(it)) = value {
            let params = (it.type_parameters.as_deref(), &*it.params);
            (params, it.return_type.as_deref())
        } else {
            return WITHOUT_TYPE;
        };
        let form = self.signature(params, returns, &[], nothrow);
        self.function(name, vec![form])
    }

    /// The type of the function `name`, which can be called in each way of `calls`.
    fn function(&mut self, name: &str, calls: Vec<JsSignature>) -> JsType {
        let is_type = self.file.types.contains_key(name);
        let name = if is_type {
            format!("typeof {name}")
        } else {
            name.to_owned()
        };
        let object = JsObject {
            calls,
            ..JsObject::default()
        };
        self.objects.insert(name.clone(), object);
        JsType::Named {
            name,
            args: Vec::new(),
        }
    }

    fn signature(
        &mut self,
        (of_it, params): (TypeParams<'a>, &'a FormalParameters<'a>),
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
                ty: self.written(param.type_annotation.as_deref(), &meanings),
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
    fn type_params(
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

    fn object(&mut self, params: TypeParams<'a>, members: &'a [TSSignature<'a>]) -> JsObject {
        let mut meanings = Vec::new();
        let type_params = self.type_params(params, &mut meanings);
        JsObject {
            type_params,
            ..self.members(members, &meanings)
        }
    }

    fn members(&mut self, members: &'a [TSSignature<'a>], meanings: &Meanings<'a>) -> JsObject {
        let mut object = JsObject::default();
        for member in members {
            match member {
                TSSignature::TSPropertySignature(it) => {
                    // `[Symbol.iterator]`, which Laros can't name.
                    let Some(name) = name_of(&it.key) else {
                        continue;
                    };
                    object.fields.push(JsField {
                        name,
                        ty: self.written(it.type_annotation.as_deref(), meanings),
                        optional: it.optional,
                    });
                }
                TSSignature::TSMethodSignature(it) => {
                    let Some(name) = name_of(&it.key) else {
                        continue;
                    };
                    if it.optional || it.kind != TSMethodSignatureKind::Method {
                        object.fields.push(JsField {
                            name,
                            ty: JsType::Unread,
                            optional: it.optional,
                        });
                        continue;
                    }
                    let written = (it.type_parameters.as_deref(), &*it.params);
                    let returns = it.return_type.as_deref();
                    let signature = self.signature(written, returns, meanings, false);
                    object.functions.push(JsFunction { name, signature });
                }
                TSSignature::TSCallSignatureDeclaration(it) => {
                    let written = (it.type_parameters.as_deref(), &*it.params);
                    let returns = it.return_type.as_deref();
                    let signature = self.signature(written, returns, meanings, false);
                    object.calls.push(signature);
                }
                TSSignature::TSConstructSignatureDeclaration(it) => {
                    let written = (it.type_parameters.as_deref(), &*it.params);
                    let returns = it.return_type.as_deref();
                    let signature = self.signature(written, returns, meanings, false);
                    object.news.push(signature);
                }
                TSSignature::TSIndexSignature(_) => {}
            }
        }
        object
    }

    fn written(&mut self, ty: Written<'a>, meanings: &Meanings<'a>) -> JsType {
        ty.map_or(WITHOUT_TYPE, |ty| self.ty(&ty.type_annotation, meanings))
    }

    fn ty(&mut self, ty: &'a TSType<'a>, meanings: &Meanings<'a>) -> JsType {
        if self.left == 0 || self.depth == DEEPEST {
            return JsType::Unread;
        }
        self.left -= 1;
        self.depth += 1;
        let read = self.ty_inside(ty, meanings);
        self.depth -= 1;
        read
    }

    fn ty_inside(&mut self, ty: &'a TSType<'a>, meanings: &Meanings<'a>) -> JsType {
        match ty {
            TSType::TSStringKeyword(_) => JsType::String,
            TSType::TSNumberKeyword(_) => JsType::Number,
            TSType::TSBooleanKeyword(_) | TSType::TSTypePredicate(_) => JsType::Boolean,
            TSType::TSNullKeyword(_) => JsType::Null,
            TSType::TSUndefinedKeyword(_) => JsType::Undefined,
            TSType::TSVoidKeyword(_) => JsType::Void,
            TSType::TSThisType(_) => JsType::This,
            TSType::TSAnyKeyword(_)
            | TSType::TSUnknownKeyword(_)
            | TSType::TSObjectKeyword(_)
            | TSType::TSBigIntKeyword(_)
            | TSType::TSSymbolKeyword(_) => JsType::Unknown,
            TSType::TSParenthesizedType(it) => self.ty(&it.type_annotation, meanings),
            TSType::TSArrayType(it) => array_of(self.ty(&it.element_type, meanings)),
            TSType::TSTupleType(it) => {
                let items = it.element_types.iter().map(|item| {
                    let ty = item.as_ts_type();
                    ty.map_or(JsType::Unread, |ty| self.ty(ty, meanings))
                });
                let mut items: Vec<JsType> = items.collect();
                if items.contains(&JsType::Unread) {
                    return JsType::Unread;
                }
                items.dedup();
                // One of several types isn't read yet.
                match items.pop() {
                    Some(one) if items.is_empty() => array_of(one),
                    Some(_) | None => JsType::Unread,
                }
            }
            TSType::TSUnionType(it) => {
                let mut members = Vec::new();
                for member in &it.types {
                    let member = self.ty(member, meanings);
                    if let JsType::Union(inner) = member {
                        members.extend(inner);
                    } else {
                        members.push(member);
                    }
                }
                JsType::Union(members)
            }
            TSType::TSLiteralType(it) => match it.literal {
                TSLiteral::BooleanLiteral(_) => JsType::Boolean,
                TSLiteral::NumericLiteral(_) | TSLiteral::UnaryExpression(_) => JsType::Number,
                TSLiteral::BigIntLiteral(_) => JsType::Unknown,
                TSLiteral::StringLiteral(_) | TSLiteral::TemplateLiteral(_) => JsType::Unread,
            },
            TSType::TSTypeLiteral(it) if it.members.is_empty() => JsType::Unknown,
            TSType::TSTypeLiteral(it) if is_open(&it.members) => JsType::Unread,
            TSType::TSTypeLiteral(it) => self.object_without_name(it.span, &it.members, meanings),
            TSType::TSTypeReference(it) => self.reference(it, meanings),
            TSType::TSTypeOperatorType(it) if it.operator == TSTypeOperatorOperator::Readonly => {
                self.ty(&it.type_annotation, meanings)
            }
            TSType::TSTypeOperatorType(_)
            | TSType::TSConditionalType(_)
            | TSType::TSIndexedAccessType(_)
            | TSType::TSInferType(_)
            | TSType::TSMappedType(_)
            | TSType::TSTemplateLiteralType(_)
            | TSType::TSTypeQuery(_) => JsType::WorkedOut(self.text_of(ty.span())),
            TSType::TSConstructorType(_)
            | TSType::TSFunctionType(_)
            | TSType::TSImportType(_)
            | TSType::TSIntersectionType(_)
            | TSType::TSIntrinsicKeyword(_)
            | TSType::TSNamedTupleMember(_)
            | TSType::TSNeverKeyword(_)
            | TSType::JSDocNonNullableType(_)
            | TSType::JSDocNullableType(_)
            | TSType::JSDocUnknownType(_) => JsType::Unread,
        }
    }

    /// What a type parameter means, once more. It counts as if it were written there.
    fn copy(&mut self, meaning: &JsType) -> JsType {
        let (size, depth) = size_and_depth(meaning);
        if size > self.left || self.depth + depth > DEEPEST {
            return JsType::Unread;
        }
        self.left -= size;
        meaning.clone()
    }

    /// An object type that stands where a type is used, like that of `Promise<{ id: string }>`. The type parameters
    /// that it mentions become its own.
    fn object_without_name(
        &mut self,
        span: Span,
        members: &'a [TSSignature<'a>],
        meanings: &Meanings<'a>,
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
                ..self.members(members, &inside)
            };
            self.objects.insert(name.clone(), object);
        }
        JsType::Named {
            name,
            args: own.into_values().collect(),
        }
    }

    fn reference(&mut self, it: &'a TSTypeReference<'a>, meanings: &Meanings<'a>) -> JsType {
        let name = it.type_name.to_string();
        if let Some((_, meaning)) = meanings.iter().rfind(|(param, _)| *param == name) {
            return self.copy(meaning);
        }
        let args = it.type_arguments.iter().flat_map(|it| &it.params);
        let args = args.map(|arg| self.ty(arg, meanings)).collect();
        let ty = self.named(&name, args);
        let is_javascripts = !self.file.types.contains_key(&*name);
        if matches!(ty, JsType::Named { .. })
            && is_javascripts
            && UTILITIES.split_whitespace().any(|utility| utility == name)
        {
            return JsType::WorkedOut(self.text_of(it.span));
        }
        ty
    }

    /// The type `name` of the file, of an import, or of JavaScript.
    fn named(&mut self, name: &str, args: Vec<JsType>) -> JsType {
        let file = self.file;
        let (head, rest) = match name.split_once('.') {
            Some((head, rest)) => (head, Some(rest)),
            None => (name, None),
        };
        let Some((&own, declared)) = file.types.get_key_value(head) else {
            let Some((path, module)) = file.imports.get(head) else {
                let name = name.to_owned();
                return JsType::Named { name, args };
            };
            let names = module.as_deref().into_iter().chain(rest);
            let names: Vec<&str> = names.collect();
            let name = (!names.is_empty()).then(|| names.join("."));
            return imported(path, name, args);
        };
        let params = match declared {
            _ if rest.is_some() => return JsType::Unread,
            DeclaredType::Unread => return JsType::Unread,
            // What an interface has from the ones it extends isn't read yet.
            DeclaredType::Interface(it) if !it.extends.is_empty() || is_open(&it.body.body) => {
                return JsType::Unread;
            }
            DeclaredType::Interface(it) => &it.type_parameters,
            DeclaredType::Alias(it) => &it.type_parameters,
        };
        let mut args = args.into_iter();
        let mut given: Vec<(&'a str, JsType)> = Vec::new();
        for param in params.iter().flat_map(|it| &it.params) {
            // One that's left off is the parameter's default, or its limit where it has none.
            let left_off = param.default.as_ref().or(param.constraint.as_ref());
            let arg = args
                .next()
                .unwrap_or_else(|| left_off.map_or(JsType::Unknown, |ty| self.ty(ty, &given)));
            given.push((param.name.name.as_str(), arg));
        }
        if let DeclaredType::Alias(alias) = declared {
            let members = members_of(&alias.type_annotation);
            if members.is_none_or(|members| members.is_empty() || is_open(members)) {
                if self.inside.contains(&own) {
                    return JsType::Unread;
                }
                self.inside.push(own);
                let ty = self.ty(&alias.type_annotation, &given);
                self.inside.pop();
                return ty;
            }
        }
        if !self.objects.contains_key(own) {
            // It stands there from now on, so that it's read once.
            self.objects.insert(own.to_owned(), JsObject::default());
            self.wanted.push(own);
        }
        JsType::Named {
            name: own.to_owned(),
            args: given.into_iter().map(|(_, arg)| arg).collect(),
        }
    }

    /// The code at `span` in one line, without its comments.
    fn text_of(&self, span: Span) -> String {
        let comments = self.file.comments;
        let first = comments.partition_point(|it| it.span.start < span.start);
        let mut code = String::new();
        let mut from = span.start;
        for comment in &comments[first..] {
            if comment.span.start >= span.end {
                break;
            }
            code.push_str(Span::new(from, comment.span.start).source_text(self.file.text));
            code.push(' ');
            from = comment.span.end;
        }
        code.push_str(Span::new(from, span.end).source_text(self.file.text));
        let words: Vec<&str> = code.split_whitespace().collect();
        words.join(" ")
    }
}

/// Where a type belongs and the file writes none.
const WITHOUT_TYPE: JsType = JsType::WorkedOut(String::new());

fn array_of(item: JsType) -> JsType {
    JsType::Named {
        name: "Array".to_owned(),
        args: vec![item],
    }
}

/// The type `name` of the module `path`. A module itself is none.
fn imported(path: &str, name: Option<String>, args: Vec<JsType>) -> JsType {
    let path = path.to_owned();
    name.map_or(JsType::Unread, |name| JsType::Imported { path, name, args })
}

/// How many types `ty` is made of, and how deep they are in each other.
fn size_and_depth(ty: &JsType) -> (usize, usize) {
    let (JsType::Named { args: parts, .. }
    | JsType::Imported { args: parts, .. }
    | JsType::Union(parts)) = ty
    else {
        return (1, 1);
    };
    let parts = parts.iter().map(size_and_depth);
    let (size, depth) = parts.fold((0, 0), |all, it| (all.0 + it.0, all.1.max(it.1)));
    (size + 1, depth + 1)
}

/// The members of the object type that `ty` is, if it is one.
fn members_of<'a>(ty: &'a TSType<'a>) -> Option<&'a [TSSignature<'a>]> {
    if let TSType::TSTypeLiteral(it) = ty {
        Some(&it.members)
    } else {
        None
    }
}

/// Whether an object type takes names that it doesn't list: `[key: string]: number`. It isn't read yet.
fn is_open(members: &[TSSignature<'_>]) -> bool {
    let mut members = members.iter();
    members.any(|member| matches!(member, TSSignature::TSIndexSignature(_)))
}

fn name_of(key: &PropertyKey<'_>) -> Option<String> {
    Some(key.static_name()?.into_cow_str()?.into_owned())
}
