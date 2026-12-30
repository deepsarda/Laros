//! What a TypeScript file exports, with the types that it writes (Language specification → Modules → Binding files).
//! Nothing is worked out: a type that only TypeScript knows is a [`WorkedOut`](crate::js::JsType::WorkedOut).

mod classes;
mod members;
mod types;

use std::collections::{BTreeMap, BTreeSet};

use oxc_allocator::Allocator;
use oxc_ast::ast::{
    Class, Comment, Declaration, ExportDefaultDeclarationKind, Expression, Function,
    ImportDeclarationSpecifier, Statement, TSInterfaceDeclaration, TSType, TSTypeAliasDeclaration,
};
use oxc_parser::Parser;
use oxc_span::{GetSpan, SourceType};

use crate::js::{JsExport, JsObject};
use crate::roomy::with_room_for;

/// How much of the stack Oxc takes for one byte of a file, at most. In a debug build it was 5.1 kB, for 4,000 `(`:
/// the most among more than 80 texts, each with another construct in itself.
const ROOM_PER_BYTE: usize = 16 * 1024;

/// What a TypeScript file exports. It changes only with an export or a type that one writes, never with the code
/// inside a function.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TsFile {
    /// Each export by its name, the default export as `default`.
    pub exports: BTreeMap<String, JsExport>,
    /// Whether it may export others too: an `export * from "…"` and an `export =` aren't read yet.
    pub exports_more: bool,
    /// Each object type and function of the file that the exports reach. An object type without a name goes by its
    /// text, and a function that shares its name with a type by `typeof name`.
    pub types: BTreeMap<String, JsObject>,
}

/// A text that isn't TypeScript.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Broken {
    /// The line at which the parser gave up, counted from 1.
    pub line: u32,
}

/// Reads the `text` of a `.ts` file. Where the system doesn't give the stack that a text of its length may need, nothing
/// is known of the file.
///
/// # Errors
/// When the parser finds no way on after a mistake, or a comment is never closed, which takes the rest of the file
/// with it. Smaller ones are for TypeScript's own checker.
pub fn read_typescript(text: &str) -> Result<TsFile, Broken> {
    let read = with_room_for(text.len(), ROOM_PER_BYTE, || {
        let allocator = Allocator::default();
        let parsed = Parser::new(&allocator, text, SourceType::ts()).parse();
        let errors = parsed.diagnostics.errors();
        let mut places = errors.filter_map(|error| Some(error.labels.first()?.offset()));
        let stops_at = if parsed.fatal_error {
            Some(places.next().unwrap_or(0))
        } else {
            places.find(|&at| text.as_bytes()[at as usize..].starts_with(b"/*"))
        };
        if let Some(at) = stops_at {
            return Err(Broken {
                line: line_of(text, at),
            });
        }
        let program = &parsed.program;
        let mut file = File {
            text,
            comments: &program.comments,
            types: BTreeMap::new(),
            values: BTreeMap::new(),
            imports: BTreeMap::new(),
            only_types: BTreeSet::new(),
            exports: Vec::new(),
            from_others: BTreeMap::new(),
            exports_more: false,
        };
        for statement in &program.body {
            file.note(statement);
        }
        Ok(types::Reader::new(&file).read())
    });
    read.unwrap_or_else(|| {
        Ok(TsFile {
            exports_more: true,
            ..TsFile::default()
        })
    })
}

fn line_of(text: &str, at: u32) -> u32 {
    let before = text.bytes().take(at as usize);
    before.filter(|&byte| byte == b'\n').count() as u32 + 1
}

/// The names of a file, before any type is read: which ones are exported, and where each is declared.
struct File<'a> {
    text: &'a str,
    comments: &'a [Comment],
    types: BTreeMap<&'a str, DeclaredType<'a>>,
    values: BTreeMap<&'a str, DeclaredValue<'a>>,
    /// The module and the name in it that an imported name stands for. No name is the whole module.
    imports: BTreeMap<&'a str, (&'a str, Option<String>)>,
    /// The imported names that are no values: `import type { Row }`.
    only_types: BTreeSet<&'a str>,
    /// Each exported name, with the name it has in the file, and whether that's only a type: `export type { Row }`.
    exports: Vec<(String, String, bool)>,
    /// What it exports of others, by its name: `export { name } from "…"`.
    from_others: BTreeMap<String, JsExport>,
    exports_more: bool,
}

