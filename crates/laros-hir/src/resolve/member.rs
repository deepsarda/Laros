//! A name written after a `.` that names alone settle: a member of `db`, `content` or `env`, of
//! a file in `db/`, or of a Laros file brought in whole with `import * as` (Modules → Imports,
//! rules 7 and 14; Compiler → 10. The front end → Name resolution → Imports, item 3). Each part
//! that isn't there is one error, at that part, and what follows it is unknown. So is a type
//! of a Laros file brought in whole, which is imported by its own name. One that's there under a
//! name with the wrong first letter has its error where it's declared, so the right name is no
//! second one, and a message offers that name (Lexical structure → Names, rule 7).
//!
//! `dom` is walked too, for the JavaScript names Laros replaces: its types leave them out, so
//! `dom.window.fetch` gets the bare name's error (Modules → Replaced JavaScript built-ins, rule
//! 3). Any other member of `dom` waits for its types.

use laros_base::{FilePath, Name};
use laros_diagnostics::{Anchor, Arg, Code, Diagnostic, Edit, NoteId, nearest_name};

use crate::body::{Expr, ExprId};
use crate::database_name::database_name;
use crate::declared::{as_renamed, is_named_capitalized, is_to_be_called, kind_note};
use crate::exports::FileExports;
use crate::item_tree::{ItemKey, ItemKind};
use crate::scope::{
    DbLookup, DbModuleInfo, FileBinding, FoundName, ImportTarget, ProjectModules, ProjectNames,
    SharedName,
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
                | ProjectMember::EnvVar(_)
                | ProjectMember::Shared(_)
                | ProjectMember::Unknown,
            )
            | Self::WaitsForTypes => None,
        }
    }
}

