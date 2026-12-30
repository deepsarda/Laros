//! A name written after a `.` that names alone settle: a member of `db`, `content` or `env`, of a file in `db/`, or of a
//! Laros file or a binding file brought in whole with `import * as` (Modules → Imports, rules 7 and 14; Binding files,
//! rule 1; Compiler → 10. The front end → Name resolution → Imports, item 3). Each part
//! that isn't there is one error, at that part, and what follows it is unknown. So is a type
//! of a Laros file brought in whole, which is imported by its own name. One that's there under a
//! name with the wrong first letter has its error where it's declared, so the right name is no
//! second one, and a message offers that name (Lexical structure → Names, rule 7).
//!
//! `dom` is walked too, for the JavaScript names Laros replaces: its types leave them out, so
//! `dom.window.fetch` gets the bare name's error (Modules → Replaced JavaScript built-ins, rule
//! 3). Any other member of `dom` waits for its types.

use laros_base::{FilePath, Name, looks_like_a_secret};
use laros_diagnostics::{
    Anchor, Arg, Change, Diagnostic, Edit, ImportPart, Message, NoteId, Place,
    messages::{F003, F034, F039, F043, F045, F046, F047},
    nearest_name,
};

use crate::body::{Expr, ExprId};
use crate::database_name::database_name;
use crate::exports::FileExports;
use crate::file_kind::FileKind;
use crate::item_tree::{ItemKey, ItemKind};
use crate::scope::{
    DbLookup, DbModuleInfo, EnvVarInfo, FileBinding, FoundName, ImportTarget, ProjectModules,
    ProjectNames, SharedName, nothing_called,
};
use crate::std_lib::StdId;

use super::ctx::ResolveCtx;
use super::init_order::PathUse;
use super::lookup::Next;
use super::nearest::{Sort, item_sort};
use super::{ProjectMember, Resolution, ResolveAnchor};

/// What the name after a `.` is a member of.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Holder {
    /// `db`: the files in `db/`.
    Database,
    /// `db.todos`: the functions of that file.
    DatabaseFile(FilePath),
    /// `content`: the project's collections.
    Content,
    /// `env`: the entries of the config's `env` block.
    Env,
    /// A Laros file imported whole: what it shares.
    LarosFile {
        /// The name the import gives it, `lib`.
        module: Name,
        file: FilePath,
        /// Its path as the import writes it.
        path: String,
    },
    /// A binding file or a package imported whole: what it exports.
    Foreign(ImportTarget),
    /// The module `dom`.
    Dom,
    /// `dom.window`.
    DomWindow,
}

/// Where a member is written.
#[derive(Debug, Clone, Copy)]
pub(super) struct MemberAt {
    /// Its own name, `Todo` of `lib.Todo`.
    pub(super) name: ResolveAnchor,
    /// The dotted name it ends, `lib.Todo`.
    pub(super) dotted: ResolveAnchor,
}

/// What a member turned out to be.
enum Member {
    Project(ProjectMember),
    /// `dom.window`, whose own members the walk goes on to.
    DomWindow,
    /// Nothing that names alone settle.
    WaitsForTypes,
}

impl Holder {
    /// What the members of `name` are looked up in, `resolution` being what it resolved to,
    /// when that's a holder.
    pub(super) fn of(name: &Name, resolution: &Resolution) -> Option<Self> {
        match resolution {
            Resolution::Std(StdId::DB) => Some(Self::Database),
            Resolution::Std(StdId::CONTENT) => Some(Self::Content),
            Resolution::Std(StdId::ENV) => Some(Self::Env),
            Resolution::Std(StdId::DOM) => Some(Self::Dom),
            Resolution::External(FileBinding::ImportedNamespace {
                target: ImportTarget::LarosFile { file, path },
            }) => Some(Self::LarosFile {
                module: name.clone(),
                file: file.clone(),
                path: path.clone(),
            }),
            Resolution::External(FileBinding::ImportedNamespace {
                target: target @ (ImportTarget::BindingFile(_) | ImportTarget::Package(_)),
            }) => Some(Self::Foreign(target.clone())),
            Resolution::Std(_)
            | Resolution::External(_)
            | Resolution::Local(_)
            | Resolution::Item(_)
            | Resolution::TypeParam(_)
            | Resolution::SelfType
            | Resolution::Currency(_)
            | Resolution::CaseWaiting
            | Resolution::FieldWaiting
            | Resolution::Unknown => None,
        }
    }
}