#[derive(Clone, Copy)]
enum DeclaredType<'a> {
    Alias(&'a TSTypeAliasDeclaration<'a>),
    Interface(&'a TSInterfaceDeclaration<'a>),
    Class(&'a Class<'a>),
    /// An enum, a namespace, or a type in several parts.
    Unread,
}

enum DeclaredValue<'a> {
    /// A function, or each written form of an overloaded one, and whether it's marked `@nothrow`.
    Function(Vec<(&'a Function<'a>, bool)>),
    /// The type that's written behind a name, and the value.
    Constant {
        ty: Option<&'a TSType<'a>>,
        value: Option<&'a Expression<'a>>,
        nothrow: bool,
        /// Whether it's a `let` or a `var`.
        can_change: bool,
    },
    Class(&'a Class<'a>),
    /// An enum or a namespace.
    Unread,
}

/// The name of the default export.
const DEFAULT: &str = "default";

impl<'a> File<'a> {
    fn note(&mut self, statement: &'a Statement<'a>) {
        let nothrow = self.is_marked_nothrow(statement.span().start);
        if let Some(declaration) = statement.as_declaration() {
            self.declare(declaration, nothrow);
        } else if let Statement::ImportDeclaration(import) = statement {
            let path = import.source.value.as_str().unwrap_or_default();
            for specifier in import.specifiers.iter().flatten() {
                let name = match specifier {
                    ImportDeclarationSpecifier::ImportSpecifier(it) => {
                        Some(it.imported.to_string())
                    }
                    ImportDeclarationSpecifier::ImportDefaultSpecifier(_) => {
                        Some(DEFAULT.to_owned())
                    }
                    ImportDeclarationSpecifier::ImportNamespaceSpecifier(_) => None,
                };
                let local = specifier.name().as_str();
                self.imports.insert(local, (path, name));
                let is_type = matches!(specifier, ImportDeclarationSpecifier::ImportSpecifier(it) if it.import_kind.is_type());
                if is_type || import.import_kind.is_type() {
                    self.only_types.insert(local);
                }
            }
        } else if let Statement::ExportDeclaration(export) = statement {
            for name in self.declare(&export.declaration, nothrow) {
                self.exports.push((name.to_owned(), name.to_owned(), false));
            }
        } else if let Statement::ExportNamedDeclaration(export) = statement {
            for it in &export.specifiers {
                let is_type = export.export_kind.is_type() || it.export_kind.is_type();
                let names = (it.exported.to_string(), it.local.to_string(), is_type);
                self.exports.push(names);
            }
        } else if let Statement::ExportDefaultDeclaration(export) = statement {
            let name = self.declare_default(&export.declaration, nothrow);
            self.exports
                .push((DEFAULT.to_owned(), name.to_owned(), false));
        } else if let Statement::ExportFromDeclaration(export) = statement {
            let path = export.source.value.as_str().unwrap_or_default();
            for it in &export.specifiers {
                let name = Some(it.local.to_string());
                let is_type = export.export_kind.is_type() || it.export_kind.is_type();
                let export = JsExport {
                    ty: Some(types::imported(path, name.clone(), Vec::new())),
                    value: (!is_type).then(|| types::value_of(path, name)),
                    can_change: false,
                };
                self.from_others.insert(it.exported.to_string(), export);
            }
        } else if matches!(
            statement,
            Statement::ExportAllDeclaration(_) | Statement::TSExportAssignment(_)
        ) {
            self.exports_more = true;
        }
    }

