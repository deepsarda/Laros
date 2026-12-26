//! "What stands after it is still read, so it adds none" (Language specification → Declarations →
//! Components, pages and layouts, rule 8, on a `return` in the body of a component, a page or a
//! layout): the names in the markup are looked up as ever, and the body with the advice followed has
//! no error.

use laros_diagnostics::{
    Arg, NoteId,
    messages::{S180, S184},
};

use crate::advice_put_into_the_program::{Advised, assert_advice_works};
use crate::{Expected, assert_errors, error, unknown, unknown_or_text};

const COMPONENT: &str = "components/a.component.lr";
const SERVER: &str = "lib/a.server.lr";

fn no_return(whose: impl Into<Arg>) -> Expected {
    error(S180 {
        whose,
        fix: NoteId::RemoveIt.with(["return"]),
    })
    .rewritten_as("")
}

#[test]
fn the_names_in_a_returned_markup_are_looked_up() {
    for (whose, path, file) in [
        (
            Arg::from(NoteId::AComponent),
            COMPONENT,
            "component A(string s) {\n  number n = 1\n  «return» <p title=@{s}>@{n} @{«wrong1»}</p>\n}\n",
        ),
        (
            Arg::from(NoteId::AComponent),
            COMPONENT,
            "component A(boolean b) {\n  if (b) {\n    string s = \"a\"\n    «return» (\n      <p>@{s} @{«wrong1»}</p>\n    );\n  }\n}\n",
        ),
        (
            Arg::from(NoteId::APage),
            "routes/page.lr",
            "page Home() {\n  number n = 1\n  «return» <p>@{n} @{«wrong1»}</p>\n}\n",
        ),
        (
            Arg::from(NoteId::ALayout),
            "routes/layout.lr",
            "layout Frame(Markup children) { «return» <main>@{children} @{«wrong1»}</main> }\n",
        ),
    ] {
        println!("{file}");
        assert_errors(
            &[(path, file)],
            &[no_return(whose), unknown("wrong1", None)],
        );
    }
}

/// A `return` in a `while`, in a block that something takes the value of, and in an `after response`
/// block has an error of its own, and the names after it are looked up all the same.
#[test]
fn the_names_after_a_return_in_a_block_of_code_are_looked_up() {
    let in_a_body = |fix: Arg| {
        error(S180 {
            whose: NoteId::AComponent,
            fix,
        })
    };
    let after_response = |fix: Arg| error(S184 { fix });
    for (path, file, expected) in [
        (
            COMPONENT,
            "component A(boolean b) {\n  while (b) {\n    string s = \"a\"\n    «return» log.info(s, «wrong1»)\n  }\n}\n",
            in_a_body(NoteId::LeaveTheLoop.with(["break"])),
        ),
        (
            COMPONENT,
            "component A(boolean b) {\n  string s = if (b) { «return» «wrong1» } else { \"c\" }\n  <p>@{s}</p>\n}\n",
            in_a_body(NoteId::RemoveIt.with(["return"])).rewritten_as(""),
        ),
        (
            COMPONENT,
            "component A(string s) {\n  <p>@{match (s) { \"a\" => { «return» «wrong1» }; _ => s }}</p>\n}\n",
            in_a_body(NoteId::RemoveIt.with(["return"])).rewritten_as(""),
        ),
        (
            COMPONENT,
            "component A(boolean b, boolean c) {\n  string s = if (b) {\n    if (c) { «return» «wrong1» } else { \"c\" }\n  } else { \"d\" }\n  <p>@{s}</p>\n}\n",
            in_a_body(NoteId::RemoveIt.with(["return"])).rewritten_as(""),
        ),
        (
            COMPONENT,
            "component A(boolean b) {\n  string s = if (b) «return» «wrong1» else \"c\"\n  <p>@{s}</p>\n}\n",
            in_a_body(NoteId::RemoveIt.with(["return"])).rewritten_as(""),
        ),
        (
            COMPONENT,
            "component A(string s) {\n  <p>@{match (s) { \"a\" => «return» «wrong1»; _ => s }}</p>\n}\n",
            in_a_body(NoteId::RemoveIt.with(["return"])).rewritten_as(""),
        ),
        (
            SERVER,
            "function void save(string a) {\n  after response { «return» log.info(a, «wrong1») }\n}\n",
            after_response(NoteId::RemoveIt.with(["return"])),
        ),
        (
            SERVER,
            "function void save(boolean b) {\n  after response {\n    while (b) { «return» log.info(«wrong1») }\n  }\n}\n",
            after_response(NoteId::LeaveTheLoop.with(["break"])),
        ),
        (
            SERVER,
            "function void save(List<string> l) {\n  after response {\n    for (string s of l) { «return» log.info(s, «wrong1») }\n  }\n}\n",
            after_response(NoteId::LeaveTheLoop.with(["break"])),
        ),
    ] {
        println!("{file}");
        // What's given to a function, or stands in an `if` without braces, may be a text without its quotes.
        let may_be_a_text = ["log.info(", "if (b) «return»"];
        let of_the_name = if may_be_a_text.iter().any(|it| file.contains(it)) {
            unknown_or_text("wrong1")
        } else {
            unknown("wrong1", None)
        };
        assert_errors(&[(path, file)], &[expected, of_the_name]);
    }
}

