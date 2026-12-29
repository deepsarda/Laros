//! The records that the spec describes without writing them as code: their fields, with the types and the
//! defaults that the tables of their chapters give. And the type parameters of every type.

use std::collections::BTreeSet;

use laros_hir::{Item, LibraryFile, Signature};

use super::declared::{default_value, fields, head, owner};
use super::entry::Entry;
use super::types::{in_lines, is_named};
use super::{NOT_DECLARED, before_the_dot, chapters, sources};
use crate::std_names_table::{Row, names_table, spec};

/// A fact that a chapter mentions: `Money<C> total`, `req.host` beside its type in a table, or a name alone.
struct Mentioned {
    name: String,
    ty: Option<String>,
    /// Whether it surely is a fact, and no function that's named without its `(…)`: it has a type, or it's in a
    /// row of members with facts only, like "`scheme`, `host`, `number? port`".
    is_a_fact: bool,
}

/// What `chapter` mentions of the facts of `owner`. `TimeZone.utc` is on the type's name, and no fact of a zone.
fn mentioned(chapter: &str, owner: &str) -> Vec<Mentioned> {
    let mut all = Vec::new();
    let mut header: Option<Vec<String>> = None;
    for line in chapter.lines() {
        let cells = chapters::cells(line);
        header = cells.as_ref().map(|it| header.unwrap_or(it.clone()));
        let types = header.iter().flatten().position(|it| it == "Type");
        let row = cells.unwrap_or_else(|| vec![line.to_owned()]);
        for (at, cell) in row.iter().enumerate() {
            let beside = types.filter(|types| at < *types);
            let beside = beside.and_then(|it| chapters::code(row.get(it)?).next());
            let said: Vec<Option<Entry>> = chapters::code(cell).map(chapters::read).collect();
            let is_one = |it: &Entry| it.params.is_none() && it.owner != owner;
            let is_a_member = at == 0 && header.as_ref().is_some_and(|it| it[0] == "Member");
            let only_facts = is_a_member && said.iter().all(|it| it.as_ref().is_some_and(is_one));
            let facts = said.into_iter().flatten().filter(|it| it.params.is_none());
            all.extend(facts.map(|fact| {
                let ty = fact.returns.or_else(|| beside.map(str::to_owned));
                Mentioned {
                    name: fact.name,
                    is_a_fact: only_facts || (ty.is_some() && fact.owner != owner),
                    ty,
                }
            }));
        }
    }
    all
}

/// The records that the spec doesn't write as code, each with the text of its file's chapters.
fn described() -> Vec<(&'static LibraryFile, &'static Item, String)> {
    let (_, reference) = names_table(spec());
    let as_code: BTreeSet<String> = in_lines(reference).into_iter().map(|it| it.0).collect();
    let mut all = Vec::new();
    for source in sources() {
        for item in &source.file.items().items {
            let is_a_record = matches!(item.signature, Signature::Record(_));
            if is_a_record && !as_code.contains(item.name.as_str()) {
                all.push((source.file, item, source.text_of_its_chapters(reference)));
            }
        }
    }
    all
}

