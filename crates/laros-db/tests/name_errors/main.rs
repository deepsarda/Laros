//! Every error name resolution finds in a whole project, read through the database: a member of
//! `db`, `env` or `content` that isn't there, what `import * as` reaches, a statement at a file's
//! top level, a name written twice in one list, a name JavaScript has and Laros doesn't, and
//! which unknown names stay quiet beside a declaration that lost its own (Language specification
//! → Modules → Imports, Declarations → Scope; Compiler → 10. The front end → Name resolution).
//!
//! A project is written with each error's place marked, `db.«nope».all()`, and checked against
//! the whole list of its errors: one more, one fewer, or one at another place fails.

mod addresses_without_their_quotes;
mod advice_for_types_and_headers;
mod advice_put_into_the_program;
mod bare_keys_beside_quoted_ones;
mod bodies_with_very_many_unknown_names;
mod braces_in_page_text;
mod calls_from_elsewhere_after_a_const;
mod capitalized_names_where_no_case_can_stand;
mod class_components_of_react;
mod code_in_the_messages;
mod colon_equals_in_a_values_place;
mod components_written_as_in_react;
mod config_errors;
mod config_values;
mod correct_code_like_another_languages;
mod correct_code_like_names_from_elsewhere;
mod correct_defaults_unions_and_values;
mod declarations_behind_words_of_other_languages;
mod declarations_with_a_slip;
mod declarations_without_a_value;
mod edits;
mod edits_that_write_the_declaration;
mod empty_import_names;
mod first_letters_in_other_files;
mod first_letters_of_names;
mod fragments_of_react;
mod generic_types_of_other_languages;
mod holes_left_open_before_a_quote;
mod import_lists_without_a_comma;
mod import_paths;
mod import_paths_between_folders;
mod imports_of_a_misnamed_file;
mod imports_of_scripts;
mod js_names;
mod lambdas_given_to_words_of_laros;
mod lists_of_many_names;
mod loops_with_track_and_index;
mod lost_names;
mod misnamed_and_used_above;
mod misnamed_database_files;
mod misspelled_keywords_alone;
mod names_a_lost_one_cannot_be;
mod names_behind_an_else_without_its_if;
mod names_beside_a_type_after_parts;
mod names_declared_as_in_react;
mod names_declared_twice;
mod names_from_elsewhere;
mod names_in_blocks_without_braces_between_tags;
mod names_in_other_files;
mod names_like_a_misspelled_keyword;
mod names_of_fields;
mod names_written_after_react;
mod new_before_a_class;
mod new_with_no_class_behind_it;
mod project_members;
mod records_and_maps_in_every_place;
mod refused_declarations;
mod refused_type_parameters;
mod repeated_names;
mod rest_parameters;
mod returns_in_a_body_of_markup;
mod setup_statements;
mod several_names_exported_in_one;
mod several_variables_in_one_declaration;
mod stores_named_in_clauses;
mod strings_with_an_f_before_them;
mod tests_against_undefined;
mod this_and_props_of_react;
mod this_before_a_member;
mod type_in_an_import_list;
mod type_parameters_declared_around;
mod types_and_names_alone_in_a_body;
mod types_and_names_in_every_place;
mod types_of_other_languages;
mod types_of_other_languages_before_a_value;
mod types_of_react_and_the_browser;
mod types_through_star;
mod undeclared_names_in_every_place;
mod undefined_as_a_variables_value;
mod unions_with_no_members;
mod unknown_types_inside_types_of_other_languages;
mod value_signs;
mod values_taken_apart;
mod values_through_star;
mod variables_declared_in_a_condition;
mod what_a_file_holds;
mod what_a_refused_dotted_name_resolves_to;
mod words_of_laros_called_as_functions;

use std::ops::Range;

use laros_base::FilePath;
use laros_db::{DbLocate, LarosDb, diagnostics_in_project, shown_diagnostics};
use laros_diagnostics::{
    Anchor, Arg, Change, Code, Diagnostic, Message, NoSource, NoteId,
    messages::{F005, F007, F028, F034, S020, S065, S085, S106, S189},
    words,
};

