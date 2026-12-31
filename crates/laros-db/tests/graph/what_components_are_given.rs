//! What a component gets for each of its props: "Each use says twice what it gives as the prop: its `key`, for a part that
//! shows the prop, and its `cut`, by the four steps above, for a handler" (Compiler → 14. Keys and the route graph → What
//! the cut adds to a part's key). A line `gives 1.0` is what the part 1 gives for the first prop.

use crate::keys_of_parts::check;

/// "One for each parameter, in the order of the declaration, an empty one where nothing is given."
#[test]
fn each_prop_has_what_its_value_depends_on_in_the_order_of_the_declaration() {
    check(
        "\
record Tea { string name }
component It(Tea tea, string word) {
  <Shown note=@{word.toUpperCase()} size=@{3} text=@{tea.name} />
}
component Shown(string text, number size, string more = \"\", string note = \"\") {
  <p>@{text}@{size}@{more}@{note}</p>
}
",
        &[
            "key 0 Body It none",
            "key 1 Use Shown#0 none",
            "gives 1.0 Bound(0 tea) as Param(0).name (to a handler: Cut(0 tea))",
            "gives 1.1 none as 3",
            "gives 1.3 Bound(1 word)",
        ],
    );
}

/// "Join the formula of every value left into the part's formula, each half into its own": the answer of a read is data.
#[test]
fn a_part_and_a_handler_get_the_same_of_an_answer() {
    check(
        "\
component It(string tea) {
  derived Async<number> stock = stockOf(tea)
  match (stock) {
    Pending | Failed => nothing
    Done(count)      => <Count count=@{count} />
  }
}
component Count(number count) { <p>@{count}</p> }
",
        &[
            "read 0 stockOf Data(Stocks, []); via_arg Bound(0 tea)",
            "key 0 Body It none",
            "key 1 Part match stock#0 (a read) Read(0 stockOf); via_arg Bound(0 tea)",
            "key 2 Use Count#0 none",
            "gives 2.0 Read(0 stockOf); via_arg Bound(0 tea)",
        ],
    );
}

/// "A function that's passed, as in `on:sent=@{() => add(p.id)}`, has as its `cut` what its code reads from around it."
#[test]
fn a_function_that_is_given_depends_on_what_it_reads_from_around_it() {
    check(
        "\
component It(string id) {
  <Form on:sent=@{() => log.info(\"Sent\", id: id)} />
  <Form on:sent=@{() => log.info(\"Sent\")} />
}
component Form(void sent()) { <button on:click=@{sent}>Send</button> }
",
        &[
            "key 0 Body It none",
            "key 1 Use Form#0 none",
            "gives 1.0 Bound(0 id) (to a handler: Cut(0 id))",
            "key 2 Use Form#1 none",
        ],
    );
}

/// "A component of the library has no parts. So what it gets counts for the part that shows it."
#[test]
fn what_a_component_of_the_library_gets_counts_for_its_own_tag() {
    check(
        "\
component It(string text) {
  <Markdown text=@{text} />
}
",
        &["key 0 Body It none", "key 1 Use Markdown#0 Bound(0 text)"],
    );
}
/// "A prop that's passed on is a `Cut` of the prop above it", and by its name it's that prop: "The caller's parameter `j`" is
/// `Param(j)` (13. The fact engine → The carry rule: a summary across a call, step 2).
#[test]
fn a_function_that_a_component_only_passes_on_is_its_own_prop() {
    check(
        "\
component It(string id, void sent()) { <Form on:sent=@{sent} /> }
component Form(void sent()) { <button on:click=@{sent}>Send</button> }
",
        &[
            "key 0 Body It none",
            "key 1 Use Form#0 none",
            "gives 1.0 Bound(1 sent) as Param(1) (to a handler: Cut(1 sent))",
        ],
    );
}

/// "Leave out every value the browser makes … a live value (a read's `Async`, …)".
#[test]
fn a_button_does_not_depend_on_a_live_value_whose_status_its_handler_reads() {
    check(
        "\
component It() {
  Async<List<string>> teas = listTeas()
  <button on:click=@{() => log.info(\"Teas\", here: teas is Done)}>Say it</button>
}
",
        &[
            "read 0 listTeas Data(Teas, [])",
            "key 0 Body It none",
            "key 1 Part button#0 none +Handler",
        ],
    );
}
