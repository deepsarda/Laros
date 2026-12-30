//! The types that a TypeScript file writes. An alias is read through to what it names, unless that's an object type.

use std::collections::BTreeMap;

use oxc_ast::ast::{
    Expression, TSLiteral, TSSignature, TSType, TSTypeAnnotation, TSTypeOperatorOperator,
    TSTypeParameterDeclaration, TSTypeParameterInstantiation, UnaryOperator,
};
use oxc_span::{GetSpan, Span};

use super::members::{has_no_names, is_plain, members_of};
use super::{DeclaredType, DeclaredValue, File, TsFile};
use crate::js::{JsExport, JsObject, JsSignature, JsType};

/// The types that TypeScript has for working out another one.
const UTILITIES: &str = "Awaited Capitalize ConstructorParameters Exclude Extract InstanceType \
    Lowercase NoInfer NonNullable Omit OmitThisParameter Parameters Partial Pick Readonly Record Required ReturnType \
    ThisParameterType ThisType Uncapitalize Uppercase";

/// How deep a type may be in others. One that's deeper isn't read.
pub(super) const DEEPEST: usize = 100;

/// What the names of the type parameters mean at a place: themselves, or what a generic alias was given.
pub(super) type Meanings<'a> = [(&'a str, JsType)];

pub(super) type TypeParams<'a> = Option<&'a TSTypeParameterDeclaration<'a>>;

pub(super) type Written<'a> = Option<&'a TSTypeAnnotation<'a>>;

