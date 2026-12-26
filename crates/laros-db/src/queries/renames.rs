//! The quick fix at a name that starts with the wrong letter: the right name, there "and wherever the name is
//! used" (Language specification → Lexical structure → Names, rule 7).

use std::collections::{HashMap, HashSet};

use laros_base::{Name, TextRange};
use laros_diagnostics::{
    Anchor, BodyNode, BodyPart, BodyRef, Change, Code, Diagnostic, Edit, ImportPart, ItemPart,
    Locate, Place,
};
use laros_hir::{
    BodyResolution, FileBinding, ImportKind, ItemKey, LocalId, LocalOrigin, ProjectMember,
    Resolution,
};
use laros_syntax::right_name;

use crate::Db;
use crate::inputs::ItemId;
use crate::laros_file::{self as laros, LarosFile, laros_files};
use crate::locate::DbLocate;

use super::hir::{body, body_resolution, signature_body, signature_resolution};

/// A name with the wrong first letter.
struct Rename {
    /// Where its error stands among the file's.
    error: usize,
    at: TextRange,
    old: String,
    new: Name,
    /// Whether it's declared by what others name. Only types tell what uses a field or a case.
    is_declared: bool,
    /// What writes the right name in each place.
    changes: Vec<Change>,
    /// Whether the right name is another's already.
    is_taken: bool,
}

/// The names of a file that start with the wrong letter, and what each of them is.
struct Renames {
    file: LarosFile,
    list: Vec<Rename>,
    /// The declarations among them, which other files can use too.
    items: HashMap<ItemKey, usize>,
    /// Those inside a declaration, in each of its bodies: a parameter is in both.
    locals: HashMap<BodyRef, HashMap<LocalId, usize>>,
}

/// Gives each of the `errors` of `file` about a name with the wrong first letter the edit that writes the right
/// one, there and wherever the name is used. One has none where the right name is already another's, or where
/// only types tell what uses it.
///
/// Each file is read once for all of them, so many of these take no longer than one.
pub(super) fn give_renames(db: &dyn Db, file: LarosFile, errors: &mut [Diagnostic]) {
    let (locate, text) = (DbLocate::new(db), file.source().text(db));
    let wrong = errors
        .iter()
        .enumerate()
        .filter(|(_, error)| error.code() == Code::S106);
    let list: Vec<Rename> = wrong
        .filter_map(|(error, found)| {
            let at = locate.range(&found.anchor)?;
            let old = &text[at];
            let is_uppercase = old.starts_with(|c: char| c.is_ascii_uppercase());
            Some(Rename {
                error,
                at,
                old: old.to_owned(),
                new: Name::new(&right_name(old, !is_uppercase)?),
                is_declared: false,
                changes: Vec::new(),
                is_taken: false,
            })
        })
        .collect();
    if list.is_empty() {
        return;
    }
    let mut renames = Renames::declared_in(db, file, list);
    for user in laros_files(db) {
        renames.add_uses_in(db, user);
    }
    for rename in renames.list {
        if rename.is_declared && !rename.is_taken {
            errors[rename.error].edit = Some(Edit {
                changes: rename.changes.into(),
                safe: true,
            });
        }
    }
}

impl Renames {
    /// Those of the `list`, once it's known what each name in `file` declares.
    fn declared_in(db: &dyn Db, file: LarosFile, mut list: Vec<Rename>) -> Self {
        let locate = DbLocate::new(db);
        let places: HashMap<TextRange, usize> =
            (0..).zip(&list).map(|(n, rename)| (rename.at, n)).collect();
        let named = |at: Option<TextRange>| at.and_then(|at| places.get(&at)).copied();
        let mut items = HashMap::new();
        let mut locals: HashMap<BodyRef, HashMap<LocalId, usize>> = HashMap::new();
        for item in laros::file_items(db, file).all_items() {
            if let Some(n) = named(locate.item_range(&item.key, ItemPart::Name)) {
                items.insert(item.key.clone(), n);
            }
            let id = ItemId::new(db, item.key.clone());
            for (part, body) in [
                (BodyPart::Block, body(db, id)),
                (BodyPart::Signature, signature_body(db, id)),
            ] {
                let of = BodyRef {
                    item: item.key.clone(),
                    part,
                };
                let of_values = body
                    .locals
                    .iter()
                    .filter(|(_, local)| !matches!(local.origin, LocalOrigin::Field));
                let of_body: HashMap<LocalId, usize> = of_values
                    .filter_map(|(id, _)| {
                        let node = BodyNode::Local(id.into_raw());
                        Some((id, named(locate.body_range(&of, node))?))
                    })
                    .collect();
                locals.insert(of, of_body);
            }
        }
        let declared = locals.values().flat_map(HashMap::values);
        for &n in items.values().chain(declared) {
            list[n].is_declared = true;
        }
        Self {
            file,
            list,
            items,
            locals,
        }
    }