use edits::{
    Insertion, Replacement, as_replacements, bytes_of, with_rename, with_rewrites, with_safety,
};

/// An error a marked project expects at one of its marks.
#[derive(Debug, Clone)]
pub struct Expected {
    code: Code,
    message: String,
    fix: String,
    /// What `laros fix` writes in place of the marked text, for an error whose edit is that.
    rewrite: Option<String>,
    /// Whether that isn't a safe edit: "the program does something else after the edit" (Compiler →
    /// Diagnostics → What a diagnostic is, the table of `safe`).
    changes_the_program: bool,
    /// Where `rewrite` is written.
    over: Over,
    /// What `laros fix` writes somewhere else in the file, above what it writes in place of the marked text.
    insertion: Option<Insertion>,
    /// The path `laros fix` gives the file, for an error at a file whose name is the mistake.
    rename: Option<String>,
}

/// What a quick fix replaces.
#[derive(Debug, Clone)]
enum Over {
    TheMark,
    /// The mark, and this text behind it.
    TheMarkAnd(String),
    /// This text in front of the mark, and not the mark.
    InFront(String),
    /// The mark, and this text in front of it.
    TheMarkFrom(String),
    /// The mark, the first text in front of it, and the second one behind it.
    Around(String, String),
    /// This text, the last part of the mark.
    TheEnd(String),
    /// Nothing: it's written right behind the mark.
    Behind,
}

/// An error that says `message`. It has the message's own words, and what the words stand in is
/// written out once, in `all_messages` of `laros-diagnostics`.
pub fn error(message: impl Into<Message>) -> Expected {
    let message = message.into();
    error_in_full(
        message.code(),
        &message.text(&NoSource),
        &message.help(&NoSource),
    )
}

/// An error, with its sentences as a test writes them.
pub fn error_in_full(code: Code, message: &str, fix: &str) -> Expected {
    Expected {
        code,
        message: String::from(message),
        fix: String::from(fix),
        rewrite: None,
        changes_the_program: false,
        over: Over::TheMark,
        insertion: None,
        rename: None,
    }
}

impl Expected {
    pub fn rewritten_as(self, text: &str) -> Self {
        Self {
            rewrite: Some(String::from(text)),
            ..self
        }
    }

    /// [`rewritten_as`](Self::rewritten_as) for an edit that changes what the program does, or that is what
    /// only some readers mean.
    pub fn rewritten_to_do(self, text: &str) -> Self {
        Self {
            changes_the_program: true,
            ..self.rewritten_as(text)
        }
    }

    /// `laros fix` writes `text` in place of the marked text and of `after`, which stands behind
    /// the mark.
    pub fn rewritten_with(self, after: &str, text: &str) -> Self {
        Self {
            over: Over::TheMarkAnd(String::from(after)),
            ..self.rewritten_as(text)
        }
    }

    /// An edit that isn't safe, and writes `text` in place of `before`, which stands in front of the mark.
    pub fn rewritten_in_front(self, before: &str, text: &str) -> Self {
        Self {
            over: Over::InFront(String::from(before)),
            ..self.rewritten_to_do(text)
        }
    }

    /// `laros fix` writes `text` in place of `before`, which stands in front of the mark, and of the mark.
    pub fn rewritten_from(self, before: &str, text: &str) -> Self {
        Self {
            over: Over::TheMarkFrom(String::from(before)),
            ..self.rewritten_as(text)
        }
    }

    /// `laros fix` writes `text` in place of the mark, of `before` in front of it, and of `after` behind it.
    pub fn rewritten_around(self, before: &str, after: &str, text: &str) -> Self {
        Self {
            over: Over::Around(String::from(before), String::from(after)),
            ..self.rewritten_as(text)
        }
    }

    /// `laros fix` writes `text` right behind the mark.
    pub fn rewritten_behind(self, text: &str) -> Self {
        Self {
            over: Over::Behind,
            ..self.rewritten_as(text)
        }
    }

