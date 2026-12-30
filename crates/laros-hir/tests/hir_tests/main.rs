//! Exhaustive tests for `laros-hir`: file kinds, position-free `ItemTree`, `FileExports`,
//! `ProjectModules`, `FileScope`, `Body` arenas, `BodySourceMap`, `BodyResolution`,
//! `BodyKinds`, `StyleCss`, literal decoding, multi-line dedent, and markup whitespace.

mod addresses_without_their_quotes;
mod alone;
mod attr_name_anchors;
mod attributes_as_written;
mod body;
mod body_block_roles;
mod body_every_kind;
mod body_owners_and_signatures;
mod body_strings;
mod body_value_match;
mod body_walk_and_source_map;
mod braces_in_page_text;
mod config_env_types;
mod config_settings;
mod declarations_that_lost_a_part;
mod deep_nesting;
mod doc_comments;
mod ended_chains;
mod escapes_in_strings;
mod event_handler_and_body_kinds;
mod file_kind;
mod item_tree;
mod keyword_imports;
mod lost_params;
mod lost_parts;
mod multiline_string_patterns;
mod names_declared_in_a_values_place;
mod names_of_settings;
mod number_literals;
mod places_of_a_declarations_parts;
mod project_modules;
mod recovered_values;
mod recovery_lowering;
mod refused_names;
mod resolve;
mod roles_of_an_ifs_branches;
mod same_lines;
mod scope;
mod scope_asset_imports;
mod scope_imports;
mod scope_shared_names;
mod scope_written_order;
mod signature_clauses_and_tokens;
mod statements_as_arms;
mod std_library;
mod std_names_table;
mod style_css;
mod text_in_pre_and_textarea;
mod types_the_parser_refuses;
mod types_with_a_wrong_header;
mod value_signs;
mod visit;
mod visit_every_kind_of_node;
mod what_each_file_shares;
mod white_space_in_page_text;

use std::cell::RefCell;
use std::ops::Range;

use laros_base::{FilePath, Name, TextRange};
use laros_diagnostics::{
    Anchor, Arg, BodyNode, BodyPart, Change, Code, Diagnostic, ImportPart, LineMap, Message,
    MessageLine, NoSource, Place, ShownCode, Source, one_per_line, words,
};
use laros_hir::{
    BodyKind, BodyOwner, FileKind, ItemKey, ItemKind, ItemName, ItemTree, LocalId, MarkupChild,
    Resolution, ResolveAnchor, compute_body_kinds, compute_file_exports, lower_item_tree,
};
use laros_syntax::{Parse, parse_file};

use alone::{
    lower_body_alone, lower_signature_alone, resolve_body_alone, resolve_scope_among,
    resolve_signature_alone,
};

pub fn fp(s: &str) -> FilePath {
    FilePath::new(s).expect("valid test path")
}

/// The key of the `config` in `app.config.lr`.
pub fn config_key() -> ItemKey {
    ItemKey {
        file: fp("app.config.lr"),
        kind: ItemKind::Config,
        name: ItemName::Sole,
        nth: 0,
        container: None,
    }
}

/// The range of a syntax error: its `Anchor::Syntax` range.
pub fn syntax_range(diagnostic: &Diagnostic) -> TextRange {
    let Anchor::Syntax { range, .. } = &diagnostic.anchor else {
        panic!(
            "a syntax error's anchor is `Anchor::Syntax`, not {:?}",
            diagnostic.anchor
        );
    };
    *range
}

/// `marked` without its `«»`, and the bytes each pair stood around.
pub fn unmarked(marked: &str) -> (String, Vec<Range<usize>>) {
    let mut src = String::new();
    let mut ranges = Vec::new();
    for (n, part) in marked.split(['«', '»']).enumerate() {
        if n % 2 == 1 {
            ranges.push(src.len()..src.len() + part.len());
        }
        src.push_str(part);
    }
    (src, ranges)
}