    /// Notes the default export, and gives the name that it has in the file.
    fn declare_default(
        &mut self,
        declaration: &'a ExportDefaultDeclarationKind<'a>,
        nothrow: bool,
    ) -> &'a str {
        if let Some(value) = declaration.as_expression() {
            if let Expression::Identifier(it) = value {
                return it.name.as_str();
            }
            let value = DeclaredValue::Constant {
                ty: None,
                value: Some(value),
                nothrow,
                can_change: false,
            };
            self.values.insert(DEFAULT, value);
        } else if let ExportDefaultDeclarationKind::FunctionDeclaration(function) = declaration {
            self.declare_function(DEFAULT, function, nothrow);
        } else if let ExportDefaultDeclarationKind::TSInterfaceDeclaration(it) = declaration {
            self.types.insert(DEFAULT, DeclaredType::Interface(it));
        } else if let ExportDefaultDeclarationKind::ClassDeclaration(it) = declaration {
            // Its own code calls it by its name.
            let name = it.id.as_ref().map_or(DEFAULT, |id| id.name.as_str());
            self.types.insert(name, DeclaredType::Class(it));
            self.values.insert(name, DeclaredValue::Class(it));
            return name;
        }
        DEFAULT
    }

    /// Notes what `declaration` declares, and gives its names.
    fn declare(&mut self, declaration: &'a Declaration<'a>, nothrow: bool) -> Vec<&'a str> {
        if let Declaration::VariableDeclaration(variables) = declaration {
            let mut names = Vec::new();
            for variable in &variables.declarations {
                // A name that's taken out of an object or a list can't have a type.
                let own = variable.id.get_binding_identifier();
                let ty = variable.type_annotation.as_deref();
                for name in variable.id.get_binding_identifiers() {
                    let value = DeclaredValue::Constant {
                        ty: own.and(ty).map(|ty| &ty.type_annotation),
                        value: own.and(variable.init.as_ref()),
                        nothrow,
                        can_change: !variables.kind.is_const(),
                    };
                    self.values.insert(name.name.as_str(), value);
                    names.push(name.name.as_str());
                }
            }
            return names;
        }
        let Some(name) = declaration.id().map(|id| id.name.as_str()) else {
            return Vec::new();
        };
        if let Declaration::FunctionDeclaration(function) = declaration {
            self.declare_function(name, function, nothrow);
        } else if let Declaration::TSTypeAliasDeclaration(alias) = declaration {
            self.types.insert(name, DeclaredType::Alias(alias));
        } else if let Declaration::TSInterfaceDeclaration(interface) = declaration
            && !self.types.contains_key(name)
        {
            self.types.insert(name, DeclaredType::Interface(interface));
        } else if let Declaration::ClassDeclaration(class) = declaration
            && !self.types.contains_key(name)
        {
            self.types.insert(name, DeclaredType::Class(class));
            self.values.insert(name, DeclaredValue::Class(class));
        } else {
            self.types.insert(name, DeclaredType::Unread);
            self.values.entry(name).or_insert(DeclaredValue::Unread);
        }
        vec![name]
    }

    /// Notes the function `name`. Of an overloaded one, only the forms without a body are for others.
    fn declare_function(&mut self, name: &'a str, function: &'a Function<'a>, nothrow: bool) {
        let form = (function, nothrow);
        if let Some(DeclaredValue::Function(forms)) = self.values.get_mut(name) {
            forms.extend(function.body.is_none().then_some(form));
        } else {
            let form = DeclaredValue::Function(vec![form]);
            self.values.insert(name, form);
        }
    }

    /// Whether a doc comment in front of the statement at `start` says `@nothrow`.
    fn is_marked_nothrow(&self, start: u32) -> bool {
        let first = self.comments.partition_point(|it| it.attached_to < start);
        let of_it = self.comments[first..].iter();
        let mut of_it = of_it.take_while(|it| it.attached_to == start);
        of_it.any(|it| {
            let mut words = it.content_span().source_text(self.text).split_whitespace();
            it.is_jsdoc() && words.any(|word| word == "@nothrow")
        })
    }
}