    /// `laros fix` takes out `end`, the last part of the marked text.
    pub fn without(self, end: &str) -> Self {
        Self {
            over: Over::TheEnd(String::from(end)),
            ..self.rewritten_as("")
        }
    }

    /// `laros fix` writes `import` above the file's first import, or at the top of a file with none.
    pub fn importing(self, import: &str) -> Self {
        Self {
            insertion: Some(Insertion::Import(String::from(import))),
            ..self
        }
    }

    /// `laros fix` writes `text` in front of the first `before` in the file.
    pub fn inserting(self, text: &str, before: &str) -> Self {
        let (before, text) = (String::from(before), String::from(text));
        Self {
            insertion: Some(Insertion::Before { before, text }),
            ..self
        }
    }

    /// `laros fix` writes `text` in place of the first `over` in the file, and leaves the rest of the mark.
    pub fn rewriting(self, over: &str, text: &str) -> Self {
        let (over, text) = (String::from(over), String::from(text));
        Self {
            insertion: Some(Insertion::Over { over, text }),
            ..self
        }
    }

    /// The edit goes by one of several meanings, so it isn't a safe one.
    pub fn that_some_mean(self) -> Self {
        Self {
            changes_the_program: true,
            ..self
        }
    }

    /// `laros fix` renames the file it's at to `path`.
    pub fn renamed_to(self, path: &str) -> Self {
        Self {
            rename: Some(String::from(path)),
            ..self
        }
    }

    /// Its code and its sentences.
    fn words(&self) -> String {
        in_full(self.code, &self.message, &self.fix)
    }

    /// What it says at `at`, a mark of the file `text`.
    #[track_caller]
    fn said_at(&self, text: &str, at: &Range<u32>) -> String {
        let (before, after) = (&text[..at.start as usize], &text[at.end as usize..]);
        let length = |beside: &str| u32::try_from(beside.len()).expect("a short text");
        let over = match &self.over {
            Over::TheMark => at.clone(),
            Over::TheMarkAnd(beside) => {
                assert!(
                    after.starts_with(beside),
                    "{beside:?} isn't behind the mark"
                );
                at.start..at.end + length(beside)
            }
            Over::InFront(beside) | Over::TheMarkFrom(beside) => {
                assert!(
                    before.ends_with(beside),
                    "{beside:?} isn't in front of the mark"
                );
                let has_the_mark = matches!(self.over, Over::TheMarkFrom(_));
                at.start - length(beside)..if has_the_mark { at.end } else { at.start }
            }
            Over::Around(in_front, behind) => {
                assert!(before.ends_with(in_front) && after.starts_with(behind));
                at.start - length(in_front)..at.end + length(behind)
            }
            Over::TheEnd(part) => {
                let marked = &text[at.start as usize..at.end as usize];
                assert!(marked.ends_with(part), "{part:?} doesn't end the mark");
                at.end - length(part)..at.end
            }
            Over::Behind => at.end..at.end,
        };
        assert_eq!(self.rename, None);
        let inserted = self.insertion.clone().map(|it| it.into_file(text));
        let rewritten = self.rewrite.clone().map(|text| (text, over));
        let rewrites: Vec<Replacement> = inserted.into_iter().chain(rewritten).collect();
        let words = with_rewrites(self.words(), &rewrites, Some(at));
        with_safety(words, self.changes_the_program)
    }

    /// What it says at a file as a whole, where there's nothing to rewrite.
    fn said_of_a_file(&self) -> String {
        assert_eq!(self.rewrite, None);
        let words = with_rename(self.words(), self.rename.as_deref());
        with_safety(words, self.changes_the_program)
    }
}

/// `F007`, for a name declared nowhere, with the nearest name offered for it.
pub fn unknown(name: &str, near: Option<&str>) -> Expected {
    match near {
        Some(near) => error(F007::Near { name, near }).rewritten_to_do(near),
        None => error(F007::Unknown { name }),
    }
}

