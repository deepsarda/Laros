//! `db`, `content` and `env` resolve member by member through the project's modules
//! (Compiler → 10. The front end → Name resolution → Imports, the `db.<name>` row): `db.todos` names the file `db/todos.lr`, `db.todos.forUser` its
//! function, `content.BlogPost` a collection, `env.stripeKey` a config `env` entry. A local
//! that takes the module's name shadows it, and its members are then plain fields. A test's
//! `mock db.<file>.<function>` target resolves the same way.

use std::collections::BTreeMap;

use laros_base::{ArenaMap, FilePath, Name};
use laros_diagnostics::Code;
use laros_hir::{
    Body, BodyOwner, BodyResolution, Expr, ExprId, FileKind, ItemKey, ItemKind, ItemName, ItemTree,
    ProjectMember, ProjectModules, ResolveAnchor, lower_body, lower_item_tree,
    resolve_body_in_project, resolve_file_scope,
};
use laros_syntax::parse_file;

use crate::fp;
use crate::resolve::{full, named_resolutions};

const FILES: &[(&str, &str)] = &[
    (
        "db/todos.lr",
        "record Todo { string id; string owner }\n@reads\nfunction List<Todo> forUser(string owner) { return [] }\n",
    ),
    (
        "db/users.lr",
        "@reads\nfunction boolean isAdmin(string id) { return false }\n",
    ),
    (
        "blog.content.lr",
        "collection BlogPost from \"content/blog/*.md\" { string title }\n",
    ),
    (
        "app.config.lr",
        "config {\n  env {\n    @masked string stripeKey\n  }\n}\n",
    ),
];

/// Resolves the first item of `src`, at `path`, with the project made of [`FILES`].
fn resolve_in_project(path: &str, kind: FileKind, src: &str) -> (Body, BodyResolution) {
    let trees: BTreeMap<FilePath, ItemTree> = FILES
        .iter()
        .map(|(p, text)| {
            let parsed = parse_file(&fp(p), text);
            assert_eq!(parsed.errors(), &[], "{p}");
            let path = fp(p);
            let (tree, _) = lower_item_tree(&path, &parsed.syntax());
            (path, tree)
        })
        .collect();
    let path = fp(path);
    let mut list: Vec<FilePath> = trees.keys().cloned().collect();
    list.push(path.clone());
    let project = ProjectModules::build(&list, |p| trees.get(p));

    let parsed = parse_file(&path, src);
    assert_eq!(parsed.errors(), &[]);
    let (tree, smap) = lower_item_tree(&path, &parsed.syntax());
    let (scope, _) = resolve_file_scope(&path, kind, &tree, &list, |_| None);
    let item = &tree.items[0];
    let decl = smap.item_ptr(&item.key).unwrap().to_node(&parsed.syntax());
    let (body, _) = lower_body(&BodyOwner::cast(decl.clone()).expect("a declaration"));
    let res = resolve_body_in_project(&item.key, kind, &body, &scope, &project);
    (body, res)
}

/// The field expressions reading `name`, in written order.
fn fields(body: &Body, name: &str) -> Vec<ExprId> {
    body.exprs
        .iter()
        .filter(|(_, e)| matches!(e, Expr::Field { name: n, .. } if *n == Name::new(name)))
        .map(|(id, _)| id)
        .collect()
}

fn key(file: &str, kind: ItemKind, name: &str) -> ItemKey {
    ItemKey {
        file: fp(file),
        kind,
        name: ItemName::Ident(Name::new(name)),
        nth: 0,
        container: None,
    }
}

#[test]
fn each_project_module_resolves_its_members_segment_by_segment() {
    let (body, res) = resolve_in_project(
        "lib/use.server.lr",
        FileKind::Server,
        concat!(
            "function void use(string who) {\n",
            "  log.info(db.todos.forUser(who))\n",
            "  log.info(content.BlogPost)\n",
            "  log.info(env.stripeKey)\n",
            "}\n",
        ),
    );
    assert_eq!(res.diagnostics, vec![], "got: {}", res.dump());
    assert_eq!(
        res.member_resolutions,
        ArenaMap::from_iter([
            (
                fields(&body, "todos")[0],
                ProjectMember::DbFile(fp("db/todos.lr"))
            ),
            (
                fields(&body, "forUser")[0],
                ProjectMember::DbFunction(key("db/todos.lr", ItemKind::Function, "forUser")),
            ),
            (
                fields(&body, "BlogPost")[0],
                ProjectMember::Collection(key("blog.content.lr", ItemKind::Collection, "BlogPost")),
            ),
            (
                fields(&body, "stripeKey")[0],
                ProjectMember::EnvVar(Name::new("stripeKey"))
            ),
        ])
    );
}

