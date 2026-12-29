//! Config files as they are while somebody types them: each setting and each block of
//! [`super::each_setting`], and variables, broken off after every token.

use std::collections::BTreeSet;

use laros_db::{DbLocate, LarosDb, front_end_diagnostics};
use laros_diagnostics::{Diagnostic, Locate};
use laros_syntax::parse_file;

use super::values::rows;
use super::{BESIDE, assert_files};
use crate::{fp, project};

const PATH: &str = "app.config.lr";

/// Variables with everything that can stand beside one.
const VARIABLES: [&str; 5] = [
    "env { @masked string stripeKey; public Url siteUrl = \"https://a.example\" }",
    "env { number? retries = null; LogLevel level = Info }",
    "db { @masked string stripeKey }",
    "@masked string stripeKey",
    "public string siteUrl = \"/\"",
];

/// Every text that a config with `setting` is while it's typed: broken off, and with the open brackets
/// closed behind it, as an editor does that.
fn while_typed(setting: &str) -> Vec<String> {
    let mut texts = Vec::new();
    // Where the block's own `{` is missing, the setting's first tokens tell all there is to tell.
    for (start, most) in [("config {\n  ", usize::MAX), ("config\n  ", 6)] {
        let whole = format!("{start}{setting}");
        let root = parse_file(&fp(PATH), &whole).syntax();
        let mut open = Vec::new();
        let tokens = root
            .descendants_with_tokens()
            .filter_map(|element| element.as_token().cloned())
            .filter(|token| !token.kind().is_trivia());
        for token in tokens.take(most) {
            match token.text() {
                "{" => open.push('}'),
                "[" => open.push(']'),
                "(" => open.push(')'),
                "}" | "]" | ")" => drop(open.pop()),
                _ => {}
            }
            let typed = &whole[..usize::from(token.text_range().end())];
            let closed: String = open.iter().rev().collect();
            texts.extend([
                typed.to_owned(),
                format!("{typed}\n{closed}\n"),
                format!("{typed}; {closed}\n"),
            ]);
        }
    }
    texts
}

/// What's wrong with the errors of the config file `text`, if anything: each has its place, and the places
/// of what it quotes, inside the file, and says something of something.
fn wrong_errors(text: &str) -> Option<String> {
    let mut files = BESIDE.to_vec();
    files.push((PATH, text));
    let (db, _) = project(&files);
    let file = db.laros_file(&fp(PATH)).expect("a config file");
    let wrong = front_end_diagnostics(&db, file)
        .iter()
        .find_map(|error| wrong_error(&db, text, error))?;
    Some(format!("{text:?}: {wrong}"))
}

fn wrong_error(db: &LarosDb, text: &str, error: &Diagnostic) -> Option<String> {
    let locate = DbLocate::new(db);
    let code = error.code();
    for anchor in error.clone().anchors_mut() {
        let range = locate.range(anchor);
        if range.is_none_or(|range| usize::from(range.end()) > text.len()) {
            return Some(format!("{code:?} at {anchor:?}, which is {range:?}"));
        }
    }
    let said = [error.message.text(&locate), error.message.help(&locate)];
    let is_empty = |words: &String| words.trim().is_empty() || words.contains("``");
    said.iter()
        .any(is_empty)
        .then(|| format!("{code:?} says {said:?}"))
}

#[test]
fn each_error_of_a_config_broken_off_after_any_token_has_its_place_and_its_words() {
    let settings = rows().flat_map(|row| [row.with_a_right_value(), row.example().to_owned()]);
    let settings = settings.chain(VARIABLES.map(str::to_owned));
    let texts: BTreeSet<String> = settings.flat_map(|setting| while_typed(&setting)).collect();
    assert!(texts.len() > 1000, "only {} texts", texts.len());
    let wrong: Vec<String> = texts.iter().filter_map(|text| wrong_errors(text)).collect();
    assert!(
        wrong.is_empty(),
        "{} of {} texts:\n{}",
        wrong.len(),
        texts.len(),
        wrong.join("\n")
    );
}

/// What's missing next is told once, right behind what's typed. Each bracket that's open stands on a line
/// of its own, as a line shows one error.
#[test]
fn what_is_typed_so_far_is_told_what_it_lacks() {
    assert_files(
        r##"
== `config` alone
config«»
! S020.bracket  missing: {, place: after `config`

== a block's name
config «{»
  push«»
! S021.bracket  close: }, open: {
! S020.colon  place: after `push`

== a block's name, with no `{` before it
config«»
  push«»
! S020.bracket  missing: {, place: after `config`
! S020.colon  place: after `push`

== a block that is open
config «{»
  «push» «{»
! S021.bracket  close: }, open: {
! G007  example: push { contact: "mailto:ops@shop.example", publicKey: env.pushPublicKey, privateKey: env.pushPrivateKey }, missing: `contact`, `publicKey` and `privateKey`, name: push
! S021.bracket  close: }, open: {

== a setting with no value
config «{»
  target:«»
! S021.bracket  close: }, open: {
! S065.value  sign: :, what: value

== a setting with no value, on the line of the open bracket
config «{» target:
! S021.bracket  close: }, open: {

== a call that is open
config «{»
  target: Vercel«(»
    plan:«»
! S021.bracket  close: }, open: {
! S021.bracket  close: ), open: (
! S065.value  sign: :, what: value

== an attribute in `env`
config «{»
  env «{»
    @masked«»
! S021.bracket  close: }, open: {
! S021.brace
! S065.value  sign: masked, what: type

== a type in `env`
config «{»
  env «{»
    public string«»
! S021.bracket  close: }, open: {
! S021.brace
! S020.name-after-a-type  kind: variable

== an `@` alone, with every bracket closed
config { env { @«»; } }
! S065.value  sign: @, what: name
"##,
    );
}

/// Where a variable or a field has no name yet, nothing is said of the setting it would be.
#[test]
fn a_name_that_is_missing_is_the_one_mistake_of_its_line() {
    assert_files(
        r##"
== a variable outside `env`, above one that has its name
config {
  db {
    @masked string«»
    string «url»
  }
}
! S020.name-after-a-type  kind: variable
! G002.variable  name: url

== a field
config { contentPolicy { clips: Allow { «:» 1 } } }
! S020.name-in-front-of-a-colon
"##,
    );
}

/// An argument that an error lost has the parser's error alone, and a wrong name behind it still has its own.
#[test]
fn an_argument_that_was_lost_is_the_one_mistake_of_its_setting() {
    assert_files(
        r##"
== the one argument
config { storage: Redis(«...»shared) }
! call: ...

== the first of two
config { storage: Memory(«...»shared, limit: 128MB) }
! call: ...

== the last of two
config { storage: Memory(limit: 128MB, «...»shared) }
! call: ...

== of a value that takes none
config { coordination: Memory(«...»shared) }
! call: ...

== above a name that isn't one of its settings
config {
  storage: Memory(
    «...»shared,
    «limits»: 128MB
  )
}
! call: ...
! G001.near  block: Memory, name: limits, near: limit [writes limit]

== above the one that it needs
config {
  storage: Redis(
    «...»shared,
    env.redisUrl
  )
  env { @masked string redisUrl }
}
! call: ...

== the field of a record
config { destinations { rates: Destination { «...»shared, url: "https://rates.example" } } }
! record: ...
"##,
    );
}
