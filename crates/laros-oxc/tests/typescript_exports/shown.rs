//! What a TypeScript file exports as text that's quick to read, with everything that a [`TsFile`] says.

use std::fmt::Write;

use laros_oxc::js::{
    JsExport, JsField, JsFunction, JsObject, JsParam, JsSignature, JsType, JsTypeParam,
};
use laros_oxc::{Broken, TsFile, read_typescript};

/// What `text` exports, or the line at which it's broken.
pub(crate) fn exports_of(text: &str) -> String {
    match read_typescript(text) {
        Ok(file) => shown(&file),
        Err(Broken { line }) => format!("broken at line {line}\n"),
    }
}

/// Everything in `file`: a line for each export, then each type with a line for each of its members.
pub(crate) fn shown(file: &TsFile) -> String {
    let TsFile {
        exports,
        exports_more,
        types,
    } = file;
    let mut out = String::new();
    for (name, export) in exports {
        let JsExport {
            ty,
            value,
            can_change,
        } = export;
        write!(out, "export {name}").unwrap();
        for (kind, ty) in [("type", ty), ("value", value)] {
            if let Some(ty) = ty {
                write!(out, " {kind} {}", of_type(ty)).unwrap();
            }
        }
        if *can_change {
            out.push_str(", can change");
        }
        out.push('\n');
    }
    if *exports_more {
        out.push_str("export … from\n");
    }
    for (name, object) in types {
        writeln!(
            out,
            "{}{}",
            quoted(name),
            of_type_params(&object.type_params)
        )
        .unwrap();
        out.push_str(&members_of(object));
    }
    out
}

fn members_of(object: &JsObject) -> String {
    let JsObject {
        type_params: _,
        parents,
        fields,
        functions,
        calls,
        news,
        items,
        is_open,
    } = object;
    let mut out = String::new();
    for parent in parents {
        writeln!(out, "  extends {}", of_type(parent)).unwrap();
    }
    for JsField { name, ty, optional } in fields {
        let mark = if *optional { "?" } else { "" };
        writeln!(out, "  {name}{mark}: {}", of_type(ty)).unwrap();
    }
    for JsFunction { name, signature } in functions {
        writeln!(out, "  {name}{}", of_signature(signature)).unwrap();
    }
    for signature in calls {
        writeln!(out, "  {}", of_signature(signature)).unwrap();
    }
    for signature in news {
        writeln!(out, "  new {}", of_signature(signature)).unwrap();
    }
    if let Some(items) = items {
        writeln!(out, "  items: {}", of_type(items)).unwrap();
    }
    if *is_open {
        out.push_str("  other names\n");
    }
    out
}

fn of_signature(signature: &JsSignature) -> String {
    let JsSignature {
        type_params,
        params,
        returns,
        nothrow,
    } = signature;
    let params = params.iter().map(|param| {
        let JsParam {
            name,
            ty,
            optional,
            rest,
        } = param;
        let before = if *rest { "..." } else { "" };
        let mark = if *optional { "?" } else { "" };
        format!("{before}{name}{mark}: {}", of_type(ty))
    });
    let params: Vec<String> = params.collect();
    let mark = if *nothrow { " @nothrow" } else { "" };
    format!(
        "{}({}): {}{mark}",
        of_type_params(type_params),
        params.join(", "),
        of_type(returns)
    )
}

fn of_type_params(params: &[JsTypeParam]) -> String {
    if params.is_empty() {
        return String::new();
    }
    let params = params.iter().map(|param| {
        let JsTypeParam {
            name,
            limit,
            default,
        } = param;
        let limit = limit.as_ref().map(|it| format!(" extends {}", of_type(it)));
        let default = default.as_ref().map(|it| format!(" = {}", of_type(it)));
        format!(
            "{name}{}{}",
            limit.unwrap_or_default(),
            default.unwrap_or_default()
        )
    });
    let params: Vec<String> = params.collect();
    format!("<{}>", params.join(", "))
}

/// The words that stand for a type of the language here. A type that's found by its name can't have one of them.
const WORDS: &[&str] = &[
    "string",
    "number",
    "boolean",
    "null",
    "undefined",
    "void",
    "unknown",
    "this",
    "unread",
];

fn of_type(ty: &JsType) -> String {
    let word = match ty {
        JsType::String => "string",
        JsType::Number => "number",
        JsType::Boolean => "boolean",
        JsType::Null => "null",
        JsType::Undefined => "undefined",
        JsType::Void => "void",
        JsType::Unknown => "unknown",
        JsType::This => "this",
        JsType::Unread => "unread",
        JsType::Param(name) => return format!("'{name}"),
        JsType::Named { name, args } => {
            assert!(!WORDS.contains(&&**name), "a type called {name}");
            return format!("{}{}", quoted(name), of_args(args));
        }
        JsType::Imported { path, name, args } => {
            return format!("\"{path}\".{name}{}", of_args(args));
        }
        JsType::ValueOf { path, name } => return format!("value of \"{path}\".{name}"),
        JsType::AnyNames(value) => return format!("{{[name]: {}}}", of_type(value)),
        JsType::Union(members) => {
            let members: Vec<String> = members.iter().map(of_type).collect();
            return format!("({})", members.join(" | "));
        }
        JsType::Text(text) => return format!("{text:?}"),
        JsType::Function(form) => return format!("({})", of_signature(form)),
        JsType::WorkedOut(text) => return format!("worked-out({text})"),
    };
    word.to_owned()
}

fn of_args(args: &[JsType]) -> String {
    if args.is_empty() {
        return String::new();
    }
    let args: Vec<String> = args.iter().map(of_type).collect();
    format!("<{}>", args.join(", "))
}

/// A name that isn't one word, like `{ id: string }`, in quotes.
fn quoted(name: &str) -> String {
    let is_word = |c: char| c.is_alphanumeric() || matches!(c, '_' | '$' | '.');
    if name.chars().all(is_word) {
        name.to_owned()
    } else {
        format!("`{name}`")
    }
}