impl Member {
    /// A member that isn't there, after its one error: type checking says nothing more of it.
    const UNKNOWN: Self = Self::Project(ProjectMember::Unknown);

    /// What the name after this member is looked up in.
    fn holder(&self) -> Option<Holder> {
        match self {
            Self::Project(ProjectMember::DbFile(file)) => Some(Holder::DatabaseFile(file.clone())),
            Self::DomWindow => Some(Holder::DomWindow),
            Self::Project(
                ProjectMember::DbFunction(_)
                | ProjectMember::Collection(_)
                | ProjectMember::EnvVar { .. }
                | ProjectMember::Shared(_)
                | ProjectMember::Unknown,
            )
            | Self::WaitsForTypes => None,
        }
    }
}

impl ResolveCtx<'_> {
    /// Resolves the field expression `field`: its base, then its own name. Gives back what a name
    /// after it is looked up in.
    pub(super) fn resolve_field(&mut self, field: ExprId) -> Option<Holder> {
        laros_base::maybe_grow(|| {
            let Expr::Field { base, name, .. } = &self.body.exprs[field] else {
                return None;
            };
            if let Expr::SelfValue = self.body.exprs[*base]
                && self.at.item.kind.has_component_body()
            {
                let field = ResolveAnchor::Expr(field);
                let edit = Edit::safe_replace(self.anchor(field), name.as_str());
                let message = F039::InAComponent { name: name.clone() };
                let at = self.anchor(ResolveAnchor::Expr(*base));
                self.out
                    .diagnostics
                    .push(Diagnostic::new(message, at).with_edit(edit));
                return None;
            }
            let holder = if let Expr::Path(path) = &self.body.exprs[*base] {
                let next = Next::Member {
                    name,
                    dotted: field,
                };
                self.resolve_path(*base, next, PathUse::Refer);
                let found = self.out.expr_resolutions.get(*base);
                let (head, found) = path.segments.first().zip(found)?;
                if self.is_refused(head) {
                    // The name may mean the declaration an error refused, so nothing says what
                    // this is a member of.
                    let unknown = ProjectMember::Unknown;
                    self.out.member_resolutions.insert(field, unknown);
                    return None;
                }
                Holder::of(head, found)
            } else if let Some(inner) = self.field_before(*base) {
                self.resolve_field(inner)
            } else {
                self.resolve_expr(*base);
                None
            };
            self.resolve_field_member(field, &holder?, name)
        })
    }

    /// The field expression that `base` is, in parentheses or not.
    fn field_before(&self, base: ExprId) -> Option<ExprId> {
        let exprs = &self.body.exprs;
        let inner = if let Expr::ChainEnd(inner) = exprs[base] {
            inner
        } else {
            base
        };
        matches!(exprs[inner], Expr::Field { .. }).then_some(inner)
    }

    /// Resolves `name`, the one the field expression `field` writes, as a member of `holder`,
    /// and records what it is. Gives back what the name after it is looked up in.
    pub(super) fn resolve_field_member(
        &mut self,
        field: ExprId,
        holder: &Holder,
        name: &Name,
    ) -> Option<Holder> {
        let at = MemberAt {
            name: ResolveAnchor::ExprName {
                expr: field,
                name: 0,
            },
            dotted: ResolveAnchor::Expr(field),
        };
        if let Holder::Database = holder {
            self.begin_db_file_name(&self.project.modules(), field, name);
        }
        let member = self.member_of(holder, name, at);
        let then = member.holder();
        if let Member::Project(member) = member {
            self.out.member_resolutions.insert(field, member);
        }
        then
    }

    /// Checks the parts after the head of a dotted type's or a case pattern's path, `head` being
    /// what its head resolved to. `at` places the part at a position. Gives back what the path
    /// resolves to: `head`, since what the parts after it name is for type checking to say, or
    /// [`Resolution::Unknown`] once one has its error, so that type checking adds none.
    pub(super) fn check_path_members(
        &mut self,
        head: Resolution,
        segments: &[Name],
        at: impl Fn(u32) -> MemberAt,
    ) -> Resolution {
        let written = segments.first();
        let mut holder = written.and_then(|written| Holder::of(written, &head));
        for (n, name) in (0..).zip(segments).skip(1) {
            let Some(current) = holder else {
                break;
            };
            let member = self.member_of(&current, name, at(n));
            if matches!(member, Member::Project(ProjectMember::Unknown)) {
                return Resolution::Unknown;
            }
            holder = member.holder();
        }
        head
    }

    /// Looks `name` up in `holder`, reporting at `at` when it isn't there, or when it's a type of
    /// a Laros file, whatever it's written for.
    fn member_of(&mut self, holder: &Holder, name: &Name, at: MemberAt) -> Member {
        if name.is_missing() {
            return Member::WaitsForTypes;
        }
        let project = self.project;
        match holder {
            Holder::Dom | Holder::DomWindow => self.member_of_dom(name, at.name),
            Holder::Database => self.member_of_db(&project.modules(), name, at.name),
            Holder::DatabaseFile(file) => self.member_of_db_file(project, file, name, at.name),
            Holder::Content => self.member_of_content(&project.modules(), name, at.name),
            Holder::Env => self.member_of_env(&project.modules(), name, at.name),
            Holder::Foreign(target) => {
                let Some((message, near)) = project.error_of_name_in(target, name) else {
                    return Member::WaitsForTypes;
                };
                self.report_name(message, at.name, near.as_ref());
                Member::UNKNOWN
            }
            Holder::LarosFile { module, file, path } => {
                let member = self.member_of_file(project, file, name, at.name);
                if let Member::Project(ProjectMember::Shared(item)) = &member
                    && is_a_type(item.kind)
                {
                    self.report_type_behind_an_import(item, name, (module, path), at.dotted);
                    return Member::UNKNOWN;
                }
                member
            }
        }
    }

    /// A member of `dom` or of `dom.window`: the browser's globals, reached through either.
    /// `print` is a browser's as well as another language's.
    fn member_of_dom(&mut self, name: &Name, at: ResolveAnchor) -> Member {
        match name.as_str() {
            "window" => Member::DomWindow,
            "print" => Member::WaitsForTypes,
            _ if self.report_word_of_dom(name, at) => Member::UNKNOWN,
            _ => Member::WaitsForTypes,
        }
    }

    /// `db.<name>`. In another letter case, a file's name still finds it, so what follows the
    /// name gives no second error (Modules → Imports, "Where a file is found").
    fn member_of_db(&mut self, modules: &ProjectModules, name: &Name, at: ResolveAnchor) -> Member {
        let info = match modules.lookup_db_file(name.as_str()) {
            DbLookup::Exact(info) => info,
            DbLookup::WrongCase(info) => {
                let right = format!("db.{}", info.stem);
                let message = F003::Database { right };
                let anchor = self.anchor(at);
                let edit = Edit::safe_replace(anchor.clone(), info.stem.as_str());
                let wrong_case = Diagnostic::new(message, anchor).with_edit(edit);
                self.out.diagnostics.push(wrong_case);
                info
            }
            // The file has its error, for a name that starts so.
            DbLookup::Missing if modules.starts_a_misnamed_file(name.as_str()) => {
                return Member::UNKNOWN;
            }
            DbLookup::Missing => {
                let names = modules.db_files.values().map(|info| &info.stem);
                let near = nearest(name, names.clone());
                let name = name.clone();
                let message = match near.clone() {
                    Some(near) => Message::from(F043::Near { name, near }),
                    None if modules.db_files.is_empty() => F043::NoFiles { name }.into(),
                    None => {
                        let names = Arg::names(NoteId::Names, names.cloned());
                        F043::OtherNames { name, names }.into()
                    }
                };
                self.report_name(message, at, near.as_ref());
                return Member::UNKNOWN;
            }
        };
        Member::Project(ProjectMember::DbFile(info.file.clone()))
    }

    /// `db.<file>.<name>`, a function of the database file `file`. What else the file declares
    /// is read only when none of its functions has the name, to say what the name is.
    fn member_of_db_file(
        &mut self,
        project: &dyn ProjectNames,
        file: &FilePath,
        name: &Name,
        at: ResolveAnchor,
    ) -> Member {
        let modules = project.modules();
        let Some(info) = database_name(file).and_then(|stem| modules.db_files.get(stem)) else {
            return Member::WaitsForTypes;
        };
        if let Some(function) = info.functions.get(name) {
            return Member::Project(ProjectMember::DbFunction(function.clone()));
        }
        let exports = project.shared_by(&info.file);
        let refused = exports
            .as_ref()
            .is_some_and(|exports| exports.refused_names.contains(name));
        // `db.order.items`, where the file is `db/order.items.lr`, has its error there.
        if refused || modules.starts_a_misnamed_file(&format!("{}.{name}", info.stem)) {
            return Member::UNKNOWN;
        }
        if let Some(message) = exports.and_then(|exports| not_a_function(&exports, info, name)) {
            self.report(message, at);
            return Member::UNKNOWN;
        }
        let functions = info.functions.keys().cloned().collect();
        let (message, near) = nothing_called(name, &info.file, functions);
        self.report_name(message, at, near.as_ref());
        Member::UNKNOWN
    }

    /// `content.<name>`, one of the project's collections.
    fn member_of_content(
        &mut self,
        modules: &ProjectModules,
        name: &Name,
        at: ResolveAnchor,
    ) -> Member {
        if let Some(collection) = modules.collections.get(name) {
            return Member::Project(ProjectMember::Collection(collection.clone()));
        }
        let (near, name) = (nearest(name, modules.collections.keys()), name.clone());
        let message = match near.clone() {
            Some(near) => Message::from(F047::Near { name, near }),
            None => F047::Unknown { name }.into(),
        };
        self.report_name(message, at, near.as_ref());
        Member::UNKNOWN
    }

    /// `env.<name>`, an entry of the config's `env` block.
    fn member_of_env(
        &mut self,
        modules: &ProjectModules,
        name: &Name,
        at: ResolveAnchor,
    ) -> Member {
        if let Some(EnvVarInfo { config, name, .. }) = modules.env_vars.get(name) {
            let (config, name) = (config.clone(), name.clone());
            return Member::Project(ProjectMember::EnvVar { config, name });
        }
        let (near, name) = (nearest(name, modules.env_vars.keys()), name.clone());
        let message = match near.clone() {
            Some(near) => Message::from(F046::Near { name, near }),
            None => {
                let line = env_line(name.as_str(), self.file_kind);
                F046::Unknown { name, line }.into()
            }
        };
        self.report_name(message, at, near.as_ref());
        Member::UNKNOWN
    }

    /// `lib.<name>`, a declaration the file `file` shares. One it declares and doesn't share is
    /// the same error as in a named import.
    fn member_of_file(
        &mut self,
        project: &dyn ProjectNames,
        file: &FilePath,
        name: &Name,
        at: ResolveAnchor,
    ) -> Member {
        let Some(exports) = project.shared_by(file) else {
            return Member::WaitsForTypes;
        };
        let written = SharedName {
            name,
            file,
            exports: &exports,
            importer: self.file_kind,
        };
        match written.find() {
            FoundName::Shared(entry) => {
                return Member::Project(ProjectMember::Shared(entry.item.clone()));
            }
            FoundName::NotShared(message) => self.report(message, at),
            FoundName::Refused => {}
            FoundName::NotDeclared => {
                let (message, near) = written.not_declared();
                self.report_name(message, at, near.as_ref());
            }
        }
        Member::UNKNOWN
    }

    /// Reports the type `item` at `at`, written as `name` behind `module`, which imports its whole file from
    /// `path` (`F034`). The quick fix writes the name alone, and an import of it where the file has none.
    fn report_type_behind_an_import(
        &mut self,
        item: &ItemKey,
        name: &Name,
        (module, path): (&Name, &str),
        at: ResolveAnchor,
    ) {
        let file = self.file_scope;
        let import = match file.bindings.get(name) {
            Some(FileBinding::ImportedItem(bound)) if bound == item => Some(None),
            Some(_) => None,
            None => {
                if let Some(Anchor::Import { import, .. }) = file.declared_at.get(module) {
                    Some(Some(import.clone()))
                } else {
                    None
                }
            }
        };
        let at = self.anchor(at);
        let name = name.clone();
        let alone = Change::Text {
            at: at.clone(),
            place: Place::Replace,
            text: name.as_str().to_owned(),
        };
        let import = import.map(|import| {
            import.map(|import| Change::Text {
                at: Anchor::Import {
                    import,
                    part: ImportPart::Whole,
                },
                place: Place::Before,
                text: format!("import {{ {name} }} from \"{path}\"\n"),
            })
        });
        let mut error = Diagnostic::new(F034::BehindAnImport { name, path }, at);
        error.edit = import.map(|import| Edit {
            changes: import.into_iter().chain([alone]).collect(),
            safe: true,
        });
        self.out.diagnostics.push(error);
    }
}

