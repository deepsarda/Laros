//! A name written twice in one of a declaration's lists of names: its type parameters, a
//! union's cases, a case's fields, a config's settings and `env` entries, a token group
//! (Language specification → Declarations → Scope, rule 3: "A list of names is a scope of its
//! own, so each name stands once in it"). A record's and a collection's fields are locals of
//! their signature body, and a record literal's are code, so name resolution checks both there.
//!
//! A type parameter can't take a name declared around it either: here, one of the file's scope.
//!
//! The item tree holds every such list, so each is read here once, with no body.
//!
//! The project's collections are one more such list, written across its content files, since
//! `content.Recipe` means one collection: [`collections_named_elsewhere`].

use std::collections::BTreeMap;

use laros_base::{Container, Name};
use laros_diagnostics::{
    Anchor, Arg, Diagnostic, ItemPart, Message, NoteId,
    messages::{F005, F048},
};

use crate::declared::{declared_elsewhere, declared_in, on_line, taken_in_file};
use crate::item_tree::{
    ConfigItem, Item, ItemKey, ItemKind, ItemTree, Signature, TokenGroup, UnionSig,
};
use crate::std_lib::LibraryFile;

use super::{FileBinding, FileScope, ProjectModules};

/// The error at each name of `tree` that its list already holds, and at each type parameter
/// whose name the file's `scope` declares, in written order within a list.
pub(super) fn repeated_names(tree: &ItemTree, scope: &FileScope) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    for item in tree.all_items() {
        let mut lists = Lists {
            item: &item.key,
            scope,
            out: &mut out,
        };
        lists.check(item);
    }
    standard_error_types(scope, &mut out);
    out
}

/// The error at each name that would make a type of the project one of the standard errors: every `Err(NotFound)` in
/// the file would mean it, and quietly lose its `404` (Language specification → Declarations → Scope, rule 3). It
/// stands where the name is made, so an import of a `.lr` file has one only if it renames.
fn standard_error_types(scope: &FileScope, out: &mut Vec<Diagnostic>) {
    for name in LibraryFile::STANDARD_ERRORS.map(Name::new) {
        let is_made_here = match scope.bindings.get(&name) {
            Some(FileBinding::LocalItem(item)) => item.kind.is_type(),
            Some(FileBinding::ImportedItem(item)) => {
                item.kind.is_type() && item.name.ident() != Some(&name)
            }
            // What a package or a binding file shares has no Laros declaration that could show the error.
            Some(FileBinding::BindingFileExport { .. } | FileBinding::PackageImport { .. }) => true,
            _ => false,
        };
        if is_made_here && let Some(at) = scope.declared(&name) {
            let message = F005::StandardErrorType { name };
            out.push(Diagnostic::new(message, at.clone()));
        }
    }
}

/// `F005` at each collection of the content file `tree` whose name an earlier file's collection
/// has: a collection's name is unique in the app (API reference → 13.3, the rules of a
/// collection). Two of one name in the same file are two declarations of its scope.
#[must_use]
pub fn collections_named_elsewhere(tree: &ItemTree, project: &ProjectModules) -> Vec<Diagnostic> {
    let named_elsewhere = |item: &Item| {
        let first = project.collections.get(&item.name)?;
        (first.file != item.key.file).then(|| {
            let anchor = Anchor::Item {
                item: item.key.clone(),
                part: ItemPart::Name,
            };
            let message = F005::AnythingElse {
                name: item.name.clone(),
                first: declared_elsewhere(first),
            };
            Diagnostic::new(message, anchor)
        })
    };
    tree.items
        .iter()
        .filter(|item| item.kind() == ItemKind::Collection && item.key.nth == 0)
        .filter_map(named_elsewhere)
        .collect()
}

/// The lists of one declaration.
struct Lists<'a> {
    item: &'a ItemKey,
    scope: &'a FileScope,
    out: &'a mut Vec<Diagnostic>,
}