/// `F007`, for a name declared nowhere that may be a text without its quotes.
pub fn unknown_or_text(name: &str) -> Expected {
    error(F007::UnknownOrAText { name }).rewritten_to_do(&format!("\"{name}\""))
}

/// `F007`, for a function that's called and declared nowhere.
pub fn unknown_function(name: &str) -> Expected {
    error(F007::Function { name })
}

/// `F007`, for a tag's name in a `@reads` or a `@writes`, declared nowhere.
pub fn unknown_tag(name: &str) -> Expected {
    error(F007::Tag { name })
}

/// `F007`, for a component declared nowhere, whose name is no tag of HTML either.
pub fn unknown_component(name: &str) -> Expected {
    error(F007::Component { name })
}

/// `F005`, for a second `name` in one scope, where `first` is what has it already.
pub fn declared(name: &str, first: Arg) -> Expected {
    error(F005::AnythingElse { name, first })
}

/// `F005`, for a second `name` where an import on the line `line` is the first.
pub fn imported(name: &str, line: &str) -> Expected {
    let first = on_line(NoteId::TheImport, line);
    error(F005::Import { name, first })
}

/// "the record on line 3".
pub fn on_line(what: NoteId, line: &str) -> Arg {
    NoteId::OnLine.with([Arg::from(what), Arg::from(line)])
}

/// `S106`, for the name of `kind`, like "a record", that has to be called `right`.
pub fn wrong_letter(kind: &str, right: &str) -> Expected {
    if kind == "a component" {
        error(S106::UppercaseComponent { right })
    } else if right.starts_with(|c: char| c.is_ascii_uppercase()) {
        error(S106::Uppercase { kind, right })
    } else {
        error(S106::Lowercase { kind, right })
    }
}

/// `F028`, for a `name` that `file` doesn't have, where `near` is the one that's meant, which the edit writes.
pub fn near_in_file(file: &str, name: &str, near: &str) -> Expected {
    error(F028::Near { file, name, near }).rewritten_to_do(near)
}

/// `F028`, for a `name` that `file` doesn't have and that's near none of `names`, which can be used from
/// there.
pub fn not_in_file(file: &str, name: &str, names: &[&str]) -> Expected {
    let names = NoteId::Names.with(names.iter().copied());
    error(F028::OtherNames { file, name, names })
}

/// The error of the row for `word` at `place` in the table of words, if it has one. The sentences of all
/// rows are written out in the table's own snapshot, so a test names the word alone.
fn of_row(word: &str, place: words::Place) -> Option<Expected> {
    // One of React's may stand behind its name, and is told as it's written.
    let row = words::row(word.strip_prefix("React.").unwrap_or(word), place)?;
    let says = Message::of_word(row, word);
    let (text, help) = (says.text(&NoSource), says.help(&NoSource));
    Some(error_in_full(says.code(), &text, &help))
}

/// The error of `word` at `place`, which has a row.
#[track_caller]
pub fn of_word(word: &str, place: words::Place) -> Expected {
    of_row(word, place).unwrap_or_else(|| panic!("no row for `{word}`"))
}

/// `S152`, for a sign of another language behind a type. `ty` is the whole type with the sign marked, like
/// `string«[]»?`, and `right` is that type in Laros, which the quick fix leaves there.
#[track_caller]
pub fn sign_behind(ty: &str, right: &str) -> Expected {
    let (before, rest) = ty.split_once('«').expect("a mark");
    let (sign, after) = rest.split_once('»').expect("the mark's end");
    let error = of_word(sign, words::Place::BehindType);
    let of_type = before.trim_end();
    match right.strip_prefix(of_type) {
        // In `string «| null»` only what stands behind the `string` changes.
        Some(behind) if sign != "[]" => {
            error.rewritten_around(&before[of_type.len()..], after, behind)
        }
        _ => error.rewritten_around(before, after, right),
    }
}

/// `S152`, for a `|` between two types where one goes. It has no quick fix.
#[track_caller]
pub fn joined_types() -> Expected {
    of_word("|", words::Place::BehindType)
}

