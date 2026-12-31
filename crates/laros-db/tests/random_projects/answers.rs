//! Everything the front end works out about a project, besides its diagnostics: each file's
//! kind, item tree, exports, scope and its errors, each declaration's bodies, resolutions, kinds,
//! documentation and CSS, what the graph knows of it, and the project's own lists. Two databases that hold the same project
//! must give all of it alike, and an edit that only moves code must leave alone what holds no
//! position.

use std::collections::BTreeSet;
use std::fmt::Debug;
use std::sync::Arc;

use laros_base::{FilePath, ItemKey, Name};
use laros_db::{
    ItemId, LarosDb, LarosFile, TypeDefKeyId, body, body_kinds, body_resolution, body_source_map,
    content_files, decl_checks, destination_names, docs, env_names, file_exports,
    file_item_source_map, file_items, file_kind, file_scope, file_scope_errors, impls_of, infer,
    inhabited, project_modules, signature, signature_body, signature_body_source_map,
    signature_resolution, style_css, type_decl,
};
use laros_diagnostics::Diagnostic;
use laros_hir::{
    Body, BodyKinds, BodyResolution, BodySourceMap, EnvVarInfo, FileExports, FileKindResult,
    FileScope, ItemSourceMap, ItemTree, ProjectModules, StyleCss,
};
use laros_parse_back::{MarkupShape, Misfit, ShapeOrigins, misfits};
use laros_types::{ImplsOf, InferenceResult, InhabitedFn, ItemSignature, TypeDecl, TypeDefId};

use graph::{GraphOfDeclaration, GraphOfProject};
use shapes::shapes_of;

mod graph;
#[path = "../markup_as_written/shapes.rs"]
mod shapes;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Answers {
    /// Each Laros file's, in path order.
    files: Vec<FileAnswers>,
    project: ProjectAnswers,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct FileAnswers {
    path: FilePath,
    kind: Arc<FileKindResult>,
    items: Arc<ItemTree>,
    item_places: Arc<ItemSourceMap>,
    exports: Arc<FileExports>,
    scope: Arc<FileScope>,
    scope_errors: Arc<[Diagnostic]>,
    /// Each declaration's, in the item tree's order.
    declarations: Vec<DeclarationAnswers>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct DeclarationAnswers {
    key: ItemKey,
    body: Arc<Body>,
    body_places: Arc<BodySourceMap>,
    resolution: Arc<BodyResolution>,
    kinds: Arc<BodyKinds>,
    signature: Arc<Body>,
    signature_places: Arc<BodySourceMap>,
    signature_resolution: Arc<BodyResolution>,
    type_signature: Arc<ItemSignature>,
    type_decl: Option<Arc<TypeDecl>>,
    impls: Option<Arc<ImplsOf>>,
    inhabited: Option<InhabitedFn>,
    decl_checks: Arc<[Diagnostic]>,
    infer: Arc<InferenceResult>,
    /// Those of the body's markup, then those of the signature's.
    shapes: [(MarkupShape, ShapeOrigins); 2],
    misfits: [Vec<Misfit>; 2],
    docs: Option<Arc<str>>,
    style: Option<Arc<StyleCss>>,
    graph: GraphOfDeclaration,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ProjectAnswers {
    modules: Arc<ProjectModules>,
    env_names: Arc<[EnvVarInfo]>,
    destination_names: Option<Arc<BTreeSet<Name>>>,
    content_files: Arc<[FilePath]>,
    graph: GraphOfProject,
}

/// Which answers of two projects are compared.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Comparing {
    /// Every answer: the two hold the same text.
    Everything,
    /// Those that hold no position (AGENTS.md, section 1, rule 2), for two texts that differ
    /// only in a comment or a blank line. The source maps move then, a comment may be a
    /// declaration's documentation, and a `style` block's white space is kept in its CSS, which
    /// is compared without it.
    PositionFree,
}

/// The first answer that differs between two projects.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Difference {
    /// Which answer: "the item tree", "a body".
    pub(crate) what: &'static str,
    /// Whose it is, and where the two part, as their debug forms print them.
    pub(crate) detail: String,
}

impl Answers {
    /// Every answer about the project `db` holds, whose Laros files are `files`, in path order.
    pub(crate) fn of(db: &LarosDb, files: &[(FilePath, LarosFile)]) -> Self {
        Self {
            files: files
                .iter()
                .map(|(path, file)| file_answers(db, path, *file))
                .collect(),
            project: ProjectAnswers {
                modules: project_modules(db),
                env_names: env_names(db),
                destination_names: destination_names(db),
                content_files: content_files(db),
                graph: GraphOfProject::of(db),
            },
        }
    }