impl Lists<'_> {
    fn check(&mut self, item: &Item) {
        let owner = self.item.name.ident();
        match &item.signature {
            Signature::Function(sig) => self.type_params(&sig.type_params, owner),
            Signature::Component(sig) | Signature::Page(sig) | Signature::Layout(sig) => {
                self.type_params(&sig.type_params, owner);
            }
            Signature::Record(sig) => self.type_params(&sig.type_params, owner),
            Signature::Union(sig) => {
                self.type_params(&sig.type_params, owner);
                self.cases(sig);
            }
            Signature::Config { items } => {
                self.settings(items, &mut 0);
                let entries = item.signature.env_entries();
                self.names(
                    entries.iter().map(|entry| &entry.name),
                    ItemPart::Env,
                    |place| on_line(NoteId::TheVariable, place),
                );
            }
            Signature::Tokens { groups } | Signature::Theme { groups } => self.tokens(groups),
            Signature::Store
            | Signature::Newtype
            | Signature::Interface
            | Signature::Impl
            | Signature::Collection(_)
            | Signature::Tag { .. }
            | Signature::Session
            | Signature::Cookie
            | Signature::Metric
            | Signature::Test
            | Signature::Constant { .. }
            | Signature::Setup => {}
        }
    }

    /// The type parameters of `owner`. An interface's function can have none, which is the one
    /// error at a list of them there (`S101`).
    fn type_params(&mut self, names: &[Name], owner: Option<&Name>) {
        if matches!(self.item.container, Some(Container::Interface(_))) {
            return;
        }
        let missing = Name::missing();
        let mut own = Vec::new();
        for (n, name) in (0..).zip(names) {
            let around = self.scope.declared(name);
            own.push(if around.is_some() { &missing } else { name });
            if let Some(declared) = around {
                let message = taken_in_file(name, declared, false);
                self.report(message, ItemPart::TypeParam(n));
            }
        }
        self.names(own, ItemPart::TypeParam, |place| {
            declared_in(
                NoteId::TheTypeParameterOf,
                owner,
                NoteId::TheTypeParameter,
                place,
            )
        });
    }

    /// A union's cases, each member that is no type of its own, and each case's fields. A case can't have the name
    /// of a type either, since whoever wrote it may have meant that type (Language specification → Types → What the
    /// compiler checks, and what it says), nor that of a standard error, whose status it would lose (→ Unions, rule 3).
    fn cases(&mut self, sig: &UnionSig) {
        let missing = Name::missing();
        let names = sig.members.iter().map(|member| {
            if !member.is_type {
                &member.name
            } else {
                &missing
            }
        });
        self.names(names, ItemPart::Member, |place| {
            on_line(NoteId::TheCase, place)
        });
        for (member, case) in (0..).zip(&sig.members) {
            let is_named = !case.is_type && !case.name.is_missing();
            if is_named && (sig.type_params.contains(&case.name) || self.is_a_type(&case.name)) {
                let name = case.name.clone();
                self.report(F005::CaseLikeAType { name }, ItemPart::Member(member));
            } else if case.params.is_some() && LibraryFile::is_standard_error(&case.name) {
                let name = case.name.clone();
                self.report(F005::StandardError { name }, ItemPart::Member(member));
            }
            let fields = case.params.iter().flatten().map(|field| &field.name);
            self.names(
                fields,
                |field| ItemPart::MemberField { member, field },
                |place| on_line(NoteId::TheField, place),
            );
        }
    }

    /// Whether the file declares or imports a type of the project called `name`.
    fn is_a_type(&self, name: &Name) -> bool {
        match self.scope.bindings.get(name) {
            Some(FileBinding::LocalItem(item) | FileBinding::ImportedItem(item)) => {
                item.kind.is_type()
            }
            Some(
                FileBinding::ImportedNamespace { .. }
                | FileBinding::BindingFileExport { .. }
                | FileBinding::PackageImport { .. }
                | FileBinding::Asset { .. }
                | FileBinding::ImportError,
            )
            | None => false,
        }
    }

    fn tokens(&mut self, groups: &[TokenGroup]) {
        self.names(
            groups.iter().map(|group| &group.name),
            ItemPart::TokenGroup,
            |place| on_line(NoteId::TheTokenGroup, place),
        );
        for (group, tokens) in (0..).zip(groups) {
            self.names(
                tokens.entries.iter().map(|entry| &entry.name),
                |token| ItemPart::Token { group, token },
                |place| on_line(NoteId::TheToken, place),
            );
        }
    }

    /// The settings of one block of a config, and of each block nested in it, which is a list
    /// of its own. `next` counts every setting read, in written order.
    fn settings(&mut self, items: &[ConfigItem], next: &mut u32) {
        laros_base::maybe_grow(|| {
            let mut first: BTreeMap<&str, u32> = BTreeMap::new();
            for item in items {
                let ConfigItem::Setting(setting) = item else {
                    continue;
                };
                let n = *next;
                *next += 1;
                if let Some(key) = setting.key.text() {
                    if let Some(&first) = first.get(key) {
                        let line = Arg::Line(self.at(ItemPart::Setting(first)));
                        self.report(F048 { name: key, line }, ItemPart::Setting(n));
                    } else {
                        first.insert(key, n);
                    }
                }
                self.settings(&setting.items, next);
            }
        });
    }

    /// Reports `F005` at each of `names` that an earlier one is. `part` names the one at a
    /// position, and `declared` says what the first is, from its place.
    fn names<'n>(
        &mut self,
        names: impl IntoIterator<Item = &'n Name>,
        part: impl Fn(u32) -> ItemPart,
        declared: impl Fn(Anchor) -> Arg,
    ) {
        let mut first: BTreeMap<&Name, u32> = BTreeMap::new();
        for (n, name) in (0..).zip(names) {
            if name.is_missing() {
                continue;
            }
            if let Some(&first) = first.get(name) {
                let what = declared(self.at(part(first)));
                self.report(
                    F005::AnythingElse {
                        name: name.clone(),
                        first: what,
                    },
                    part(n),
                );
            } else {
                first.insert(name, n);
            }
        }
    }

    fn report(&mut self, message: impl Into<Message>, part: ItemPart) {
        self.out.push(Diagnostic::new(message, self.at(part)));
    }

    fn at(&self, part: ItemPart) -> Anchor {
        Anchor::Item {
            item: self.item.clone(),
            part,
        }
    }
}