/// The line of `src` that `range` is in, with `«»` around it, which also says which one of several it is.
pub fn marked_in_its_line(src: &str, range: Range<usize>) -> String {
    let start = src[..range.start].rfind('\n').map_or(0, |at| at + 1);
    let end = src[range.end..].find('\n');
    let end = end.map_or(src.len(), |at| range.end + at);
    let (before, after) = (&src[start..range.start], &src[range.end..end]);
    format!("{before}«{}»{after}", &src[range])
}

/// The syntax errors of `parsed` that people see: one for a line, as `docs/errors.md` says it (One error
/// for a line). A test about several mistakes writes each on a line of its own, so none is hidden.
pub fn shown_errors(parsed: &Parse) -> Vec<Diagnostic> {
    let text = parsed.syntax().text().to_string();
    let range = |error: &Diagnostic| Some(syntax_range(error));
    let shown = one_per_line(
        parsed.errors().to_vec(),
        range,
        &LineMap::new(text.as_str()),
    );
    assert_eq!(shown.is_empty(), parsed.errors().is_empty(), "{text}");
    shown
}

/// The code of each of the [`shown_errors`].
pub fn shown_codes(parsed: &Parse) -> Vec<Code> {
    let shown = shown_errors(parsed);
    shown.iter().map(|error| error.code()).collect()
}

/// A [`Source`] that prints each place a message names as the anchor it names, like
/// `[Basket block local 5]`, and each quote as `…`: a test reads the whole message with the
/// anchors it holds, and a wrong anchor reads as a wrong message. A real project prints a place
/// as `path:line`; laros-db's firewall tests print them through `DbLocate`. The line of a place, which
/// is a number, prints as the anchor too.
struct NamedPlaces<'a> {
    /// How it prints an anchor.
    name: &'a dyn Fn(&Anchor) -> String,
    /// The places whose lines are asked for: each gets a number that nothing else in a message is.
    lines: RefCell<Vec<Anchor>>,
}

impl<'a> NamedPlaces<'a> {
    /// The first number that stands for a line.
    const FIRST: u32 = 4_000_000_000;

    /// What `message` says, and its help, with `name` for its places.
    fn print(message: &Message, name: &'a dyn Fn(&Anchor) -> String) -> (String, String) {
        let places = Self {
            name,
            lines: RefCell::default(),
        };
        let (text, help) = (message.text(&places), message.help(&places));
        let named = |text: String| {
            let lines = places.lines.borrow();
            (Self::FIRST..).zip(&*lines).fold(text, |text, (n, at)| {
                text.replace(&n.to_string(), &name(at))
            })
        };
        (named(text), named(help))
    }
}

impl Source for NamedPlaces<'_> {
    fn quote(&self, _anchor: &Anchor, _line: MessageLine) -> Option<ShownCode> {
        None
    }

    fn place(&self, anchor: &Anchor) -> Option<String> {
        Some((self.name)(anchor))
    }

    fn line(&self, anchor: &Anchor) -> Option<u32> {
        let mut lines = self.lines.borrow_mut();
        lines.push(anchor.clone());
        Some(Self::FIRST - 1 + u32::try_from(lines.len()).expect("a few lines"))
    }
}

