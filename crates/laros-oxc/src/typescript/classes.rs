//! The classes that a TypeScript file writes: what an object of one has, how it's made, and what's on the class itself.

use oxc_ast::ast::{
    Class, ClassElement, MethodDefinition, MethodDefinitionKind, TSAccessibility,
    TSMethodSignatureKind,
};
use oxc_span::GetSpan;

use super::DeclaredType;
use super::members::{add_field, name_of};
use super::types::{DEEPEST, Meanings, Reader};
use crate::js::{JsField, JsObject, JsParam, JsSignature, JsType};

impl<'a> Reader<'a> {
    /// What an object of `class` has.
    pub(super) fn class(&mut self, class: &'a Class<'a>) -> JsObject {
        let mut meanings = Vec::new();
        let type_params = self.type_params(class.type_parameters.as_deref(), &mut meanings);
        let mut object = self.members_of_class(class, false, &meanings);
        for constructor in class.body.body.iter().filter_map(as_constructor) {
            let params = constructor.value.params.items.iter();
            // `constructor(readonly code: string)` declares a field too.
            for param in params.filter(|it| it.has_modifier() && is_public(it.accessibility)) {
                let name = param.pattern.get_identifier_name();
                object.fields.extend(name.map(|name| JsField {
                    name: name.to_string(),
                    ty: self.written_or_said(
                        param.type_annotation.as_deref(),
                        param.initializer.as_deref(),
                        &meanings,
                    ),
                    optional: param.optional,
                }));
            }
        }
        JsObject {
            type_params,
            parents: self.parent(class, &meanings).into_iter().collect(),
            ..object
        }
    }

    /// The class `name` itself, which makes its objects.
    pub(super) fn class_value(&mut self, name: &str, class: &'a Class<'a>) -> JsType {
        let object = JsObject {
            // What's on its parent is on it too, and isn't read.
            parents: class.heritage.iter().map(|_| JsType::Unread).collect(),
            news: self.news(name, class),
            ..self.members_of_class(class, true, &[])
        };
        self.value_of_type(name, object)
    }

    fn parent(&mut self, class: &'a Class<'a>, meanings: &Meanings<'a>) -> Option<JsType> {
        let it = class.heritage.as_ref()?;
        let name = self.text_of(it.expression.span());
        let args = it.type_arguments.as_deref();
        Some(self.reference(&name, args, it.expression.span(), meanings))
    }

    /// How the class `name` makes an object: by its own constructor, or that of the class that it extends.
    fn news(&mut self, name: &str, class: &'a Class<'a>) -> Vec<JsSignature> {
        if class.r#abstract {
            return Vec::new();
        }
        let mut meanings = Vec::new();
        let type_params = self.type_params(class.type_parameters.as_deref(), &mut meanings);
        let itself = meanings.iter().map(|(_, ty)| ty.clone()).collect();
        let returns = self.named(name, itself);
        let made_with = |params: Vec<JsParam>, nothrow: bool| JsSignature {
            type_params: type_params.clone(),
            params,
            returns: returns.clone(),
            nothrow,
        };
        let param = |name: &str, ty: JsType, rest: bool| JsParam {
            name: name.to_owned(),
            ty,
            optional: !rest,
            rest,
        };