/// "A name that isn't there at all is an error at the name, wherever a module is made of your
/// project's own files" (Language specification → Modules → Imports → Where a file is found).
#[test]
fn a_member_the_project_lacks_is_an_error_at_its_name_and_resolves_to_unknown() {
    let (body, res) = resolve_in_project(
        "lib/use.server.lr",
        FileKind::Server,
        concat!(
            "function void use() {\n",
            "  log.info(db.orders, db.todos.missing, content.Nope, env.NOPE)\n",
            "}\n",
        ),
    );
    let at_name = |name: &str| ResolveAnchor::ExprName {
        expr: fields(&body, name)[0],
        name: 0,
    };
    let error = |code, name: &str, message: &str, fix: &str| {
        (
            code,
            at_name(name),
            String::from(message),
            String::from(fix),
            None,
        )
    };
    assert_eq!(
        full(&res),
        [
            error(
                Code::F043,
                "orders",
                "db/ has no file orders.lr, so there's no db.orders",
                "Check the spelling, or add db/orders.lr.",
            ),
            error(
                Code::F044,
                "missing",
                "db/todos.lr declares no missing",
                "Its only function is forUser.",
            ),
            error(
                Code::F047,
                "Nope",
                "content has no Nope: no .content.lr file declares a collection of that name",
                "Check the spelling, or declare it in a .content.lr file.",
            ),
            error(
                Code::F046,
                "NOPE",
                "env has no NOPE",
                "Check the spelling, or declare it in the env block of app.config.lr.",
            ),
        ],
        "got: {}",
        res.dump()
    );
    // `db.todos` is the file even when the function after it isn't one of its functions.
    assert_eq!(
        res.member_resolutions,
        ArenaMap::from_iter([
            (fields(&body, "orders")[0], ProjectMember::Unknown),
            (
                fields(&body, "todos")[0],
                ProjectMember::DbFile(fp("db/todos.lr"))
            ),
            (fields(&body, "missing")[0], ProjectMember::Unknown),
            (fields(&body, "Nope")[0], ProjectMember::Unknown),
            (fields(&body, "NOPE")[0], ProjectMember::Unknown),
        ])
    );
}

/// A name in another letter case is an error, and "until the rename, the compiler checks the file
/// as what its name was meant to say": the name is the file's all the same, and the function
/// after it that file's.
#[test]
fn a_database_file_in_another_letter_case_is_an_error_and_resolves_to_the_file() {
    let (body, res) = resolve_in_project(
        "lib/use.server.lr",
        FileKind::Server,
        "function void use(string who) {\n  log.info(db.Todos.forUser(who))\n}\n",
    );
    assert_eq!(
        full(&res),
        [(
            Code::F042,
            ResolveAnchor::ExprName {
                expr: fields(&body, "Todos")[0],
                name: 0,
            },
            String::from("db.Todos names the database file db/todos.lr in another letter case"),
            String::from("Write db.todos. laros fix writes it."),
            None,
        )],
        "got: {}",
        res.dump()
    );
    assert_eq!(
        res.member_resolutions,
        ArenaMap::from_iter([
            (
                fields(&body, "Todos")[0],
                ProjectMember::DbFile(fp("db/todos.lr"))
            ),
            (
                fields(&body, "forUser")[0],
                ProjectMember::DbFunction(key("db/todos.lr", ItemKind::Function, "forUser")),
            ),
        ])
    );
}

#[test]
fn a_local_named_db_shadows_the_module_and_its_members_are_plain_fields() {
    let (body, res) = resolve_in_project(
        "lib/use.server.lr",
        FileKind::Server,
        concat!(
            "function void use(string db) {\n",
            "  log.info(db.todos.forUser)\n",
            "}\n",
        ),
    );
    assert_eq!(res.diagnostics, vec![], "got: {}", res.dump());
    assert_eq!(fields(&body, "todos").len(), 1);
    assert_eq!(res.member_resolutions, ArenaMap::default());
}

/// A mock's target is "a `db/` function written as `db.<file>.<function>`" (Language
/// specification → Statements → Statements in a test, rule 5, and its `reports.test.lr`
/// example): its names resolve as the same names do anywhere a value goes, `db` to the module,
/// then the file, then its function.
#[test]
fn a_mocks_database_target_resolves_member_by_member() {
    let (body, res) = resolve_in_project(
        "lib/reports.test.lr",
        FileKind::Test,
        concat!(
            "test \"only an admin gets the report\" {\n",
            "  mock db.users.isAdmin => false\n",
            "  mock db.todos.forUser => []\n",
            "}\n",
        ),
    );
    assert_eq!(res.diagnostics, vec![], "got: {}", res.dump());
    assert_eq!(
        named_resolutions(&body, &res),
        [
            (String::from("db"), String::from("std db")),
            (String::from("db"), String::from("std db")),
        ]
    );
    assert_eq!(
        res.member_resolutions,
        ArenaMap::from_iter([
            (
                fields(&body, "users")[0],
                ProjectMember::DbFile(fp("db/users.lr"))
            ),
            (
                fields(&body, "isAdmin")[0],
                ProjectMember::DbFunction(key("db/users.lr", ItemKind::Function, "isAdmin")),
            ),
            (
                fields(&body, "todos")[0],
                ProjectMember::DbFile(fp("db/todos.lr"))
            ),
            (
                fields(&body, "forUser")[0],
                ProjectMember::DbFunction(key("db/todos.lr", ItemKind::Function, "forUser")),
            ),
        ])
    );
}

/// A mock whose head names nothing is the mock's one error, at its statement, offering the
/// module one edit away; the members after the unknown head resolve to nothing.
#[test]
fn a_mocks_unknown_head_is_one_error_and_its_members_resolve_to_nothing() {
    let (body, res) = resolve_in_project(
        "lib/reports.test.lr",
        FileKind::Test,
        "test \"t\" {\n  mock dbx.users.isAdmin => false\n}\n",
    );
    let (mock, _) = body.stmts.iter().next().expect("the mock");
    assert_eq!(
        full(&res),
        [(
            laros_diagnostics::Code::F007,
            ResolveAnchor::Stmt(mock),
            String::from("`dbx` isn't declared"),
            String::from("Check the spelling, or declare or import it. Did you mean `db`?"),
            None,
        )]
    );
    assert_eq!(
        named_resolutions(&body, &res),
        [(String::from("dbx"), String::from("Unknown"))]
    );
    assert_eq!(res.member_resolutions, ArenaMap::default());
}
