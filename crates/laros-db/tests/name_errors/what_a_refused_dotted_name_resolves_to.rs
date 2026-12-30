//! "Unresolved name", "after emitting its single diagnostic", is what a refused name is to the
//! stages after name resolution, so none of them says more about it (Compiler → 10. The front end
//! → Name resolution). A dotted type and a case's path are one name each, so an error at any part
//! of it makes it that, and never the file or the module its first part names.

use laros_base::Name;
use laros_db::{
    ItemId, LarosDb, body, body_resolution, file_items, signature_body, signature_resolution,
};
use laros_diagnostics::messages::S209;
use laros_hir::{
    Body, BodyResolution, Expr, FileBinding, ImportTarget, Pat, Path, ProjectMember, Resolution,
    TypeRef,
};

use crate::types_through_star::{LIB, lib};
use crate::{Expected, assert_errors, error, fp, near_in_file, unmark};

/// Another file that a name may lead to, a binding file.
const OWN: (&str, &str) = (
    "bindings/own.ts",
    "export class Thing {}\n/** @nothrow */\nexport function make(): Thing { return new Thing(); }\n",
);

/// Asserts the errors of `marked`, a file beside [`LIB`] that imports it as `lib`, and what each
/// dotted name in it resolves to, by the name.
#[track_caller]
fn assert_names(marked: &str, errors: &[Expected], names: &[&str]) {
    let marked = format!("import * as lib from \"./lib\"\n{marked}");
    let path = "lib/use.lr";
    assert_errors(&[LIB, OWN, (path, &marked)], errors);

    let mut db = LarosDb::default();
    for (path, text) in [LIB, OWN] {
        db.set_file(fp(path), text);
    }
    db.set_file(fp(path), unmark(&marked).0.as_str());
    let file = db.laros_file(&fp(path)).expect("a Laros file");
    let mut found = Vec::new();
    for item in file_items(&db, file).all_items() {
        let id = ItemId::new(&db, item.key.clone());
        found.extend(dotted_names(
            &signature_body(&db, id),
            &signature_resolution(&db, id),
        ));
        found.extend(dotted_names(&body(&db, id), &body_resolution(&db, id)));
    }
    found.sort();
    assert_eq!(found, names, "{marked}");
}

/// Every dotted type, case and value of `body`, and what it resolves to: `lib.Todo = unknown`.
fn dotted_names(body: &Body, resolution: &BodyResolution) -> Vec<String> {
    let mut names = Vec::new();
    let mut name = |path: &Path, resolved: Option<&Resolution>| {
        if path.segments.len() > 1 {
            let segments: Vec<&str> = path.segments.iter().map(Name::as_str).collect();
            names.push(format!("{} = {}", segments.join("."), shown(resolved)));
        }
    };
    for (id, ty) in body.types.iter() {
        if let TypeRef::Named { path, .. } = ty {
            name(path, resolution.type_resolutions.get(id));
        }
    }
    for (id, pat) in body.pats.iter() {
        if let Pat::Case { path, .. } = pat {
            name(path, resolution.pat_resolutions.get(id));
        }
    }
    for (id, member) in resolution.member_resolutions.iter() {
        let Expr::Field { base, name, .. } = &body.exprs[id] else {
            panic!("a member of nothing: {id:?}");
        };
        let of = shown(resolution.expr_resolutions.get(*base));
        let member = if let ProjectMember::Shared(item) = member {
            format!("{:?} of {}", item.name, item.file)
        } else {
            assert_eq!(member, &ProjectMember::Unknown);
            String::from("unknown")
        };
        names.push(format!("{name} in {of} = {member}"));
    }
    names
}

fn shown(resolution: Option<&Resolution>) -> String {
    if let Some(Resolution::Std(id)) = resolution {
        format!("std {}", id.name())
    } else if let Some(Resolution::Item(item)) = resolution {
        format!("{:?} of {}", item.name, item.file)
    } else if let Some(Resolution::External(binding)) = resolution {
        imported(binding)
    } else {
        assert_eq!(resolution, Some(&Resolution::Unknown));
        String::from("unknown")
    }
}

/// The package or the file an import brought in.
fn imported(binding: &FileBinding) -> String {
    if let FileBinding::PackageImport { package, .. }
    | FileBinding::ImportedNamespace {
        target: ImportTarget::Package(package),
    } = binding
    {
        format!("package {package}")
    } else if let FileBinding::ImportedNamespace {
        target: ImportTarget::LarosFile { file, .. } | ImportTarget::BindingFile(file),
    } = binding
    {
        format!("file {file}")
    } else {
        panic!("no package and no file: {binding:?}");
    }
}

