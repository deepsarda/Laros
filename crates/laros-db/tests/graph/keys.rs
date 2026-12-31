//! How what a value depends on reaches the values made from it, and the markup that shows them (Compiler → 13. The fact
//! engine → Key, "How each link moves a key").

use laros_db::LarosDb;

use crate::apps::errors_of;
use crate::printers::{keys_of, summary_of};
use crate::routes::project;

/// Two reads of a server, each of data of its own, and one that a function of the server only looks at.
const SERVER: [(&str, &str); 3] = [
    (
        "db/teas.lr",
        "tag Teas\n@reads(Teas) function List<string> all() { return [] }\n",
    ),
    (
        "db/cakes.lr",
        "tag Cakes\n@reads(Cakes) function List<string> all() { return [] }\n",
    ),
    (
        "shop/shop.server.lr",
        "\
@public expose function List<string> listTeas() { return db.teas.all()? }
@public expose function List<string> cakesFor(string tea) { return if (tea == \"\") [] else db.cakes.all()? }
@public expose function string greeting() {
  List<string> teas = db.teas.all()?
  if (teas.length > 3) { return \"Come in\" }
  return \"Closed\"
}
",
    ),
];

fn shop(shown: &str) -> LarosDb {
    let text =
        format!("import {{ cakesFor, greeting, listTeas }} from \"~/shop/shop.server\"\n{shown}");
    let db = project(&[&SERVER[..], &[("ui/it.component.lr", &text)]].concat());
    assert_eq!(errors_of(&db), [""; 0], "{text}");
    db
}

#[track_caller]
fn check(db: &LarosDb, name: &str, wanted: &str) {
    let single = |text: &str| -> Vec<String> {
        let words = text
            .lines()
            .map(|line| line.split_whitespace().collect::<Vec<_>>());
        words.map(|words| words.join(" ")).collect()
    };
    assert_eq!(single(&keys_of(db, name, wanted)), single(wanted));
}

/// The row of the key in the summary of `name`.
fn key_of(db: &LarosDb, name: &str) -> String {
    let summary = summary_of(db, name);
    let mut rows = summary.lines().map(str::trim);
    let key = rows.find_map(|row| row.strip_prefix("key "));
    key.expect("the row of the key").trim().to_owned()
}

/// "`Uses`: both parts of the key of what it uses, as they are", and "`Argument`: the whole key of the argument … into its
/// through-argument part".
#[test]
fn a_value_has_the_key_of_what_it_is_made_from_and_a_read_that_of_its_argument_apart() {
    let db = shop(
        "\
component It() {
  derived Async<List<string>> teas = listTeas()
  derived string first = match (teas) {
    Pending | Failed => \"\"
    Done(names)      => names.join(\" \")
  }
  derived Async<List<string>> cakes = cakesFor(first)
  derived number all = match (cakes) {
    Pending | Failed => 0
    Done(names)      => names.length
  }
  <h1>@{first}</h1>
  <h2>@{all}</h2>
  <h3>@{first} and @{all}</h3>
}
",
    );
    let wanted = "\
listTeas()       direct Data(Teas, [])
teas             direct Data(Teas, [])
first            direct Data(Teas, [])
cakesFor(first)  direct Data(Cakes, []); via_arg Data(Teas, [])
cakes            direct Data(Cakes, []); via_arg Data(Teas, [])
all              direct Data(Cakes, []); via_arg Data(Teas, [])
<h1>             direct Data(Teas, [])
<h2>             direct Data(Cakes, []); via_arg Data(Teas, [])
<h3>             direct Data(Cakes, []), Data(Teas, []); via_arg Data(Teas, [])";
    check(&db, "It", wanted);
}

/// "`Control`: nothing." What an `if` or a handler does with a value is no part of what stands inside.
#[test]
fn what_only_decides_about_markup_or_waits_for_a_click_is_not_in_its_key() {
    let db = shop(
        "\
component It(string word) {
  derived Async<List<string>> teas = listTeas()
  derived boolean isEmpty = match (teas) {
    Pending | Failed => true
    Done(names)      => names.length == 0
  }
  <h1>@{word}</h1>
  if (isEmpty) { <b>@{word}</b> }
  function void say() { log.info(\"Empty\", isEmpty: isEmpty) }
  <button on:click=@{say}>Say it</button>
}
",
    );
    let wanted = "\
isEmpty       direct Data(Teas, [])
<h1>          direct none
if (isEmpty) { <b>@{word}</b> }  direct Data(Teas, [])
<b>           direct none
<button on:click=@{say}>      direct none";
    check(&db, "It", wanted);
}

/// "Each argument's key reaches the call node by its `Uses` link, used or not", and what a function reads from around it
/// comes along, also through another one.
#[test]
fn a_call_has_the_key_of_its_arguments_and_of_what_the_function_reads_around_it() {
    let db = shop(
        "\
component It(string word) {
  derived Async<List<string>> teas = listTeas()
  derived string first = match (teas) {
    Pending | Failed => \"\"
    Done(names)      => names.join(\" \")
  }
  function string loud(string text) { return \"Tea!\" }
  function string named(string text) { return \"@{text} @{first}\" }
  function string twice(string text) { return \"@{named(text)}!\" }
  <h1>@{loud(word)}</h1>
  <h2>@{loud(first)}</h2>
  <h3>@{named(word)}</h3>
  <h4>@{twice(word)}</h4>
}
",
    );
    let wanted = "\
<h1>  direct none
<h2>  direct Data(Teas, [])
<h3>  direct Data(Teas, [])
<h4>  direct Data(Teas, [])";
    check(&db, "It", wanted);
}

/// "Taking every node's inputs, not only those that reach the result, is what keeps a key from coming out coarser than it
/// should: data read only to choose a branch still keys the result."
#[test]
fn a_summary_has_the_data_that_only_chooses_a_branch() {
    let db = shop("component It() { <p>Tea</p> }\n");
    assert_eq!(key_of(&db, "greeting"), "Data(Teas, [])");
    assert_eq!(key_of(&db, "cakesFor"), "Data(Cakes, [])");
}

/// "`Uses` from each prop's argument to the `Call`, and from `key=` to the `Part`: a prop belongs to the parts of the
/// component that read it, never to the use as a whole" (The body graph, as data). What the component reads itself comes to
/// whoever shows it.
#[test]
fn the_part_of_a_component_has_the_key_of_its_key_and_not_that_of_its_props() {
    let db = shop(
        "\
component Teas() {
  derived Async<List<string>> teas = listTeas()
  derived string first = match (teas) {
    Pending | Failed => \"\"
    Done(names)      => names.join(\" \")
  }
  <Shown text=@{first} />
  <Shown key=@{first} text=\"Tea\" />
}
component Shown(string text) { <p>@{text}</p> }
component Around() { <main><Teas /></main> }
",
    );
    let wanted = "\
<Shown text=@{first} />   direct none
<Shown key=@{first} … />  direct Data(Teas, [])";
    check(&db, "Teas", wanted);
    check(&db, "Around", "<Teas />  direct none");
    assert_eq!(key_of(&db, "Around"), "Data(Teas, [])");
    assert_eq!(key_of(&db, "Shown"), "none");
}