    /// The documentation of every declaration, in order.
    pub(crate) fn docs(&self) -> Vec<Option<&str>> {
        let declarations = self.files.iter().flat_map(|file| &file.declarations);
        declarations.map(|d| d.docs.as_deref()).collect()
    }

    /// The first answer that differs between `self` and `other`, of those `comparing` names.
    pub(crate) fn difference(&self, other: &Self, comparing: Comparing) -> Option<Difference> {
        let mut finder = Finder {
            comparing,
            found: None,
        };
        let paths = |answers: &Self| -> Vec<FilePath> {
            answers.files.iter().map(|f| f.path.clone()).collect()
        };
        finder.compare("the list of files", "", &paths(self), &paths(other));
        for (a, b) in self.files.iter().zip(&other.files) {
            finder.compare_files(a, b);
        }
        let (a, b) = (&self.project, &other.project);
        finder.compare("the project's modules", "", &a.modules, &b.modules);
        finder.compare(
            "the environment variables' names",
            "",
            &a.env_names,
            &b.env_names,
        );
        finder.compare(
            "the destinations' names",
            "",
            &a.destination_names,
            &b.destination_names,
        );
        finder.compare("the content files", "", &a.content_files, &b.content_files);
        a.graph.compare(&b.graph, &mut finder);
        finder.found
    }
}

fn file_answers(db: &LarosDb, path: &FilePath, file: LarosFile) -> FileAnswers {
    let items = file_items(db, file);
    let declarations = items
        .all_items()
        .map(|item| {
            let id = ItemId::new(db, item.key.clone());
            let (impls, inh) = if item.key.kind.is_type() {
                let def = TypeDefKeyId::new(db, TypeDefId::Item(item.key.clone()));
                (Some(impls_of(db, def)), Some(inhabited(db, def)))
            } else {
                (None, None)
            };
            let shapes = shapes_of(db, id);
            DeclarationAnswers {
                misfits: shapes.each_ref().map(|(shape, _)| misfits(shape)),
                shapes,
                key: item.key.clone(),
                body: body(db, id),
                body_places: body_source_map(db, id),
                resolution: body_resolution(db, id),
                kinds: body_kinds(db, id),
                signature: signature_body(db, id),
                signature_places: signature_body_source_map(db, id),
                signature_resolution: signature_resolution(db, id),
                type_signature: signature(db, id),
                type_decl: type_decl(db, id),
                impls,
                inhabited: inh,
                decl_checks: decl_checks(db, id),
                infer: infer(db, id),
                docs: docs(db, id),
                style: style_css(db, id),
                graph: GraphOfDeclaration::of(db, id),
            }
        })
        .collect();
    FileAnswers {
        path: path.clone(),
        kind: file_kind(db, file.source()),
        item_places: file_item_source_map(db, file),
        exports: file_exports(db, file),
        scope: file_scope(db, file),
        scope_errors: file_scope_errors(db, file),
        items,
        declarations,
    }
}

struct Finder {
    comparing: Comparing,
    found: Option<Difference>,
}

impl Finder {
    /// Keeps `what` of `whose` as the difference, if the two differ and nothing did before.
    fn compare<T: PartialEq + Debug + ?Sized>(
        &mut self,
        what: &'static str,
        whose: &str,
        a: &T,
        b: &T,
    ) {
        if self.found.is_none() && a != b {
            self.found = Some(Difference {
                what,
                detail: format!("{whose}\n{}", first_lines_that_differ(a, b)),
            });
        }
    }