impl ResolveCtx<'_> {
    /// Resolves the field expression `field`: its base, then its own name. `next` is the name
    /// written after it. Gives back what that one is looked up in.
    pub(super) fn resolve_field(&mut self, field: ExprId, next: Option<&Name>) -> Option<Holder> {
        laros_base::maybe_grow(|| {
            let Expr::Field { base, name, .. } = &self.body.exprs[field] else {
                return None;
            };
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
                self.resolve_field(inner, Some(name))
            } else {
                self.resolve_expr(*base);
                None
            };
            self.resolve_field_member(field, &holder?, name, next)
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
        next: Option<&Name>,
    ) -> Option<Holder> {
        let at = MemberAt {
            name: ResolveAnchor::ExprName {
                expr: field,
                name: 0,
            },
            dotted: ResolveAnchor::Expr(field),
        };
        if let (Holder::Database, Some(project)) = (holder, self.project) {
            self.begin_db_file_name(&project.modules(), field, name);
        }
        let member = self.member_of(holder, name, next, at);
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
            let next = usize::try_from(n).ok().and_then(|n| segments.get(n + 1));
            let member = self.member_of(&current, name, next, at(n));
            if matches!(member, Member::Project(ProjectMember::Unknown)) {
                return Resolution::Unknown;
            }
            holder = member.holder();
        }
        head
    }

    /// Looks `name` up in `holder`, reporting at `at` when it isn't there, or when it's a type of
    /// a Laros file, whatever it's written for. `next` is the name written after it.
    fn member_of(
        &mut self,
        holder: &Holder,
        name: &Name,
        next: Option<&Name>,
        at: MemberAt,
    ) -> Member {
        if name.is_missing() {
            return Member::WaitsForTypes;
        }
        let project = self.project;
        match (holder, project) {
            (Holder::Dom | Holder::DomWindow, _) => self.member_of_dom(name, next, at.name),
            (_, None) => Member::WaitsForTypes,
            (Holder::Database, Some(project)) => {
                self.member_of_db(&project.modules(), name, at.name)
            }
            (Holder::DatabaseFile(file), Some(project)) => {
                self.member_of_db_file(project, file, name, at.name)
            }
            (Holder::Content, Some(project)) => {
                self.member_of_content(&project.modules(), name, at.name)
            }
            (Holder::Env, Some(project)) => self.member_of_env(&project.modules(), name, at.name),
            (Holder::LarosFile { module, file, path }, Some(project)) => {
                let member = self.member_of_file(project, file, name, at.name);
                if let Member::Project(ProjectMember::Shared(item)) = &member
                    && is_a_type(item.kind)
                {
                    let written = Arg::Text(format!("{module}.{name}").into());
                    let by_name = self.import_by_name(item, name, path);
                    self.report(Code::F049, at.dotted, vec![written, by_name]);
                    return Member::UNKNOWN;
                }
                member
            }
        }
    }

    /// A member of `dom` or of `dom.window`: the browser's globals, reached through either.
    /// `window`, `document` and `navigator` are replaced by `dom`'s own, so they're there.
    fn member_of_dom(&mut self, name: &Name, next: Option<&Name>, at: ResolveAnchor) -> Member {
        match name.as_str() {
            "window" => Member::DomWindow,
            "document" | "navigator" => Member::WaitsForTypes,
            _ if self.report_replaced_js(name, next, at) => Member::UNKNOWN,
            _ => Member::WaitsForTypes,
        }
    }

    /// `db.<name>`. In another letter case, a file's name still finds it, so what follows the
    /// name gives no second error (Modules → Imports, "Where a file is found").
    fn member_of_db(&mut self, modules: &ProjectModules, name: &Name, at: ResolveAnchor) -> Member {
        let info = match modules.lookup_db_file(name.as_str()) {
            DbLookup::Exact(info) => info,
            DbLookup::WrongCase(info) => {
                let args = [
                    Arg::Name(name.clone()),
                    path_of(&info.file),
                    Arg::Name(info.stem.clone()),
                ];
                let anchor = self.anchor(at);
                let edit = Edit::safe_replace(anchor.clone(), info.stem.as_str());
                let wrong_case = Diagnostic::new(Code::F042, anchor, args).with_edit(edit);
                self.out.diagnostics.push(wrong_case);
                info
            }
            // The file has its error, for a name that starts so.
            DbLookup::Missing if modules.starts_a_misnamed_file(name.as_str()) => {
                return Member::UNKNOWN;
            }
            DbLookup::Missing => {
                let file = format!("{}/{name}.lr", ProjectModules::DATABASE_FOLDER);
                let otherwise =
                    Arg::Note(NoteId::AddDatabaseFile, Box::new([Arg::Text(file.into())]));
                let names = modules.db_files.values().map(|info| info.stem.clone());
                let fix = did_you_mean(name, names, otherwise);
                self.report(Code::F043, at, vec![Arg::Name(name.clone()), fix]);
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
        let (code, args) = match exports.and_then(|exports| not_a_function(&exports, info, name)) {
            Some(args) => (Code::F045, args),
            None => (Code::F044, not_in_db_file(info, name)),
        };
        self.report(code, at, args);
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
        let declared = modules.collections.keys();
        if is_to_be_called(name, declared.clone(), true) {
            return Member::UNKNOWN;
        }
        let names = declared.map(|other| as_renamed(other, true));
        let fix = did_you_mean(name, names, note(NoteId::DeclareCollection));
        self.report(Code::F047, at, vec![Arg::Name(name.clone()), fix]);
        Member::UNKNOWN
    }

    /// `env.<name>`, an entry of the config's `env` block.
    fn member_of_env(
        &mut self,
        modules: &ProjectModules,
        name: &Name,
        at: ResolveAnchor,
    ) -> Member {
        if modules.env_vars.contains_key(name) {
            return Member::Project(ProjectMember::EnvVar(name.clone()));
        }
        let declared = modules.env_vars.keys();
        if is_to_be_called(name, declared.clone(), false) {
            return Member::UNKNOWN;
        }
        let names = declared.map(|other| as_renamed(other, false));
        let fix = did_you_mean(name, names, note(NoteId::DeclareEnvEntry));
        self.report(Code::F046, at, vec![Arg::Name(name.clone()), fix]);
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
        let (code, args) = match written.find() {
            FoundName::Shared(entry) => {
                return Member::Project(ProjectMember::Shared(entry.item.clone()));
            }
            FoundName::NotShared(code, args) => (code, args),
            FoundName::Refused => return Member::UNKNOWN,
            FoundName::NotDeclared => {
                let fix = match written.nearest() {
                    Some(near) => Arg::Note(NoteId::DidYouMean, Box::new([Arg::Name(near)])),
                    None => Arg::Note(
                        NoteId::ItShares,
                        Box::new([written.shared(NoteId::BareNames)]),
                    ),
                };
                (
                    Code::F044,
                    vec![path_of(file), Arg::Name(name.clone()), fix],
                )
            }
        };
        self.report(code, at, args);
        Member::UNKNOWN
    }

    /// How the file comes to write the type `item`, `name` in the file at the import path
    /// `path`, by a name of its own: by the one an import gives it already, or with the import
    /// that brings it in, under another name when the file has a `name`.
    fn import_by_name(&self, item: &ItemKey, name: &Name, path: &str) -> Arg {
        let bindings = &self.file_scope.bindings;
        let imported_as = bindings.iter().find(
            |(_, binding)| matches!(binding, FileBinding::ImportedItem(bound) if bound == item),
        );
        if let Some((own, binding)) = imported_as {
            let own = Arg::Name(binding.as_renamed(own));
            return Arg::Note(NoteId::WriteOwnName, Box::new([own]));
        }
        let name = as_renamed(name, is_named_capitalized(item.kind));
        let import = if bindings.contains_key(&name) {
            NoteId::ImportItAs
        } else {
            NoteId::ImportItFrom
        };
        let args = [Arg::Name(name), Arg::Text(path.into())];
        Arg::Note(import, Box::new(args))
    }
}

/// Whether the name of a declaration of the kind `kind` is a type's. A type of a Laros file is
/// imported by its own name, also where the rest of the file is reached through `import * as`
/// (Modules → Imports, rule 7). A store's name is the store's type, as in `uses Theme`.
fn is_a_type(kind: ItemKind) -> bool {
    matches!(item_sort(kind), Some(Sort::Type | Sort::Store))
}

/// The arguments of `F045` for `name`, when the database file `info`, which shares `exports`,
/// declares it and it's no function: what it is, and how the code can have it. A type or a tag the file shares is
/// imported by name; anything else is its own.
fn not_a_function(exports: &FileExports, info: &DbModuleInfo, name: &Name) -> Option<Vec<Arg>> {
    let (kind, fix): (ItemKind, Arg) = if let Some(shared) = exports.get(name) {
        let path = format!("~/{}/{}", ProjectModules::DATABASE_FOLDER, info.stem);
        let shared_name = as_renamed(name, is_named_capitalized(shared.kind));
        let args = [Arg::Name(shared_name), Arg::Text(path.into())];
        (shared.kind, Arg::Note(NoteId::ImportItFrom, Box::new(args)))
    } else {
        let kind = *exports.private_names.get(name)?;
        (kind, note(NoteId::MoveToSharedFile))
    };
    Some(vec![
        Arg::Name(info.stem.clone()),
        path_of(&info.file),
        Arg::Name(name.clone()),
        note(kind_note(kind)),
        fix,
    ])
}

/// The arguments of `F044` for `name`, which the database file `info` doesn't declare: the
/// nearest of its functions, or all of them.
fn not_in_db_file(info: &DbModuleInfo, name: &Name) -> Vec<Arg> {
    let names = info.functions.keys().map(|other| as_renamed(other, false));
    let listed = || Box::new([Arg::names(NoteId::BareNames, names.clone())]);
    let all = match info.functions.len() {
        0 => note(NoteId::ItHasNoFunctions),
        1 => Arg::Note(NoteId::ItsOnlyFunctionIs, listed()),
        _ => Arg::Note(NoteId::ItsFunctionsAre, listed()),
    };
    vec![
        path_of(&info.file),
        Arg::Name(name.clone()),
        did_you_mean(name, names, all),
    ]
}

/// "Did you mean X?", the nearest of `names` to `written`, or `otherwise` when none is near.
fn did_you_mean(written: &Name, names: impl Iterator<Item = Name>, otherwise: Arg) -> Arg {
    let names: Vec<Name> = names.collect();
    match nearest_name(written.as_str(), names.iter().map(Name::as_str)) {
        Some(near) => Arg::Note(NoteId::DidYouMean, Box::new([Arg::Name(Name::new(near))])),
        None => otherwise,
    }
}

fn path_of(file: &FilePath) -> Arg {
    Arg::At(Anchor::File(file.clone()))
}

fn note(id: NoteId) -> Arg {
    Arg::Note(id, Box::new([]))
}
