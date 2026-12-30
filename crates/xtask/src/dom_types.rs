//! Writes `crates/laros-types/src/packages/dom/types.txt`, the types of the browser that the checker reads, out of
//! TypeScript's `lib.dom.d.ts`. That file isn't in the repository: `typescript/lib/` has it wherever TypeScript is
//! installed, and VS Code brings one along.
//!
//! The data has a line for each type, in the order of the names, so that one is found without reading the others.
//! Behind the name stands the type as JSON, in the form of a package's saved file. `typeof Event` is what `dom.Event`
//! is as a value.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use std::process::Command;

use laros_oxc::js::{JsFunction, JsObject, JsType};
use laros_oxc::{TsFile, read_typescript};
use serde_json::Value;

const DATA: &str = "crates/laros-types/src/packages/dom/types.txt";

/// A file is an `Upload` in Laros, so these three aren't types of the browser there.
const OF_LAROS: [&str; 3] = ["Blob", "File", "FileList"];

pub(crate) fn run(workspace_root: &Path, args: &[String]) -> Result<(), String> {
    let [source] = args else {
        return Err("`dom-types` takes the path of TypeScript's `lib.dom.d.ts`".to_owned());
    };
    let source = Path::new(source);
    let text = fs::read_to_string(source)
        .map_err(|e| format!("can't read `{}`: {e}", source.display()))?;
    let data = data_of(&text)?;
    let header = format!(
        "# The types of the browser, from lib.dom.d.ts of TypeScript {}, whose git hash is {}.\n\
         # Copyright (c) Microsoft Corporation, Apache License 2.0. Changed: see NOTICE. Made by `cargo xtask dom-types`.\n",
        version_of(source)?,
        hash_of(source)?,
    );
    fs::write(workspace_root.join(DATA), header + &data)
        .map_err(|e| format!("can't write `{DATA}`: {e}"))?;
    println!("dom-types: wrote `{DATA}`.");
    Ok(())
}

/// The version in the `package.json` of the TypeScript that `source` is in.
fn version_of(source: &Path) -> Result<String, String> {
    let package = source.ancestors().nth(2).map(|it| it.join("package.json"));
    let text = package.and_then(|it| fs::read_to_string(it).ok());
    let package: Option<Value> = text.and_then(|text| serde_json::from_str(&text).ok());
    let version = package.as_ref().and_then(|it| it["version"].as_str());
    let missing = || {
        format!(
            "there's no `package.json` of TypeScript around `{}`",
            source.display()
        )
    };
    version.map(str::to_owned).ok_or_else(missing)
}

fn hash_of(source: &Path) -> Result<String, String> {
    let mut git = Command::new("git");
    let output = git
        .args(["hash-object", "--no-filters"])
        .arg(source)
        .output();
    let output = output.map_err(|e| format!("can't run git: {e}"))?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).into_owned());
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

/// An interface, an alias or a variable, as the file writes it.
struct Declaration<'a> {
    name: &'a str,
    text: String,
}

fn data_of(text: &str) -> Result<String, String> {
    // JavaScript's own names are in the browser's window too. Laros has names of its own for them.
    let text = text.replace(" & typeof globalThis", "");
    let text: String = text.split_inclusive('\n').map(with_the_element).collect();
    let declarations = declarations_of(&text);
    let mut helpers = BTreeMap::new();
    for declaration in &declarations {
        if let Some(helper) = helper_of(declaration)? {
            helpers.insert(declaration.name, helper);
        }
    }

    let mut types: BTreeMap<String, JsObject> = BTreeMap::new();
    let mut aliases: BTreeMap<String, JsType> = BTreeMap::new();
    for declaration in &declarations {
        let name = declaration.name;
        let mut file = read(&with_helpers(declaration, &helpers))?;
        let export = file.exports.remove(name);
        let (ty, value) = export.map_or((None, None), |it| (it.ty, it.value));
        let class = format!("typeof {name}");
        if let Some(JsType::Named { name: written, .. }) = &value
            && let Some(object) = file.types.remove(written)
        {
            types.insert(class, object);
        } else if let Some(JsType::WorkedOut(_)) = value {
            aliases.insert(class, JsType::Unread);
        }
        if let Some(object) = file.types.remove(name) {
            join(types.entry(name.to_owned()).or_default(), object);
        } else if let Some(ty) = ty {
            aliases.insert(name.to_owned(), ty);
        }
        // Those without a name go by what's written: `{ x: number }`.
        file.types.retain(|name, _| name.starts_with('{'));
        types.append(&mut file.types);
    }
    for name in OF_LAROS {
        types.remove(name);
    }
    // These two are namespaces, and nothing is known of them.
    for name in ["typeof CSS", "typeof WebAssembly"] {
        aliases.insert(name.to_owned(), JsType::Unread);
    }
    write_listeners_once(&mut types);

    let mut lines = BTreeMap::new();
    for (name, object) in &types {
        lines.insert(name, serde_json::to_value(object));
    }
    for (name, ty) in &aliases {
        lines.insert(name, serde_json::to_value(ty));
    }
    let mut data = String::new();
    for (name, json) in lines {
        let mut json = json.map_err(|e| format!("can't write `{name}`: {e}"))?;
        leave_out_empty(&mut json);
        data.push_str(&format!("{name}\t{json}\n"));
    }
    Ok(data)
}