    fn compare_files(&mut self, a: &FileAnswers, b: &FileAnswers) {
        let file = a.path.as_str();
        self.compare("the file's kind", file, &a.kind, &b.kind);
        self.compare("the item tree", file, &a.items, &b.items);
        self.compare("the exports", file, &a.exports, &b.exports);
        self.compare("the file's scope", file, &a.scope, &b.scope);
        self.compare(
            "the errors of the file's scope",
            file,
            &a.scope_errors,
            &b.scope_errors,
        );
        if self.comparing == Comparing::Everything {
            self.compare("the item source map", file, &a.item_places, &b.item_places);
        }
        for (a, b) in a.declarations.iter().zip(&b.declarations) {
            self.compare_declarations(a, b);
        }
    }

    fn compare_declarations(&mut self, a: &DeclarationAnswers, b: &DeclarationAnswers) {
        // Only printed for a difference.
        if self.found.is_some() || a == b {
            return;
        }
        let whose = format!("{:?}", a.key);
        let whose = whose.as_str();
        self.compare("the list of declarations", whose, &a.key, &b.key);
        self.compare("a body", whose, &a.body, &b.body);
        self.compare("a signature's body", whose, &a.signature, &b.signature);
        self.compare("a body's names", whose, &a.resolution, &b.resolution);
        self.compare(
            "a signature's names",
            whose,
            &a.signature_resolution,
            &b.signature_resolution,
        );
        self.compare("a body's kinds", whose, &a.kinds, &b.kinds);
        self.compare(
            "a declaration's signature",
            whose,
            &a.type_signature,
            &b.type_signature,
        );
        self.compare("a type declaration", whose, &a.type_decl, &b.type_decl);
        self.compare("a type's impls", whose, &a.impls, &b.impls);
        self.compare("a type's inhabitation", whose, &a.inhabited, &b.inhabited);
        self.compare(
            "a declaration's checks",
            whose,
            &a.decl_checks,
            &b.decl_checks,
        );
        self.compare("a body's inferred types", whose, &a.infer, &b.infer);
        self.compare("the shape of a markup", whose, &a.shapes, &b.shapes);
        self.compare("a markup's misfits", whose, &a.misfits, &b.misfits);
        a.graph.compare(&b.graph, whose, self);
        match self.comparing {
            Comparing::Everything => {
                self.compare("a body's source map", whose, &a.body_places, &b.body_places);
                self.compare(
                    "a signature's source map",
                    whose,
                    &a.signature_places,
                    &b.signature_places,
                );
                self.compare("the documentation", whose, &a.docs, &b.docs);
                self.compare("the CSS", whose, &a.style, &b.style);
            }
            Comparing::PositionFree => {
                let words = |style: &Option<Arc<StyleCss>>| -> Option<Vec<String>> {
                    let css = &style.as_ref()?.css;
                    Some(css.split_whitespace().map(str::to_owned).collect())
                };
                self.compare(
                    "the CSS, white space aside",
                    whose,
                    &words(&a.style),
                    &words(&b.style),
                );
            }
        }
    }
}

/// Where two values' debug forms part: the lines from just before the first that differs.
fn first_lines_that_differ<T: Debug + ?Sized>(a: &T, b: &T) -> String {
    let (a, b) = (format!("{a:#?}"), format!("{b:#?}"));
    let (a, b): (Vec<&str>, Vec<&str>) = (a.lines().collect(), b.lines().collect());
    let same = a.iter().zip(&b).take_while(|(a, b)| a == b).count();
    let from = same.saturating_sub(4);
    let show =
        |lines: &[&str]| lines[from.min(lines.len())..(same + 4).min(lines.len())].join("\n");
    format!("one:\n{}\nother:\n{}", show(&a), show(&b))
}