/// `F008`, for the `name` of another language that a value or a component goes by.
#[track_caller]
pub fn not_laros(name: &str) -> Expected {
    use words::Place::{CalledName, Element, Name};
    let rows = [Name, CalledName, Element].map(|place| of_row(name, place));
    let row = rows.into_iter().flatten().next();
    row.unwrap_or_else(|| panic!("no row for `{name}`"))
}

/// `S189`, at a `word` that's nearly `keyword`. The quick fix writes that, which is a guess.
pub fn misspelled(word: &str, keyword: &str) -> Expected {
    let message = S189 {
        found: word,
        near: keyword,
    };
    error(message).rewritten_to_do(keyword)
}

/// `F056`, for a word of Laros's own that's called as if it were a function.
#[track_caller]
pub fn no_function(word: &str) -> Expected {
    of_word(word, words::Place::CalledWord)
}

/// `F034`, for the type `name` of another language, with the quick fix of its row.
#[track_caller]
pub fn no_foreign_type(name: &str) -> Expected {
    let expected = of_word(name, words::Place::Type);
    let row = words::row(name, words::Place::Type).expect("a row").row();
    match row.swapped(name) {
        // With more than one thing to do, only some readers mean the one that's written.
        Some(laros) if row.help.len() == 1 => expected.rewritten_as(&laros),
        Some(laros) => expected.rewritten_to_do(&laros),
        None => expected,
    }
}

/// `F034`, for a type declared nowhere, with no name near it.
pub fn no_type(name: &str) -> Expected {
    let (first, rest) = name.split_at(1);
    let right = first.to_ascii_uppercase() + rest;
    if right == name {
        error(F034::Unknown { name })
    } else {
        error(F034::UnknownInLowercase { name, right })
    }
}

/// `F034`, for a type declared nowhere, with the nearest name offered for it.
pub fn no_type_near(name: &str, near: &str) -> Expected {
    error(F034::Near { name, near }).rewritten_to_do(near)
}

/// `F034`, for one capital letter that stands for a type in a function, which has no `<T>` for it.
pub fn no_type_parameter(name: &str) -> Expected {
    error(F034::SingleLetter { name })
}

/// `S020`, where a `kind`, a variable or a parameter, has a type and no name.
pub fn only_a_type(kind: &str) -> Expected {
    error(S020::NameAfterAType { kind })
}

/// `S020`, where a function has no name.
pub fn no_function_name() -> Expected {
    error(S020::Name {
        kind: "function",
        example: "function void save()",
    })
}

/// `S020`, at `found`, a word or a sign that doesn't fit there.
pub fn leftover(found: &str) -> Expected {
    error(S020::Leftover {
        found: NoteId::Quoted.with([found]),
    })
}

/// `S020`, where `missing`, a sign, should be right behind `word`. `laros fix` writes it.
pub fn no_sign(missing: &str, word: &str) -> Expected {
    error(S020::Bracket {
        missing,
        place: NoteId::AfterWord.with([word]),
    })
}

/// `S065`, where a name should be behind `sign`.
pub fn no_name_after(sign: &str) -> Expected {
    error(S065::Value {
        sign,
        what: NoteId::MissingName,
    })
}

/// `S085`, at the name of `declared`, a variable as far as that name. `value` is the empty one of its type, if it
/// has one: the quick fix writes it, which is a guess.
pub fn no_value(declared: &str, value: Option<&str>) -> Expected {
    let words = ["mut ", "derived ", "mount "];
    let takes_mut = !words.iter().any(|word| declared.starts_with(word));
    no_value_where(takes_mut, declared, value)
}

/// [`no_value`] for a constant at the top of a file, which can't have a `mut`.
pub fn no_value_at_the_top(declared: &str, value: Option<&str>) -> Expected {
    no_value_where(false, declared, value)
}