    /// Adds each use of the names in the code of `user`.
    fn add_uses_in(&mut self, db: &dyn Db, user: LarosFile) {
        let text = user.source().text(db);
        if !self.list.iter().any(|rename| text.contains(&rename.old)) {
            return;
        }
        let mut taken: HashSet<Name> = HashSet::new();
        let mut places = self.imports_of(db, user);
        if user == self.file {
            let declared = (0..)
                .zip(&self.list)
                .filter(|(_, rename)| rename.is_declared);
            places.extend(declared.map(|(n, rename)| (n, rename.at)));
        }
        let locate = DbLocate::new(db);
        for item in laros::file_items(db, user).all_items() {
            let id = ItemId::new(db, item.key.clone());
            for (part, body, resolution) in [
                (BodyPart::Block, body(db, id), body_resolution(db, id)),
                (
                    BodyPart::Signature,
                    signature_body(db, id),
                    signature_resolution(db, id),
                ),
            ] {
                let of = BodyRef {
                    item: item.key.clone(),
                    part,
                };
                let nodes = self.nodes_that_use_one(&of, &resolution);
                places.extend(
                    nodes
                        .into_iter()
                        .filter_map(|(n, node)| Some((n, locate.body_range(&of, node)?))),
                );
                taken.extend(body.names_in_scopes().cloned());
            }
        }
        // Another name for it, as after an `as`, stays.
        places.retain(|&(n, at)| text[at] == *self.list[n].old);
        places.sort_unstable_by_key(|&(n, at)| (n, at.start()));
        places.dedup();

        let scope = laros::file_scope(db, user);
        for (n, at) in places {
            let rename = &mut self.list[n];
            rename.is_taken |=
                taken.contains(&rename.new) || scope.bindings.contains_key(&rename.new);
            rename.changes.push(Change::Text {
                at: Anchor::Syntax {
                    file: user.source().path(db).clone(),
                    range: at,
                },
                place: Place::Replace,
                text: rename.new.as_str().to_owned(),
            });
        }
    }

    /// The nodes of the body `of` that use one of the names, each with which.
    fn nodes_that_use_one(
        &self,
        of: &BodyRef,
        resolution: &BodyResolution,
    ) -> Vec<(usize, BodyNode)> {
        let locals = self.locals.get(of);
        let mut nodes = Vec::new();
        let mut add = |found: &Resolution, node: BodyNode| {
            let used = if let Resolution::Item(item) = found {
                self.items.get(item)
            } else if let Resolution::Local(local) = found {
                locals.and_then(|locals| locals.get(local))
            } else {
                None
            };
            nodes.extend(used.map(|&n| (n, node)));
        };
        for (id, found) in resolution.expr_resolutions.iter() {
            add(found, BodyNode::Expr(id.into_raw()));
        }
        for (id, found) in resolution.type_resolutions.iter() {
            let (ty, segment) = (id.into_raw(), 0);
            add(found, BodyNode::TypeSegment { ty, segment });
        }
        for (id, found) in resolution.pat_resolutions.iter() {
            let (pat, segment) = (id.into_raw(), 0);
            add(found, BodyNode::PatSegment { pat, segment });
        }
        for (id, found) in resolution.element_resolutions.iter() {
            add(found, BodyNode::ElementName(id.into_raw()));
            add(found, BodyNode::ElementEndName(id.into_raw()));
        }
        for (id, found) in resolution.member_resolutions.iter() {
            if let ProjectMember::DbFunction(item)
            | ProjectMember::Collection(item)
            | ProjectMember::Shared(item) = found
            {
                let (expr, name) = (id.into_raw(), 0);
                add(
                    &Resolution::Item(item.clone()),
                    BodyNode::ExprName { expr, name },
                );
            }
        }
        nodes
    }

    /// Where the imports of `user` name one of the declarations, each with which.
    fn imports_of(&self, db: &dyn Db, user: LarosFile) -> Vec<(usize, TextRange)> {
        let (tree, scope) = (laros::file_items(db, user), laros::file_scope(db, user));
        let locate = DbLocate::new(db);
        let mut places = Vec::new();
        for (import, key) in tree
            .imports
            .iter()
            .zip(tree.import_keys(user.source().path(db)))
        {
            let ImportKind::Named(names) = &import.kind else {
                continue;
            };
            for (nth, spec) in (0..).zip(names) {
                if let Some(FileBinding::ImportedItem(item)) = scope.bindings.get(&spec.local)
                    && let Some(&n) = self.items.get(item)
                    && let Some(at) = locate.import_range(&key, ImportPart::Imported(nth))
                {
                    places.push((n, at));
                }
            }
        }
        places
    }
}