/// The name of `anchor` as these tests print it.
pub fn place_name(anchor: &Anchor) -> String {
    fn item_name(name: &ItemName) -> String {
        if let ItemName::Ident(name) = name {
            name.to_string()
        } else {
            format!("{name:?}")
        }
    }
    match anchor {
        Anchor::Body { body, node } => {
            let part = match body.part {
                BodyPart::Block => "block",
                BodyPart::Signature => "signature",
            };
            let node = match node {
                BodyNode::Expr(raw) => format!("expr {raw}"),
                BodyNode::Pat(raw) => format!("pat {raw}"),
                BodyNode::Element(raw) => format!("element {raw}"),
                BodyNode::ElementName(raw) => format!("element {raw} name"),
                BodyNode::ElementEndName(raw) => format!("element {raw} end name"),
                BodyNode::AttrName { element, attr } => {
                    format!("element {element} attr {attr} name")
                }
                BodyNode::Text { element, child } => format!("element {element} text {child}"),
                BodyNode::Local(raw) => format!("local {raw}"),
                BodyNode::Type(raw) => format!("type {raw}"),
                BodyNode::TypeSegment { ty, segment } => format!("type {ty} part {segment}"),
                BodyNode::TypePath { ty, last } => format!("type {ty} to part {last}"),
                BodyNode::ExprName { expr, name } => format!("expr {expr} name {name}"),
                BodyNode::HeadField(raw) => format!("expr {raw} head field"),
                BodyNode::PatSegment { pat, segment } => format!("pat {pat} part {segment}"),
                BodyNode::PatPath { pat, last } => format!("pat {pat} to part {last}"),
                BodyNode::TypeParam { function, param } => {
                    format!("function {function} type parameter {param}")
                }
                BodyNode::Stmt(raw) => format!("stmt {raw}"),
                BodyNode::StmtWord(raw) => format!("stmt {raw} word"),
                BodyNode::StmtHead(raw) => format!("stmt {raw} head"),
            };
            format!("[{} {part} {node}]", item_name(&body.item.name))
        }
        Anchor::Item { item, part } => format!("[{} {part:?}]", item_name(&item.name)),
        Anchor::Import { import, part } => format!("[import {} {part:?}]", import.path),
        Anchor::Syntax { file, range } | Anchor::Text { file, range } => {
            format!("[{file} {range:?}]")
        }
        Anchor::File(file) => file.to_string(),
        Anchor::Project => String::from("[project]"),
    }
}

/// A diagnostic's message, its places printed by [`NamedPlaces`].
pub fn render_diag_message(message: &Message) -> String {
    NamedPlaces::print(message, &place_name).0
}

/// A diagnostic's fix, its places printed by [`NamedPlaces`].
pub fn render_diag_fix(message: &Message) -> String {
    NamedPlaces::print(message, &place_name).1
}

/// The code, the message and the fix for the JavaScript name `js` where a value goes, as the row for it in
/// the table of words has them (API reference → 3.10 JavaScript globals and what replaces them). The
/// sentences of all rows are written out in the table's own snapshot, so a test names the word alone.
#[track_caller]
pub fn replaced(js: &str) -> (Code, String, String) {
    of_word(js, words::Place::Name)
}

/// The same for `word` at `place`.
#[track_caller]
pub fn of_word(word: &str, place: words::Place) -> (Code, String, String) {
    let row = words::row(word, place).unwrap_or_else(|| panic!("no row for `{word}`"));
    said(Message::of_word(row, word))
}

/// An error that says `message`, as these tests compare it: its code, its first line and its help. A test
/// has the message's own words, and what the words stand in is written out once, in `all_messages` of
/// `laros-diagnostics`.
pub fn said(message: impl Into<Message>) -> (Code, String, String) {
    let message = message.into();
    let (text, help) = (message.text(&NoSource), message.help(&NoSource));
    (message.code(), text, help)
}

/// What `message` says, as [`said`] writes it, its places printed by [`NamedPlaces`].
pub fn says(message: &Message) -> (Code, String, String) {
    (
        message.code(),
        render_diag_message(message),
        render_diag_fix(message),
    )
}

/// [`said`], with where the error is.
pub fn said_at<At>(at: At, message: impl Into<Message>) -> (Code, At, String, String) {
    let (code, text, help) = said(message);
    (code, at, text, help)
}

/// A resolution diagnostic's link to a local of its body, read back from the place its message
/// prints, or whose line it does (an `Arg::At` or an `Arg::Line`, at the top or inside a note): the
/// local, and which relation it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RelatedLocal {
    pub local: LocalId,
    pub kind: RelatedLocalKind,
}

/// The relation of a diagnostic to a local, by its code. Only these two codes print a local's
/// place; `F009` names the later parameter or field by name, and `F010` and `F055` name a call
/// (Declarations → Scope; Components, pages and layouts → The body, rule 4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RelatedLocalKind {
    /// `F005`: where the name was first declared.
    FirstDeclared,
    /// `F006`: where the name is declared, below its use.
    DeclaredBelow,
}

impl RelatedLocalKind {
    fn of(code: Code) -> Option<Self> {
        [
            (Code::F005, Self::FirstDeclared),
            (Code::F006, Self::DeclaredBelow),
        ]
        .into_iter()
        .find_map(|(carrier, kind)| (carrier == code).then_some(kind))
    }
}