#[test]
fn what_the_error_of_a_return_in_a_block_of_code_says_to_write_works() {
    let in_a_body = (
        COMPONENT,
        "component A(boolean b, boolean c) {\n  §\n}\ncomponent B() { <A b=@{true} c=@{true} /> }\n",
    );
    let after_response = (
        SERVER,
        concat!(
            "function void mail(string a) { log.info(a) }\n",
            "function void save(string a, boolean b, List<string> l) {\n",
            "  after response {\n    §\n  }\n",
            "}\n",
        ),
    );
    let row = |place, written, advice, followed| Advised {
        place,
        written,
        advice,
        followed,
    };
    assert_advice_works(&[
        row(
            in_a_body,
            "while (b) {\n    if (c) { return }\n    log.info(b)\n  }",
            "break",
            "while (b) {\n    if (c) { break }\n    log.info(b)\n  }",
        ),
        row(
            in_a_body,
            "while (b) {\n    if (c) return null\n    log.info(b)\n  }",
            "{ break }",
            "while (b) {\n    if (c) { break }\n    log.info(b)\n  }",
        ),
        row(
            in_a_body,
            "while (b) { return <p>@{c}</p> }",
            "if (…) { <p>…</p> }",
            "while (b) { break }\n  if (c) { <p>@{c}</p> }",
        ),
        row(
            in_a_body,
            "string s = if (b) { return \"x\" } else { \"y\" }\n  <p>@{s}@{c}</p>",
            "return",
            "string s = if (b) { \"x\" } else { \"y\" }\n  <p>@{s}@{c}</p>",
        ),
        row(
            in_a_body,
            "string s = if (b) {\n    if (c) { return \"x\" }\n    \"y\"\n  } else { \"z\" }\n  <p>@{s}</p>",
            "if (…) { … } else { … }",
            "string s = if (b) {\n    if (c) { \"x\" } else { \"y\" }\n  } else { \"z\" }\n  <p>@{s}</p>",
        ),
        row(
            in_a_body,
            "string s = if (b) {\n    if (c) { return \"x\" } else { \"y\" }\n  } else { \"z\" }\n  <p>@{s}</p>",
            "return",
            "string s = if (b) {\n    if (c) { \"x\" } else { \"y\" }\n  } else { \"z\" }\n  <p>@{s}</p>",
        ),
        row(
            in_a_body,
            "string s = if (b) return \"x\" else \"y\"\n  <p>@{s}@{c}</p>",
            "return",
            "string s = if (b) \"x\" else \"y\"\n  <p>@{s}@{c}</p>",
        ),
        row(
            after_response,
            "mail(a)\n    if (b) { return }",
            "return",
            "mail(a)",
        ),
        row(
            after_response,
            "while (b) {\n      mail(a)\n      return\n    }",
            "break",
            "while (b) {\n      mail(a)\n      break\n    }",
        ),
        row(
            after_response,
            "for (string s of l) {\n      if (s == \"\") { return }\n      mail(s)\n    }",
            "break",
            "for (string s of l) {\n      if (s == \"\") { break }\n      mail(s)\n    }",
        ),
        row(
            after_response,
            "if (b) {\n      mail(\"b\")\n      return\n    }\n    mail(a)",
            "return",
            "if (b) {\n      mail(\"b\")\n    } else {\n      mail(a)\n    }",
        ),
    ]);
}

#[test]
fn what_the_error_of_a_return_in_a_body_of_markup_says_to_write_works() {
    let place = (
        COMPONENT,
        "component A(string s, boolean open) {\n  §\n}\ncomponent B() { <A s=\"a\" open=@{true} /> }\n",
    );
    let row = |written, advice, followed| Advised {
        place,
        written,
        advice,
        followed,
    };
    let around = "if (…) { <p>…</p> }";
    assert_advice_works(&[
        row("return <p>@{s}@{open}</p>", "return", "<p>@{s}@{open}</p>"),
        row(
            "return (\n    <p>@{s}@{open}</p>\n  );",
            "return",
            "(\n    <p>@{s}@{open}</p>\n  );",
        ),
        row(
            "if (open) { return <p>@{s}</p> }\n  <b>@{s}</b>",
            "return",
            "if (open) { <p>@{s}</p> } else {\n    <b>@{s}</b>\n  }",
        ),
        row(
            "if (open) return <p>@{s}</p>",
            "{ <p>…</p> }",
            "if (open) { <p>@{s}</p> }",
        ),
        row(
            "if (!open) { return null }\n  <p>@{s}</p>",
            around,
            "if (open) { <p>@{s}</p> }",
        ),
        row(
            "if (!open) {\n    return null;\n  }\n  <p>@{s}</p>",
            around,
            "if (open) {\n    <p>@{s}</p>\n  }",
        ),
    ]);
}