pub(super) struct Reader<'a> {
    pub(super) file: &'a File<'a>,
    pub(super) objects: BTreeMap<String, JsObject>,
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
        let mut exports = file.from_others.clone();
        for (exported, name, only_type) in &file.exports {
            let is_value = !only_type && !file.only_types.contains(&**name);
            let is_type = file.types.contains_key(&**name) || file.imports.contains_key(&**name);
            let mut ty = is_type.then(|| self.named(name, Vec::new()));
            if let Some(DeclaredType::Alias(it)) = file.types.get(&**name)
                && it.type_parameters.is_some()
                && !matches!(&ty, Some(JsType::Named { name: own, .. }) if own == name)
            {
                // `Maybe<T> = T | null` depends on what it's given where it's used, which isn't read yet.
                ty = Some(JsType::Unread);
            }
            let value = file.values.get(&**name).filter(|_| is_value);
            let can_change = matches!(
                value,
                Some(DeclaredValue::Constant {
                    can_change: true,
                    ..
                })
            );
            let value = value.map(|value| self.value(name, value));
            let import = file.imports.get(&**name).filter(|_| is_value);
            let import = import.map(|(path, name)| value_of(path, name.clone()));
            let value = value.or(import);
            exports.insert(
                exported.clone(),
                JsExport {
                    ty,
                    value,
                    can_change,
                },
            );
        }
        while let Some(name) = self.wanted.pop() {
            let object = match file.types.get(name) {
                Some(DeclaredType::Interface(it)) => {
                    self.object(it.type_parameters.as_deref(), &it.extends, &it.body.body)
                }
                Some(DeclaredType::Alias(it)) => {
                    let mut meanings = Vec::new();
                    let type_params =
                        self.type_params(it.type_parameters.as_deref(), &mut meanings);
                    JsObject {
                        type_params,
                        ..self.members_of_type(&it.type_annotation, &meanings)
                    }
                }
                Some(DeclaredType::Class(it)) => self.class(it),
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
            DeclaredValue::Constant {
                ty, value, nothrow, ..
            } => (ty, value, *nothrow),
            DeclaredValue::Class(it) => return self.class_value(name, it),
            DeclaredValue::Unread => return JsType::Unread,
        };
        let form = if let Some(ty) = ty {
            let ty = self.ty(ty, &[]);
            let JsType::Function(form) = ty else {
                return ty;
            };
            let nothrow = nothrow || form.nothrow;
            JsSignature { nothrow, ..*form }
        } else if let Some(form) = self.signature_of_value(value.as_deref(), &[], nothrow) {
            form
        } else {
            return self.written_or_said(None, value.as_deref(), &[]);
        };
        self.function(name, vec![form])
    }

    /// How the function `value` is called, by the types that it writes. `None` for a value that's no function.
    pub(super) fn signature_of_value(
        &mut self,
        value: Option<&'a Expression<'a>>,
        meanings: &Meanings<'a>,
        nothrow: bool,
    ) -> Option<JsSignature> {
        let (type_params, params, returns) = if let Expression::ArrowFunctionExpression(it) = value?
        {
            (&it.type_parameters, &it.params, &it.return_type)
        } else if let Expression::FunctionExpression(it) = value? {
            (&it.type_parameters, &it.params, &it.return_type)
        } else {
            return None;
        };
        let params = (type_params.as_deref(), &**params);
        Some(self.signature(params, returns.as_deref(), meanings, nothrow))
    }

    pub(super) fn written(&mut self, ty: Written<'a>, meanings: &Meanings<'a>) -> JsType {
        ty.map_or(WITHOUT_TYPE, |ty| self.ty(&ty.type_annotation, meanings))
    }

    /// The type that's written behind a name, or what its `value` says where that's one literal: `page = 1`.
    pub(super) fn written_or_said(
        &mut self,
        ty: Written<'a>,
        value: Option<&Expression<'a>>,
        meanings: &Meanings<'a>,
    ) -> JsType {
        let said = value.filter(|_| ty.is_none()).and_then(type_of_literal);
        said.unwrap_or_else(|| self.written(ty, meanings))
    }

    pub(super) fn ty(&mut self, ty: &'a TSType<'a>, meanings: &Meanings<'a>) -> JsType {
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
            // `asserts it is Dog` gives nothing, and throws if it isn't one.
            TSType::TSTypePredicate(it) if it.asserts => JsType::Void,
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
                let Some(tuple) = self.tuple(&it.element_types, meanings) else {
                    return JsType::Unread;
                };
                let count = tuple.fields.len();
                let types = tuple.fields.into_iter().map(|item| item.ty);
                let read: Vec<JsType> = types.filter(|ty| *ty != JsType::Unread).collect();
                match read.first() {
                    Some(one) if read.iter().any(|ty| ty != one) => {
                        self.object_without_name(it.span, meanings, |this, inside| {
                            this.tuple(&it.element_types, inside).unwrap_or_default()
                        })
                    }
                    // Of one type, it's a list.
                    Some(one) if read.len() == count => array_of(one.clone()),
                    // Nobody knows which of the two it is.
                    Some(_) | None => JsType::Unread,
                }
            }
            TSType::TSIntersectionType(it) => {
                if self.is_of_objects(ty) {
                    return self.object_without_name(it.span, meanings, |this, inside| {
                        this.members_of_type(ty, inside)
                    });
                }
                let mut parts = it.types.iter().map(|part| self.ty(part, meanings));
                let worked_out = parts.find(|part| matches!(part, JsType::WorkedOut(_)));
                worked_out.unwrap_or(JsType::Unread)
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
                TSLiteral::StringLiteral(ref it) => {
                    let text = it.value.as_str();
                    text.map_or(JsType::Unread, |text| JsType::Text(text.to_owned()))
                }
                TSLiteral::TemplateLiteral(_) => JsType::Unread,
            },
            TSType::TSTypeLiteral(it) if it.members.is_empty() => JsType::Unknown,
            TSType::TSTypeLiteral(it) => {
                let same = self.without_names(&it.members, meanings);
                same.unwrap_or_else(|| {
                    self.object_without_name(it.span, meanings, |this, inside| {
                        this.members(&it.members, inside)
                    })
                })
            }
            TSType::TSFunctionType(it) => {
                let params = (it.type_parameters.as_deref(), &*it.params);
                let form = self.signature(params, Some(&it.return_type), meanings, false);
                JsType::Function(Box::new(form))
            }
            TSType::TSTypeReference(it) => self.reference(
                &it.type_name.to_string(),
                it.type_arguments.as_deref(),
                it.span,
                meanings,
            ),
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
            | TSType::TSImportType(_)
            | TSType::TSIntrinsicKeyword(_)
            | TSType::TSNamedTupleMember(_)
            | TSType::TSNeverKeyword(_)
            | TSType::JSDocNonNullableType(_)
            | TSType::JSDocNullableType(_)
            | TSType::JSDocUnknownType(_) => JsType::Unread,
        }
    }

    /// What a type parameter means, once more. It counts as if it were written there.
    pub(super) fn copy(&mut self, meaning: &JsType) -> JsType {
        let (size, depth) = size_and_depth(meaning);
        if size > self.left || self.depth + depth > DEEPEST {
            return JsType::Unread;
        }
        self.left -= size;
        meaning.clone()
    }

    /// What an object type is that has no names of its own: a function, or one with any names. Nothing is known of one
    /// that only has numbers.
    fn without_names(
        &mut self,
        members: &'a [TSSignature<'a>],
        meanings: &Meanings<'a>,
    ) -> Option<JsType> {
        if let [TSSignature::TSCallSignatureDeclaration(it)] = members {
            let params = (it.type_parameters.as_deref(), &*it.params);
            let nothrow = self.file.is_marked_nothrow(it.span.start);
            let form = self.signature(params, it.return_type.as_deref(), meanings, nothrow);
            return Some(JsType::Function(Box::new(form)));
        }
        if let [TSSignature::TSIndexSignature(it)] = members
            && let TSType::TSStringKeyword(_) = it.parameter.type_annotation.type_annotation
        {
            let value = self.written(Some(&it.type_annotation), meanings);
            return Some(JsType::AnyNames(Box::new(value)));
        }
        (!members.is_empty() && has_no_names(members)).then_some(JsType::Unread)
    }

    /// The type `name<args>`, which stands at `span`.
    pub(super) fn reference(
        &mut self,
        name: &str,
        args: Option<&'a TSTypeParameterInstantiation<'a>>,
        span: Span,
        meanings: &Meanings<'a>,
    ) -> JsType {
        if let Some((_, meaning)) = meanings.iter().rfind(|(param, _)| *param == name) {
            return self.copy(meaning);
        }
        let args = args.into_iter().flat_map(|it| &it.params);
        let args = args.map(|arg| self.ty(arg, meanings)).collect();
        let ty = self.named(name, args);
        let is_javascripts = !self.file.types.contains_key(name);
        if matches!(ty, JsType::Named { .. })
            && is_javascripts
            && UTILITIES.split_whitespace().any(|utility| utility == name)
        {
            return JsType::WorkedOut(self.text_of(span));
        }
        ty
    }

    /// The type `name` of the file, of an import, or of JavaScript.
    pub(super) fn named(&mut self, name: &str, args: Vec<JsType>) -> JsType {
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
            DeclaredType::Interface(it) => &it.type_parameters,
            DeclaredType::Class(it) => &it.type_parameters,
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
        if self.inside.contains(&own) {
            return JsType::Unread;
        }
        self.inside.push(own);
        let same = match declared {
            DeclaredType::Alias(it) if self.is_of_objects(&it.type_annotation) => None,
            DeclaredType::Alias(it) => match members_of(&it.type_annotation) {
                None | Some([]) => Some(self.ty(&it.type_annotation, &given)),
                Some(members) => self.without_names(members, &given),
            },
            DeclaredType::Interface(it) if it.extends.is_empty() => {
                self.without_names(&it.body.body, &given)
            }
            DeclaredType::Interface(_) | DeclaredType::Class(_) | DeclaredType::Unread => None,
        };
        self.inside.pop();
        if let Some(ty) = same {
            return ty;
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

    /// Whether `ty` is an `A & B` of object types, which has the fields of both.
    fn is_of_objects(&mut self, ty: &TSType<'a>) -> bool {
        matches!(ty, TSType::TSIntersectionType(_)) && self.is_object(ty)
    }

    fn is_object(&mut self, ty: &TSType<'a>) -> bool {
        if self.left == 0 || self.depth == DEEPEST {
            return false;
        }
        self.left -= 1;
        self.depth += 1;
        let is_object = if let TSType::TSIntersectionType(it) = ty {
            it.types.iter().all(|part| self.is_object(part))
        } else if let TSType::TSParenthesizedType(it) = ty {
            self.is_object(&it.type_annotation)
        } else if let TSType::TSTypeLiteral(it) = ty {
            is_plain(&it.members)
        } else if let TSType::TSTypeReference(it) = ty {
            let name = it.type_name.to_string();
            let head = name.split('.').next().unwrap_or_default();
            match self.file.types.get(&*name) {
                Some(DeclaredType::Class(_)) => true,
                Some(DeclaredType::Interface(it)) => is_plain(&it.body.body),
                Some(DeclaredType::Alias(it)) => self.is_object(&it.type_annotation),
                Some(DeclaredType::Unread) => false,
                None => name == "Error" || self.file.imports.contains_key(head),
            }
        } else {
            false
        };
        self.depth -= 1;
        is_object
    }

    /// The code at `span` in one line, without its comments.
    pub(super) fn text_of(&self, span: Span) -> String {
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

/// The type of a `value` that's one literal, as a variable with it has it. `None` for any other, like `[1, 2]`.
fn type_of_literal(value: &Expression<'_>) -> Option<JsType> {
    if let Expression::UnaryExpression(it) = value {
        let is_number = matches!(it.argument, Expression::NumericLiteral(_));
        return (it.operator == UnaryOperator::UnaryNegation && is_number)
            .then_some(JsType::Number);
    }
    if let Expression::StringLiteral(_) = value {
        Some(JsType::String)
    } else if let Expression::TemplateLiteral(it) = value {
        // One without a `${ }` is a text like any other.
        it.is_no_substitution_template().then_some(JsType::String)
    } else if let Expression::NumericLiteral(_) = value {
        Some(JsType::Number)
    } else if let Expression::BooleanLiteral(_) = value {
        Some(JsType::Boolean)
    } else {
        None
    }
}

fn array_of(item: JsType) -> JsType {
    JsType::Named {
        name: "Array".to_owned(),
        args: vec![item],
    }
}

/// The type `name` of the module `path`. A module itself is none.
pub(super) fn imported(path: &str, name: Option<String>, args: Vec<JsType>) -> JsType {
    let path = path.to_owned();
    name.map_or(JsType::Unread, |name| JsType::Imported { path, name, args })
}

/// The type of the value `name` of the module `path`.
pub(super) fn value_of(path: &str, name: Option<String>) -> JsType {
    let path = path.to_owned();
    name.map_or(JsType::Unread, |name| JsType::ValueOf { path, name })
}

/// How many types `ty` is made of, and how deep they are in each other.
fn size_and_depth(ty: &JsType) -> (usize, usize) {
    let parts = ty.parts().into_iter().map(size_and_depth);
    let (size, depth) = parts.fold((0, 0), |all, it| (all.0 + it.0, all.1.max(it.1)));
    (size + 1, depth + 1)
}