/// Prints the fields whose type the chapters leave open, like `year` under "The fields, as numbers":
/// `cargo test each_field -- --nocapture`.
#[test]
fn each_field_of_a_record_that_is_not_written_as_code_is_in_its_chapters_with_its_type() {
    let (mut wrong, mut open) = (Vec::new(), Vec::new());
    for (file, item, text) in described() {
        let said = mentioned(&text, owner(file));
        for field in fields(file, item) {
            let said = said.iter().filter(|it| it.name == field.name);
            let said: Vec<&Mentioned> = said.collect();
            let types: BTreeSet<&String> = said.iter().filter_map(|it| it.ty.as_ref()).collect();
            let ty = field.ty.expect("its type");
            let shown = format!("{}: `{ty} {}`", head(file, item), field.name);
            if types.is_empty() && !said.is_empty() {
                open.push(shown);
            } else if !types.contains(&ty) {
                wrong.push(format!("{shown}, and its chapters say {types:?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    println!("{} fields\n{}", open.len(), open.join("\n"));
}

/// The table of the fields of `record` in `text`: it stands under the record's name, and may have rows for
/// functions too.
fn table_of(record: &str, text: &str) -> Option<Vec<Vec<String>>> {
    let (_, section) = text.split_once(&format!("# `{record}`\n"))?;
    let section = section.split("\n#").next()?;
    let tables = section.split("\n\n");
    let mut tables = tables.map(|it| it.lines().filter_map(chapters::cells).collect());
    tables.find(|table: &Vec<Vec<String>>| {
        let header = table.first().into_iter().flatten().map(String::as_str);
        let header: Vec<&str> = header.collect();
        matches!(header[..], ["Field", ..] | ["Member", "Type", ..])
    })
}

#[test]
fn each_table_of_fields_has_those_of_its_record_in_order_and_with_their_defaults() {
    let (mut wrong, mut compared) = (Vec::new(), Vec::new());
    for (file, item, text) in described() {
        let name = item.name.as_str();
        let Some(table) = table_of(name, &text) else {
            continue;
        };
        let fact = |row: &Vec<String>| {
            let fact = chapters::read(chapters::code(&row[0]).next()?)?;
            fact.params.is_none().then_some(fact.name)
        };
        let rows = table[1..].iter().filter_map(|row| Some((fact(row)?, row)));
        let rows: Vec<(String, &Vec<String>)> = rows.collect();
        let fields = fields(file, item);
        let said: Vec<&str> = rows.iter().map(|(name, _)| name.as_str()).collect();
        let declared: Vec<&str> = fields.iter().map(|it| it.name.as_str()).collect();
        if said != declared {
            wrong.push(format!("{name} has {declared:?}, and its table {said:?}"));
        }
        let default = table[0].iter().position(|it| it == "Default");
        for (field, (_, row)) in fields.iter().zip(&rows) {
            // "Required", "none", or "`[]`: every page".
            let said = default.map_or("Required", |it| &row[it]);
            let value = chapters::code(said).next().map(default_value);
            let is_right = match &field.default {
                None => said == "Required",
                Some(_) if value.is_none() => said == "none",
                default => *default == value,
            };
            if !is_right {
                wrong.push(format!(
                    "{name}.{}: {:?}, for {said}",
                    field.name, field.default
                ));
            }
        }
        compared.push(name);
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    let with_a_table = ["HttpResponse", "Request", "Upload", "Destination", "Allow"];
    assert_eq!(compared, with_a_table);
}

/// The other way round: `p.why` in a chapter, with its row `Async.why`.
#[test]
fn each_fact_in_a_chapter_that_has_a_row_in_the_names_table_is_declared() {
    let (table, reference) = names_table(spec());
    let is_of_a_type = |row: &&Row| ["member", "field"].contains(&row.kind);
    let rows = table.iter().filter(is_of_a_type);
    let rows: BTreeSet<&str> = rows
        .filter(|it| it.status != "later")
        .map(|it| it.name)
        .collect();
    let mut missing = BTreeSet::new();
    for source in sources() {
        let records = source.file.items().items.iter();
        let records = records.filter(|it| matches!(it.signature, Signature::Record(_)));
        let declared = records.flat_map(|it| fields(source.file, it));
        let declared: BTreeSet<String> = declared.map(|it| it.name).collect();
        let owners = before_the_dot(source.file);
        let text = source.text_of_its_chapters(reference);
        let said = mentioned(&text, owner(source.file)).into_iter();
        let said = said.filter(|it| it.is_a_fact && !declared.contains(&it.name));
        let said = said.flat_map(|it| owners.iter().map(move |of| format!("{of}.{}", it.name)));
        missing.extend(said.filter(|it| rows.contains(it.as_str())));
    }
    assert_eq!(Vec::from_iter(missing), NOT_DECLARED);
}

/// The chapters write a type with its type parameters: `Async<T, E, S>`. An interface that code declares takes
/// none (Types → Interfaces, rule 5), so the one of `Live<T>` has none. A type that no code can write has no name
/// in the chapters, and the parameters of `Collection` are compared with its functions.
#[test]
fn each_type_takes_the_type_parameters_that_its_chapters_write() {
    let (_, reference) = names_table(spec());
    let mut wrong = Vec::new();
    for source in sources() {
        let text = source.text_of_its_chapters(reference);
        let types = source.file.items().items.iter();
        let types =
            types.filter(|it| matches!(it.signature, Signature::Record(_) | Signature::Union(_)));
        for head in types.map(|it| head(source.file, it)) {
            let name = head.split('<').next().unwrap_or(&head);
            if !is_named(name) {
                continue;
            }
            let said: Vec<&str> = chapters::code(&text)
                .filter(|it| it.contains(name))
                .collect();
            let with_parameters = format!("{name}<");
            let is_right = if head == name {
                !said.iter().any(|it| it.contains(&with_parameters))
            } else {
                said.iter().any(|it| it.contains(&head))
            };
            if !is_right {
                wrong.push(format!("{}: {head}", source.name));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