/// `F028` for `Shap`, which [`LIB`] doesn't declare.
fn no_shap() -> Expected {
    near_in_file("lib/lib.lr", "Shap", "Shape")
}

#[test]
fn a_refused_dotted_type_of_a_signature_resolves_to_nothing() {
    assert_names(
        "function «lib.Todo» f(«lib.Box»<«lib.UserId»> a, List<lib.«Shap»> b) { return a }\n",
        &[lib("Todo"), lib("Box"), lib("UserId"), no_shap()],
        &[
            "lib.Box = unknown",
            "lib.Shap = unknown",
            "lib.Todo = unknown",
            "lib.UserId = unknown",
        ],
    );
    assert_names(
        "record Row { «lib.Todo» one; lib.«Shap»? other }\n",
        &[lib("Todo"), no_shap()],
        &["lib.Shap = unknown", "lib.Todo = unknown"],
    );
    assert_names(
        "function void f<T>(T a) where T is «lib.Named» «requires lib.«Shap»» { }\n",
        &[
            lib("Named"),
            // Such a function can't have the clause either, whatever it names.
            error(S209::ClauseNotHere { clause: "requires" }),
            no_shap(),
        ],
        &["lib.Named = unknown", "lib.Shap = unknown"],
    );
}

#[test]
fn a_refused_dotted_type_in_a_block_resolves_to_nothing() {
    assert_names(
        concat!(
            "function void f() {\n",
            "  «lib.Todo» made = json.parse<lib.«Shap»>(\"\")\n",
            "}\n",
        ),
        &[lib("Todo"), no_shap()],
        &["lib.Shap = unknown", "lib.Todo = unknown"],
    );
    assert_names(
        "function boolean f(Row row) { return row is «lib.Shape» }\nrecord Row { string id }\n",
        &[lib("Shape")],
        &["lib.Shape = unknown"],
    );
}

/// The error is at the type's name alone, and the case after it has no type to be one of.
#[test]
fn the_path_of_a_case_whose_type_is_refused_resolves_to_nothing() {
    assert_names(
        concat!(
            "function string f(Any a) {\n",
            "  return match (a) {\n",
            "    «lib.Todo» t => t.id\n",
            "    «lib.Shape».Circle(r) => \"\"\n",
            "    lib.«Shap».Dot => \"\"\n",
            "    _ => \"\"\n",
            "  }\n",
            "}\n",
            "union Any = type string | type number\n",
        ),
        &[lib("Todo"), lib("Shape"), no_shap()],
        &[
            "lib.Shap.Dot = unknown",
            "lib.Shape.Circle = unknown",
            "lib.Todo = unknown",
        ],
    );
}

/// Beside a refused name, what the file shares is reached as ever.
#[test]
fn a_function_reached_through_its_files_name_resolves_to_it() {
    assert_names(
        concat!(
            "function void f(«lib.Todo» t) {\n",
            "  log.info(lib.parse(\"1\"))\n",
            "  log.info(«lib.UserId»(\"1\"))\n",
            "}\n",
        ),
        &[lib("Todo"), lib("UserId")],
        &[
            "UserId in file lib/lib.lr = unknown",
            "lib.Todo = unknown",
            "parse in file lib/lib.lr = Ident(Name(\"parse\")) of lib/lib.lr",
        ],
    );
}

/// "A type inside a package's namespace is written with its dots", and so are a binding file's,
/// `dom`'s, and a case after its union's name.
#[test]
fn a_dotted_type_or_case_with_no_error_resolves_to_what_its_first_part_names() {
    assert_names(
        concat!(
            "import { Shape } from \"./lib\"\n",
            "import * as own from \"~/bindings/own.ts\"\n",
            "import Stripe from \"stripe\"\n",
            "import * as d3 from \"d3\"\n",
            "function number f(Stripe.Checkout.Session a, d3.Scale b, dom.HTMLElement c, Shape s) {\n",
            "  own.Thing thing = own.make()\n",
            "  return match (s) {\n",
            "    Shape.Circle(r) => r\n",
            "    Shape.Dot => 0\n",
            "  }\n",
            "}\n",
        ),
        &[],
        &[
            "Shape.Circle = Ident(Name(\"Shape\")) of lib/lib.lr",
            "Shape.Dot = Ident(Name(\"Shape\")) of lib/lib.lr",
            "Stripe.Checkout.Session = package stripe",
            "d3.Scale = package d3",
            "dom.HTMLElement = std dom",
            "own.Thing = file bindings/own.ts",
        ],
    );
}