/// Whether the name of a declaration of the kind `kind` is a type's. A type of a Laros file is
/// imported by its own name, also where the rest of the file is reached through `import * as`
/// (Modules → Imports, rule 7). A store's name is the store's type, as in `uses Theme`.
pub(super) fn is_a_type(kind: ItemKind) -> bool {
    matches!(item_sort(kind), Some(Sort::Type | Sort::Store))
}

/// What `F045` says of `name`, when the database file `info`, which shares `exports`, declares it
/// and it's no function. A type or a tag that the file shares is imported by name; anything else is its own.
fn not_a_function(exports: &FileExports, info: &DbModuleInfo, name: &Name) -> Option<Message> {
    if exports.get(name).is_some() {
        let file = Arg::At(Anchor::File(info.file.clone()));
        return Some(F045::Type { file }.into());
    }
    let name = name.clone();
    let is_declared = exports.private_names.contains_key(&name);
    is_declared.then(|| F045::ValueOfTheDatabase { name }.into())
}

/// The line that declares the variable `name` in the `env` block, for one that a file of the kind `file`
/// reads. A file whose code runs in the browser only reads a `public` one, and a name like a key's gets
/// the `@masked` that the lint `unmaskedKey` asks for.
fn env_line(name: &str, file: FileKind) -> String {
    let runs_in_a_browser = match file {
        FileKind::Page
        | FileKind::Layout
        | FileKind::NotFound
        | FileKind::Forbidden
        | FileKind::Component
        | FileKind::Store
        | FileKind::Client => true,
        FileKind::RouteServer
        | FileKind::Server
        | FileKind::Database
        | FileKind::Worker
        | FileKind::Content
        | FileKind::Test
        | FileKind::Tokens
        | FileKind::Config
        | FileKind::Ordinary
        | FileKind::Ignored => false,
    };
    let word = if looks_like_a_secret(name) {
        "@masked "
    } else if runs_in_a_browser {
        "public "
    } else {
        ""
    };
    format!("{word}string {name}")
}

/// The nearest of `names` to `written`, if one is near.
fn nearest<'n>(written: &Name, names: impl Iterator<Item = &'n Name>) -> Option<Name> {
    nearest_name(written.as_str(), names.map(Name::as_str)).map(Name::new)
}