fn no_value_where(takes_mut: bool, declared: &str, value: Option<&str>) -> Expected {
    let (before, name) = declared.rsplit_once(' ').expect("a type and a name");
    let example = format!("{declared} = {}", value.unwrap_or("…"));
    let expected = match (takes_mut, before.ends_with('?')) {
        (true, false) => error(S085::Plain { name, example }),
        (false, false) => error(S085::Mut { name, example }),
        (true, true) => error(S085::Nullable { name, example }),
        (false, true) => error(S085::MutAndNullable { name, example }),
    };
    match value {
        Some(value) => expected
            .rewritten_behind(&format!(" = {value}"))
            .that_some_mean(),
        None => expected,
    }
}

/// One error as it's compared: where it is, then what it says, on a line each. An error at a
/// file as a whole, whose name is the mistake, has no range.
pub type Line = (String, Option<Range<u32>>, String);

/// Asserts that the project `files`, each a path and its marked text, has the errors `expected`
/// and no other: one at each mark, the files in the order they're given and each one's marks in
/// the order they open.
#[track_caller]
pub fn assert_errors(files: &[(&str, &str)], expected: &[Expected]) {
    let (found, expected) = compare(files, expected);
    assert_eq!(found, expected);
}

/// [`assert_errors`], where `misnamed`, a path of `files` and its error, has that error at the
/// file itself too.
#[track_caller]
pub fn assert_errors_and_misnamed(
    files: &[(&str, &str)],
    misnamed: (&str, &Expected),
    expected: &[Expected],
) {
    let (found, mut expected) = compare(files, expected);
    let (path, e) = misnamed;
    // Before the errors inside the file, and after those of the files before it.
    let order = |path: &str| files.iter().position(|(file, _)| *file == path);
    let at = expected.partition_point(|(file, ..)| order(file) < order(path));
    expected.insert(at, (String::from(path), None, e.said_of_a_file()));
    assert_eq!(found, expected);
}

/// The errors the project `files` has, and `expected` at its marks, both as [`assert_errors`]
/// compares them.
#[track_caller]
pub fn compare(files: &[(&str, &str)], expected: &[Expected]) -> (Vec<Line>, Vec<Line>) {
    let (db, marks) = project(files);
    assert_eq!(marks.len(), expected.len(), "a mark for each error");
    let expected: Vec<Line> = marks
        .into_iter()
        .zip(expected)
        .map(|((path, text, at), e)| {
            let said = e.said_at(&text, &at);
            (String::from(path), Some(at), said)
        })
        .collect();
    (errors_of(&db, files), expected)
}

/// A mark of a project: its file's path and text, and the range it marks there.
type Mark<'p> = (&'p str, String, Range<u32>);

/// The project `files`, and its marks in the order they open.
fn project<'p>(files: &[(&'p str, &str)]) -> (LarosDb, Vec<Mark<'p>>) {
    let mut db = LarosDb::default();
    let mut marks = Vec::new();
    for &(path, marked) in files {
        let (text, places) = unmark(marked);
        db.set_file(fp(path), text.as_str());
        for at in places {
            marks.push((path, text.clone(), at));
        }
    }
    (db, marks)
}

/// The errors of the project `files`, which `db` holds: each one about a name, and the others that people
/// see. They see [one for a line](shown_diagnostics), but what's tested here is which names are
/// found, and a line may look up several, or have another mistake beside them.
fn errors_of(db: &LarosDb, files: &[(&str, &str)]) -> Vec<Line> {
    errors_as(db, files, sentences)
}