/// The first place `diagnostic`'s message prints that is a local of its body, with the
/// relation its code gives it.
pub fn related_local(diagnostic: &Diagnostic) -> Option<RelatedLocal> {
    fn local_at(args: &[Arg]) -> Option<LocalId> {
        args.iter().find_map(|arg| {
            if let Arg::At(at) | Arg::Line(at) = arg
                && let Some(ResolveAnchor::Local(local)) = ResolveAnchor::of(at)
            {
                return Some(local);
            }
            if let Arg::Note(_, inner) = arg {
                return local_at(inner);
            }
            None
        })
    }
    let local = local_at(diagnostic.message.args());
    if let Some(local) = local {
        let kind = RelatedLocalKind::of(diagnostic.code()).unwrap_or_else(|| {
            panic!(
                "{} prints the place of local {local:?}, and no relation names it",
                diagnostic.code()
            )
        });
        return Some(RelatedLocal { local, kind });
    }
    None
}

/// The anchor of `part` of the `index`th import of `tree`, the item tree of `file`.
pub fn import_at(tree: &ItemTree, file: &FilePath, index: usize, part: ImportPart) -> Anchor {
    Anchor::Import {
        import: tree
            .import_key(file, index)
            .expect("an import at that index"),
        part,
    }
}

/// The quick fix of `diagnostic`, if it has one: "safe: " and the text it writes, or "not safe: " where the code
/// does something else afterwards. A change that doesn't go in the place of the error's own node says where it goes.
pub fn quick_fix(diagnostic: &Diagnostic) -> Option<String> {
    let edit = diagnostic.edit.as_ref()?;
    let written = edit.changes.iter().map(|change| match change {
        Change::Text { at, place, text }
            if (at, *place) == (&diagnostic.anchor, Place::Replace) =>
        {
            format!("`{text}`")
        }
        Change::Text { at, place, text } => format!("`{text}` {place:?} {}", place_name(at)),
        Change::Rename { file, to } => format!("{file} to {to}"),
    });
    let safety = if edit.safe { "safe" } else { "not safe" };
    Some(format!(
        "{safety}: {}",
        written.collect::<Vec<_>>().join(", ")
    ))
}

/// The node of its body a resolution diagnostic points at.
pub fn body_anchor(diagnostic: &Diagnostic) -> ResolveAnchor {
    ResolveAnchor::of(&diagnostic.anchor)
        .unwrap_or_else(|| panic!("expected a body anchor, got {:?}", diagnostic.anchor))
}