/// Reads `<K extends keyof List>(name: K): List[K]`, where the `List` has an element for each tag, as
/// `<K extends List>(name: string): K`. Such a `K` is the element that the list has for the text in the call.
fn with_the_element(line: &str) -> String {
    let limit = line.split_once("<K extends keyof ");
    match limit.and_then(|(_, rest)| rest.split_once('>')) {
        Some((list, _)) if list.ends_with("TagNameMap") => line
            .replace("keyof ", "")
            .replace(": K", ": string")
            .replace(&format!("{list}[K]"), "K"),
        _ => line.to_owned(),
    }
}

/// The interfaces, aliases and variables of the file. Each starts at the start of a line.
fn declarations_of(text: &str) -> Vec<Declaration<'_>> {
    let mut found: Vec<Declaration<'_>> = Vec::new();
    for line in text.split_inclusive('\n') {
        let is_start = ["interface ", "type ", "declare "]
            .iter()
            .any(|it| line.starts_with(it));
        if is_start {
            let declared = line.trim_start_matches("declare var ");
            let declared = declared
                .trim_start_matches("interface ")
                .trim_start_matches("type ");
            let mut names = declared.split(|c: char| !is_in_a_name(c));
            let name = names.next().unwrap_or_default();
            let text = String::new();
            found.push(Declaration { name, text });
        }
        if let Some(last) = found.last_mut() {
            last.text.push_str(line);
        }
    }
    // A function is in the window too. That leaves the namespaces.
    found.retain(|it| !it.text.starts_with("declare ") || it.text.starts_with("declare var "));
    found
}

const fn is_in_a_name(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '_' | '$')
}

/// What has to stand beside a declaration that names this one. An alias, a function without a name of its own and an
/// object with any names are read through, and a generic type says what an argument is that's left off.
fn helper_of(it: &Declaration<'_>) -> Result<Option<String>, String> {
    let first = it.text.lines().next().unwrap_or_default();
    if first.starts_with("type ") {
        return Ok(Some(it.text.clone()));
    }
    if !first.starts_with("interface ") {
        return Ok(None);
    }
    let file = read(&format!("export {}", it.text))?;
    let ty = file.exports.get(it.name).and_then(|it| it.ty.as_ref());
    if matches!(ty, Some(JsType::Function(_) | JsType::AnyNames(_))) {
        return Ok(Some(it.text.clone()));
    }
    let is_generic = first.starts_with(&format!("interface {}<", it.name));
    Ok(is_generic.then(|| format!("{first} }}\n")))
}

/// The text of `it` as a file, with each helper that it names, and those that they name.
fn with_helpers(it: &Declaration<'_>, helpers: &BTreeMap<&str, String>) -> String {
    let mut text = format!("export {}", it.text);
    let mut seen = BTreeSet::from([it.name]);
    let mut left = vec![it.text.as_str()];
    while let Some(part) = left.pop() {
        for word in part.split(|c: char| !is_in_a_name(c)) {
            if let Some((&name, helper)) = helpers.get_key_value(word)
                && seen.insert(name)
            {
                text.push_str(helper);
                left.push(helper);
            }
        }
    }
    text
}

fn read(text: &str) -> Result<TsFile, String> {
    read_typescript(text).map_err(|broken| {
        let lines = text.lines().take(broken.line as usize);
        let line = lines.last().unwrap_or_default();
        format!("can't read this line: {line}")
    })
}

/// Adds the second part of an interface to the first.
fn join(object: &mut JsObject, part: JsObject) {
    object.type_params = part.type_params;
    object.parents.extend(part.parents);
    object.fields.extend(part.fields);
    object.functions.extend(part.functions);
    object.items = object.items.take().or(part.items);
    object.is_open |= part.is_open;
}

/// Each interface writes how its own events are listened to, and `EventTarget` does for any event. Which type an event
/// has isn't read, so what one interface writes is right for all of them, and `EventTarget` can have it.
fn write_listeners_once(types: &mut BTreeMap<String, JsObject>) {
    let is_listener =
        |it: &JsFunction| it.name == "addEventListener" || it.name == "removeEventListener";
    let mut written = Vec::new();
    for object in types.values_mut() {
        let own: Vec<_> = object
            .functions
            .extract_if(.., |it| is_listener(it))
            .collect();
        if own.len() > written.len() {
            written = own;
        }
    }
    if let Some(target) = types.get_mut("EventTarget") {
        target.functions.append(&mut written);
    }
}

/// Takes out what a reader fills in itself, and the texts that are only for a message.
fn leave_out_empty(json: &mut Value) {
    if let Value::Object(entries) = json {
        entries.retain(|_, value| {
            leave_out_empty(value);
            !matches!(value, Value::Null | Value::Bool(false))
                && value.as_array().is_none_or(|items| !items.is_empty())
        });
        if entries.contains_key("workedOut") {
            *json = Value::from("unread");
        }
    } else if let Value::Array(items) = json {
        items.iter_mut().for_each(leave_out_empty);
    }
}