/// [`errors_of`], each with what `says` gives for its message.
fn errors_as(
    db: &LarosDb,
    files: &[(&str, &str)],
    says: fn(&Message, &DbLocate<'_>) -> String,
) -> Vec<Line> {
    let mut found: Vec<Line> = Vec::new();
    for &(path, _) in files {
        // A file that's no Laros source, like a binding file, has no errors to ask for.
        let Some(file) = db.laros_file(&fp(path)) else {
            continue;
        };
        let (all, shown) = (
            diagnostics_in_project(db, file),
            shown_diagnostics(db, file),
        );
        let is_name_error = |d: &Diagnostic| {
            let is_of_the_file =
                matches!(d.code(), Code::F057 | Code::F058 | Code::F059 | Code::F060);
            !d.repeats && !is_of_the_file && !d.code().as_str().starts_with('S')
        };
        let names = all.iter().filter(|&d| is_name_error(d));
        let others = shown.iter().filter(|&d| !is_name_error(d));
        let mut of_file: Vec<Line> = names.chain(others).map(|d| line_of(db, d, says)).collect();
        // What order the stages report in is tested with the queries; here an error is known by
        // its place. An outer one comes before those inside it, as its mark does.
        let start = |at: &Option<Range<u32>>| at.as_ref().map(|at| at.start);
        let end = |at: &Option<Range<u32>>| at.as_ref().map(|at| at.end);
        of_file.sort_by(|(_, a, said_a), (_, b, said_b)| {
            (start(a), end(b), said_a).cmp(&(start(b), end(a), said_b))
        });
        found.extend(of_file);
    }
    found
}

/// Asserts that each name marked in the project `files` is reported there as declared nowhere, and
/// that the project has no other error.
///
/// Some names are never reported, whatever declares them: the standard library's, like `todo`, and
/// a capitalized value's, like `MAX_SIZE`, which may be a case and waits for its type. A test whose
/// program uses one can't tell whether its declaration counts, so it runs that program without the
/// declaration too, with this.
#[track_caller]
pub fn assert_undeclared(files: &[(&str, &str)]) {
    let (db, marks) = project(files);
    assert_ne!(marks.len(), 0, "a name to report");
    // What a name could have meant is told by the names beside it, so the fix isn't compared.
    let found: Vec<Line> = errors_of(&db, files)
        .into_iter()
        .map(|(path, at, said)| (path, at, first_line(&said)))
        .collect();
    let says = |message: Message| format!("{:?}: {}", message.code(), message.text(&NoSource));
    let expected: Vec<Line> = marks
        .into_iter()
        .enumerate()
        .map(|(n, (path, text, at))| {
            let marked = &text[at.start as usize..at.end as usize];
            // The error of a type that nothing declares is at its type arguments too.
            let end = marked.find(|c: char| !c.is_alphanumeric() && c != '_');
            let name = &marked[..end.unwrap_or(marked.len())];
            // A value's or a tag's, a type's, a dotted type's, and the same for a name or a type that
            // React or another language has, and for a word of Laros's own that's called.
            let mut as_each_kind = vec![
                says(F007::Unknown { name }.into()),
                says(F007::Function { name }.into()),
                says(F007::Component { name }.into()),
                says(F007::Tag { name }.into()),
                says(variable_to_make(name)),
                says(F034::Unknown { name }.into()),
                says(F034::NothingImported { name }.into()),
                says(F034::BehindWhere { name }.into()),
            ];
            let of_a_word = [
                words::Place::Element,
                words::Place::Name,
                words::Place::CalledName,
                words::Place::CalledWord,
                words::Place::Type,
            ];
            as_each_kind.extend(of_a_word.into_iter().filter_map(|place| {
                let row = of_row(name, place)?;
                Some(format!("{:?}: {}", row.code, row.message))
            }));
            let kind = as_each_kind
                .iter()
                .position(|said| found.get(n).is_some_and(|(.., found)| found == said));
            let said = as_each_kind[kind.unwrap_or(0)].clone();
            (String::from(path), Some(at), said)
        })
        .collect();
    assert_eq!(found, expected);
}

/// `F007`, for a `name` that a line gives a value to and nothing makes.
fn variable_to_make(name: &str) -> Message {
    let (r#type, value) = ("number", "0");
    F007::NewVariable {
        name,
        r#type,
        value,
    }
    .into()
}

/// Asserts that `written` has the errors `expected` in the `§` of the file `text`, and that the names
/// marked in `used`, which stands in its `¤`, are known by it alone: with `without` in its place each
/// of them is [declared nowhere](assert_undeclared).
#[track_caller]
pub fn assert_declares(
    (path, text): (&str, &str),
    (written, without): (&str, &str),
    used: &str,
    expected: &[Expected],
) {
    let file = |declaration: &str, used: &str| text.replace('§', declaration).replace('¤', used);
    let declared = file(written, &unmark(used).0);
    println!("{declared}");
    assert_errors(&[(path, &declared)], expected);
    assert_undeclared(&[(path, &file(without, used))]);
}

/// Asserts that the project `files`, where nothing declares `name`, has `times` errors, and that each
/// is about that name.
#[track_caller]
pub fn assert_reported(files: &[(&str, &str)], name: &str, times: usize) {
    let (db, _) = project(files);
    let found: Vec<String> = errors_of(&db, files)
        .iter()
        .map(|(.., said)| first_line(said))
        .collect();
    let names_it = |said: &String| {
        let mut words = said.split(|c: char| !c.is_alphanumeric() && c != '_');
        words.any(|word| word == name)
    };
    assert!(
        found.len() == times && found.iter().all(names_it),
        "{name}, {times} times in {files:?}: {found:?}"
    );
}

fn first_line(said: &str) -> String {
    said.lines().next().map(String::from).unwrap_or_default()
}

/// Asserts that no file of the project has an error.
#[track_caller]
pub fn assert_no_errors(files: &[(&str, &str)]) {
    assert_errors(files, &[]);
}

fn line_of(db: &LarosDb, d: &Diagnostic, says: fn(&Message, &DbLocate<'_>) -> String) -> Line {
    let locate = DbLocate::new(db);
    let bytes = |anchor: &Anchor| bytes_of(&locate, anchor);
    assert_eq!(d.chain.as_ref(), &[], "{:?} has a chain", d.code());
    let at = (!matches!(d.anchor, Anchor::File(_))).then(|| bytes(&d.anchor));
    let rename = d.edit.as_ref().and_then(|edit| match &edit.changes[..] {
        [Change::Rename { file, to }] => {
            assert_eq!(Some(file), d.anchor.file());
            Some(to.as_str())
        }
        _ => None,
    });
    let text_edit = d.edit.as_ref().filter(|_| rename.is_none());
    let rewrites = text_edit.map_or_else(Vec::new, |edit| {
        let file = d.anchor.file().expect("an error in a file");
        let source = db.source_file(file).expect("its file").text(db);
        // A name with the wrong letter gets the right one wherever it's used. Here, it's the one at the error.
        let is_told = |change: &&Change| {
            d.code() != Code::S106 || matches!(change, Change::Text { at, .. } if *at == d.anchor)
        };
        let changes: Vec<Change> = edit.changes.iter().filter(is_told).cloned().collect();
        as_replacements(&source, &changes, |changed| {
            assert_eq!(changed.file(), Some(file));
            bytes(changed)
        })
    });
    let file = d.anchor.file().expect("an error in a file");
    let words = with_rewrites(says(&d.message, &locate), &rewrites, at.as_ref());
    let words = with_rename(words, rename);
    let words = with_safety(words, d.edit.as_ref().is_some_and(|edit| !edit.safe));
    (file.to_string(), at, words)
}

/// What `message` says, with its code.
fn sentences(message: &Message, locate: &DbLocate<'_>) -> String {
    in_full(message.code(), &message.text(locate), &message.help(locate))
}

/// An error's code and its sentences.
fn in_full(code: Code, message: &str, fix: &str) -> String {
    format!("{code:?}: {message}\n{fix}")
}

/// `marked` without its marks, and the range each of them marks, in the order they open.
fn unmark(marked: &str) -> (String, Vec<Range<u32>>) {
    let mut text = String::new();
    let mut places: Vec<Range<u32>> = Vec::new();
    let mut open: Vec<usize> = Vec::new();
    for c in marked.chars() {
        let here = u32::try_from(text.len()).expect("a short text");
        match c {
            '«' => {
                open.push(places.len());
                places.push(here..here);
            }
            '»' => places[open.pop().expect("a mark to close")].end = here,
            _ => text.push(c),
        }
    }
    assert!(open.is_empty(), "a mark isn't closed: {marked}");
    (text, places)
}

fn fp(path: &str) -> FilePath {
    FilePath::new(path).expect("valid test path")
}