        let mut from = class;
        for _ in 0..DEEPEST {
            let mut forms: Vec<_> = from.body.body.iter().filter_map(as_constructor).collect();
            if !forms.is_empty() {
                // Of an overloaded one, only the forms without a body are for others.
                let has_forms = forms.iter().any(|it| it.value.body.is_none());
                forms.retain(|it| {
                    is_public(it.accessibility) && !(has_forms && it.value.body.is_some())
                });
                let news = forms.into_iter().map(|it| {
                    let params = (None, &*it.value.params);
                    let nothrow = self.file.is_marked_nothrow(it.span.start);
                    let form = self.signature(params, None, &meanings, nothrow);
                    made_with(form.params, nothrow)
                });
                return news.collect();
            }
            let Some(parent) = self.parent(from, &meanings) else {
                return vec![made_with(Vec::new(), false)];
            };
            let JsType::Named { name, args } = parent else {
                break;
            };
            if let Some(DeclaredType::Class(it)) = self.file.types.get(&*name) {
                from = it;
                let params = from.type_parameters.iter().flat_map(|it| &it.params);
                meanings = params.map(|it| it.name.name.as_str()).zip(args).collect();
            } else if name == "Error" {
                let message = param("message", JsType::String, false);
                let options = param("options", JsType::Unknown, false);
                return vec![made_with(vec![message, options], false)];
            } else {
                break;
            }
        }
        // What the constructor of another file or a package takes isn't read.
        vec![made_with(
            vec![param("values", JsType::Unread, true)],
            false,
        )]
    }

    /// The public fields and methods of `class`: those of its objects, or its static ones.
    fn members_of_class(
        &mut self,
        class: &'a Class<'a>,
        is_static: bool,
        meanings: &Meanings<'a>,
    ) -> JsObject {
        let is_here = |of_the_class: bool, accessibility: Option<TSAccessibility>| {
            of_the_class == is_static && is_public(accessibility)
        };
        let mut object = JsObject::default();
        for element in &class.body.body {
            match element {
                ClassElement::MethodDefinition(it) if is_here(it.r#static, it.accessibility) => {
                    self.method_of_class(&mut object, it, meanings);
                }
                ClassElement::PropertyDefinition(it) if is_here(it.r#static, it.accessibility) => {
                    let (written, value) = (it.type_annotation.as_deref(), it.value.as_ref());
                    let function = if written.is_none() {
                        self.signature_of_value(value, meanings, false)
                    } else {
                        None
                    };
                    let mut ty = match function {
                        Some(function) => JsType::Function(Box::new(function)),
                        None => self.written_or_said(written, value, meanings),
                    };
                    if let JsType::Function(form) = &mut ty {
                        form.nothrow = self.file.is_marked_nothrow(it.span.start);
                    }
                    add_field(&mut object, &it.key, ty, it.optional);
                }
                ClassElement::AccessorProperty(it) if is_here(it.r#static, it.accessibility) => {
                    let written = it.type_annotation.as_deref();
                    let ty = self.written_or_said(written, it.value.as_ref(), meanings);
                    add_field(&mut object, &it.key, ty, false);
                }
                ClassElement::TSIndexSignature(it) => object.is_open |= it.r#static == is_static,
                ClassElement::MethodDefinition(_)
                | ClassElement::PropertyDefinition(_)
                | ClassElement::AccessorProperty(_)
                | ClassElement::StaticBlock(_) => {}
            }
        }
        object
    }

    fn method_of_class(
        &mut self,
        object: &mut JsObject,
        it: &'a MethodDefinition<'a>,
        meanings: &Meanings<'a>,
    ) {
        let kind = match it.kind {
            MethodDefinitionKind::Constructor => return,
            MethodDefinitionKind::Method => TSMethodSignatureKind::Method,
            MethodDefinitionKind::Get => TSMethodSignatureKind::Get,
            MethodDefinitionKind::Set => TSMethodSignatureKind::Set,
        };
        let name = name_of(&it.key);
        let mut before = object.functions.iter();
        if it.value.body.is_some() && before.any(|form| Some(&form.name) == name.as_ref()) {
            // The code of an overloaded one, whose forms are in front of it.
            return;
        }
        let written = (it.value.type_parameters.as_deref(), &*it.value.params);
        let nothrow = self.file.is_marked_nothrow(it.span.start);
        let returns = it.value.return_type.as_deref();
        let signature = self.signature(written, returns, meanings, nothrow);
        self.add_method(object, &it.key, kind, it.optional, signature);
    }
}

fn as_constructor<'a>(element: &'a ClassElement<'a>) -> Option<&'a MethodDefinition<'a>> {
    if let ClassElement::MethodDefinition(it) = element {
        (it.kind == MethodDefinitionKind::Constructor).then_some(&**it)
    } else {
        None
    }
}

const fn is_public(accessibility: Option<TSAccessibility>) -> bool {
    matches!(accessibility, None | Some(TSAccessibility::Public))
}