#[test]
fn todo_item_body_resolution_body_kinds_and_comment_backdating() {
    let path = fp("components/todo-item.component.lr");
    let src_before = concat!(
        "import { Todo } from \"~/db/todos\"\n\n",
        "component TodoItem(Todo todo, Async<void>? status, void mark(boolean done), void retry()) {\n",
        "  <li class:done=@{todo.done}>\n",
        "    <label>\n",
        "      <input type=\"checkbox\" checked=@{todo.done} on:change=@{() => mark(!todo.done)} /> @{todo.title}\n",
        "    </label>\n",
        "    @match (status) {\n",
        "      null | Pending | Done => nothing\n",
        "      Failed(GaveUp(_))     => <button class=\"note\" on:click=@{() => retry()}>Not saved. Try again</button>\n",
        "      Failed                => raise\n",
        "    }\n",
        "  </li>\n",
        "}\n",
    );

    // The backdating example of Compiler → 10. The front end → Queries, and what an edit rebuilds:
    // insert a 42-byte comment above `<button ...>`.
    let src_after = src_before.replace(
        "      Failed(GaveUp(_))",
        "      <!-- shown when the save failed -->\n      Failed(GaveUp(_))",
    );

    let db_path = fp("db/todos.lr");
    let db_parse = parse_file(
        &db_path,
        "record Todo { string id; string title; boolean done }\n",
    );
    let (db_tree, _) = lower_item_tree(&db_path, &db_parse.syntax());
    let db_exp = compute_file_exports(FileKind::Database, &db_tree);

    let p_before = parse_file(&path, src_before);
    let p_after = parse_file(&path, src_after.as_str());
    assert_eq!(p_before.errors(), &[]);
    assert_eq!(p_after.errors(), &[]);

    let (tree_b, smap_b) = lower_item_tree(&path, &p_before.syntax());
    let (tree_a, smap_a) = lower_item_tree(&path, &p_after.syntax());
    assert_eq!(tree_b, tree_a);

    let item = &tree_b.items[0];
    let decl_b = smap_b
        .item_ptr(&item.key)
        .unwrap()
        .to_node(&p_before.syntax());
    let decl_a = smap_a
        .item_ptr(&item.key)
        .unwrap()
        .to_node(&p_after.syntax());

    let (body_b, bmap_b) =
        lower_body_alone(&BodyOwner::cast(decl_b.clone()).expect("a declaration"));
    let (body_a, bmap_a) =
        lower_body_alone(&BodyOwner::cast(decl_a.clone()).expect("a declaration"));

    // Core Salsa backdating invariant: comment edit leaves Body 100% EQUAL, while BodySourceMap changes!
    assert_eq!(body_b, body_a);
    assert_ne!(bmap_b, bmap_a);

    // The signature body, which holds the props' types, is equal too. Its map is as well: the
    // comment is below the signature, so nothing in it moved.
    let (sig_b, sigmap_b) =
        lower_signature_alone(&BodyOwner::cast(decl_b.clone()).expect("a declaration"));
    let (sig_a, sigmap_a) =
        lower_signature_alone(&BodyOwner::cast(decl_a.clone()).expect("a declaration"));
    assert_eq!(sig_b, sig_a);
    assert_eq!(sigmap_b, sigmap_a);

    // Verify markup whitespace rules on `TodoItem`:
    // `<label>` children must be: [Element(input), Text(" "), Insertion(todo.title)].
    let label_el = body_b
        .elements
        .iter()
        .find(|(_, el)| el.tag == Name::new("label"))
        .map(|(_, el)| el)
        .expect("label element");
    assert_eq!(label_el.children.len(), 3);
    assert!(matches!(label_el.children[0], MarkupChild::Element(_)));
    assert_eq!(label_el.children[1], MarkupChild::Text(String::from(" ")));
    assert!(matches!(label_el.children[2], MarkupChild::Insertion(_)));

    // Resolve names in `TodoItem`: ZERO diagnostics; Pending/Done/Failed/GaveUp are CaseWaiting!
    let (scope, scope_errors) = resolve_scope_among(
        &path,
        FileKind::Component,
        &tree_b,
        &[db_path.clone(), path.clone()],
        |p| if p == &db_path { Some(&db_exp) } else { None },
    );
    assert_eq!(scope_errors, vec![]);

    let res = resolve_body_alone(&item.key, FileKind::Component, &body_b, &scope);
    assert_eq!(
        res.diagnostics,
        vec![],
        "unexpected resolution errors: {}",
        res.dump()
    );

    let case_waiting_count = res
        .pat_resolutions
        .values()
        .filter(|r| matches!(r, Resolution::CaseWaiting))
        .count();
    assert_eq!(case_waiting_count, 5);

    let kinds = compute_body_kinds(item.key.kind, FileKind::Component, &body_b, &res);
    assert_eq!(kinds.root, BodyKind::Lifetime);
    assert_eq!(kinds.inner.len(), 2);
    for k in kinds.inner.values() {
        assert_eq!(*k, BodyKind::Lifetime);
    }

    let sig_res = resolve_signature_alone(&item.key, FileKind::Component, &sig_b, &scope);
    let full_dump = format!(
        "=== BODY ===\n{}=== RESOLUTION ===\n{}=== BODY KINDS ===\n{:?}\n=== SIGNATURE BODY ===\n{}=== SIGNATURE RESOLUTION ===\n{}",
        body_b.dump(),
        res.dump(),
        kinds,
        sig_b.dump(),
        sig_res.dump(),
    );
    insta::with_settings!({ snapshot_path => "../snapshots" }, {
        insta::assert_snapshot!("todo_item_hir_and_resolution", full_dump);
    });
}
