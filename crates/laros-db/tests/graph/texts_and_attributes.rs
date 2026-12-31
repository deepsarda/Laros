//! What each text and each attribute of an element depends on by itself. In `<p>Width: @{width}px</p>`, "one page passes a
//! number that a server has, and another the width of the window", and only the route knows it, so the skeleton keeps "the
//! key formula of each text and each attribute of an element by itself, as the element's `takers`" (Compiler → 14. Keys and
//! the route graph → What a skeleton holds). A line `shows 1.text#0` is one that depends on less than the whole part 1.

use crate::keys_of_parts::check;

/// "Text: of an element, by its number among the texts that show a value."
#[test]
fn each_text_depends_on_what_it_shows_and_the_element_on_all_of_it() {
    check(
        "\
component It(number width, string label = \"Width\") {
  <p class=\"size\">@{label}: @{width}px</p>
}
",
        &[
            "key 0 Body It none",
            "key 1 Part p#0 Bound(0 width), Bound(1 label)",
            "shows 1.text#0 Bound(1 label)",
            "shows 1.text#1 Bound(0 width)",
        ],
    );
}

/// "Attr: of an element, by its place in the tag, not for an `on:`." What the handler reads counts for the element alone.
#[test]
fn an_attribute_is_known_by_its_place_in_the_tag_and_a_handler_only_counts_for_the_element() {
    check(
        "\
component It(string tea, string word, boolean busy, string label) {
  <button id=\"go\" title=@{word} on:click=@{() => log.info(\"Go\", tea: tea)} class:busy=@{busy}>@{label}</button>
}
",
        &[
            "key 0 Body It none",
            "key 1 Part button#0 Bound(1 word), Bound(2 busy), Bound(3 label), Cut(0 tea) +Handler",
            "shows 1.attr#1 Bound(1 word)",
            "shows 1.attr#3 Bound(2 busy)",
            "shows 1.text#0 Bound(3 label)",
        ],
    );
}

/// The answer brings what it was asked with, in its own half, and the title beside it has none of the two.
#[test]
fn a_text_that_shows_an_answer_depends_on_the_read_and_the_title_beside_it_does_not() {
    check(
        "\
component It(string tea, string word) {
  derived Async<number> stock = stockOf(tea)
  match (stock) {
    Pending | Failed => nothing
    Done(count)      => <p title=\"All of @{word}\">@{count} left</p>
  }
}
",
        &[
            "read 0 stockOf Data(Stocks, []); via_arg Bound(0 tea)",
            "key 0 Body It none",
            "key 1 Part match stock#0 (a read) Read(0 stockOf); via_arg Bound(0 tea)",
            "key 2 Part p#0 Read(0 stockOf), Bound(1 word); via_arg Bound(0 tea)",
            "shows 2.attr#0 Bound(1 word)",
            "shows 2.text#0 Read(0 stockOf); via_arg Bound(0 tea)",
        ],
    );
}

/// The texts of an element inside are that element's own. A text that always shows the same counts too, so the one behind
/// it is the second.
#[test]
fn a_text_belongs_to_the_nearest_element_and_what_never_changes_depends_on_nothing() {
    check(
        "\
component It(string tea, string word) {
  <div title=@{tea}><b>@{word}</b></div>
  <p title=@{tea}>@{3} of @{word}</p>
  <i>@{word} and @{word}</i>
}
",
        &[
            "key 0 Body It none",
            "key 1 Part div#0 Bound(0 tea)",
            "key 2 Part b#0 Bound(1 word)",
            "key 3 Part p#0 Bound(0 tea), Bound(1 word)",
            "shows 3.attr#0 Bound(0 tea)",
            "shows 3.text#1 Bound(1 word)",
            "key 4 Part i#0 Bound(1 word)",
        ],
    );
}
