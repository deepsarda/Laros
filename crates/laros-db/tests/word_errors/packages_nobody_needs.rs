//! An import of a package that Laros replaces, like `react` or `next/link` (the rows of the table for an
//! import's path; `programs/words/imports.txt` and `programs/mistakes/react_next_and_svelte.txt`): it's
//! one error at the path, whatever form the import has, and the names it brings in have none. An import
//! of any other package is correct (Language specification → Modules → Imports, rule 4).
//!
//! What's expected is what people see, one error for a line.

use std::ops::Range;

use laros_diagnostics::words::{Place, row};

use super::{File, Fixed, Found, Wrong, assert_all, unmarked, without_fix};

const COMPONENT: &str = "ui/a.component.lr";
const PAGE: &str = "routes/page.lr";

/// The error of the row for `word` at `place`, with no quick fix.
fn error_of(word: &str, place: Place, mark: Range<usize>) -> Found {
    let row = row(word, place).unwrap_or_else(|| panic!("no row for {word} at {place:?}"));
    without_fix(row, word, mark)
}

/// Checks an `import` with its path in `«…»`, above the `rest` of a file. `is_taken_out`: whether the
/// quick fix takes the import out, and nothing else: the line that it empties is `laros fmt`'s.
#[track_caller]
fn check_import(wrong: &mut Wrong, path: &str, import: &str, rest: &str, is_taken_out: bool) {
    let below = format!("\n\n{rest}");
    let (text, marks) = unmarked(&format!("{import}{below}"));
    let [mark] = &marks[..] else {
        panic!("one mark is wanted: {import}");
    };
    if is_taken_out {
        wrong.check_shown((path, &below), &[]);
    }
    let fixed = is_taken_out.then_some(Fixed {
        text: below,
        safe: true,
    });
    let package = text[mark.clone()].trim_matches('"');
    let error = error_of(package, Place::Package, mark.clone());
    wrong.check_shown((path, &text), &[Found { fixed, ..error }]);
}

/// Each path of the table, with the names that people import from it and what they do with them.
#[test]
fn an_import_of_each_package_that_nobody_needs_is_one_error() {
    const TEXT: &str = "component Hello() {\n  <p>Hello</p>\n}\n";
    const IMAGE: &str = "component Photo() {\n  <Image src=\"/cat.png\" alt=\"A cat\" />\n}\n";
    const LINK: &str = "component Menu() {\n  <Link href=\"/blog\">Blog</Link>\n}\n";
    const HEAD: &str = "page Home() {\n  <Head><title>Home</title></Head>\n  <h1>Hello</h1>\n}\n";

    assert_all(|wrong| {
        for (path, import, rest, is_taken_out) in [
            (COMPONENT, "import React from «\"react\"»", TEXT, true),
            (
                COMPONENT,
                "import { createPortal } from «\"react-dom\"»",
                TEXT,
                true,
            ),
            (COMPONENT, "import { Metadata } from «\"next\"»", TEXT, true),
            (
                COMPONENT,
                "import { onMount } from «\"svelte\"»",
                TEXT,
                true,
            ),
            (COMPONENT, "import { ref } from «\"vue\"»", TEXT, true),
            // What's below one of them has its advice too.
            (
                COMPONENT,
                "import { useRouter } from «\"next/navigation\"»",
                TEXT,
                true,
            ),
            (
                COMPONENT,
                "import { revalidatePath } from «\"next/cache\"»",
                TEXT,
                true,
            ),
            (
                COMPONENT,
                "import { Inter } from «\"next/font/google\"»",
                TEXT,
                true,
            ),
            (
                COMPONENT,
                "import { writable } from «\"svelte/store\"»",
                TEXT,
                true,
            ),
            (
                COMPONENT,
                "import { createRoot } from «\"react-dom/client\"»",
                TEXT,
                true,
            ),
            // By themselves, a name that Laros uses and a `type` are errors of an import.
            (
                COMPONENT,
                "import { notFound, redirect } from «\"next/navigation\"»",
                TEXT,
                true,
            ),
            (
                COMPONENT,
                "import type { Metadata } from «\"next\"»",
                TEXT,
                true,
            ),
            // Laros has an `<Image>` too, so the tag stays as it is.
            (COMPONENT, "import Image from «\"next/image\"»", IMAGE, true),
            // Without the import, the tag would still be wrong.
            (COMPONENT, "import Link from «\"next/link\"»", LINK, false),
            (PAGE, "import Head from «\"next/head\"»", HEAD, false),
        ] {
            check_import(wrong, path, import, rest, is_taken_out);
        }
    });
}

/// JavaScript's other ways to import the same package.
#[test]
fn an_import_of_react_is_one_error_in_every_form() {
    const REST: &str = "component Hello() {\n  <p>Hello</p>\n}\n";
    assert_all(|wrong| {
        for import in [
            "import React from «\"react\"»",
            "import React, { useState } from «\"react\"»",
            "import * as React from «\"react\"»",
        ] {
            check_import(wrong, COMPONENT, import, REST, true);
        }
    });
}

/// `useState` says what to write instead, whether or not the import above it is still there.
#[test]
fn a_component_with_state_as_in_react_has_an_error_at_the_import_and_one_at_the_state() {
    const COUNTER: &str = "\
component Counter(string title) {
  const [likes, setLikes] = «useState»(0)

  <h2>@{title}</h2>
  <button on:click=@{() => setLikes(likes + 1)}>@{likes}</button>
}
";
    let (counter, marks) = unmarked(COUNTER);
    let state = error_of("useState", Place::Name, marks[0].clone());

    let (text, marks) = unmarked(&format!(
        "import {{ useState }} from «\"react\"»\n\n{COUNTER}"
    ));
    let import = Found {
        // The state is still to do, as in the file without the import.
        fixed: Some(Fixed {
            text: format!("\n\n{counter}"),
            safe: true,
        }),
        ..error_of("react", Place::Package, marks[0].clone())
    };
    let state_below = error_of("useState", Place::Name, marks[1].clone());

    assert_all(|wrong| {
        wrong.check_shown((COMPONENT, &counter), &[state]);
        wrong.check_shown((COMPONENT, &text), &[import, state_below]);
    });
}

/// A package counts by its whole name: a longer one is another package, and so is one with such a name in
/// front of or behind a `/`. And a package may be called like a word that other languages start an import with.
#[test]
fn an_import_with_a_path_like_one_of_these_packages_is_correct() {
    let programs: [&[File<'_>]; 6] = [
        &[(
            COMPONENT,
            "import Markdown from \"react-markdown\"\n\ncomponent Hello() {\n  <p>Hello</p>\n}\n",
        )],
        &[(
            "lib/session.server.lr",
            "import NextAuth from \"next-auth\"\n\nfunction number days() { return 30 }\n",
        )],
        &[(
            COMPONENT,
            "import a from \"next-auth/react\"\nimport b from \"react-markdown/lib\"\nimport c from \"vue-router\"\n\ncomponent Hello() {\n  <p>Hello</p>\n}\n",
        )],
        &[(
            COMPONENT,
            "import a from \"@next/mdx\"\nimport b from \"preact/hooks\"\nimport c from \"nexts/head\"\n\ncomponent Hello() {\n  <p>Hello</p>\n}\n",
        )],
        &[
            (
                PAGE,
                "import { Reaction } from \"~/ui/react.component\"\n\npage Home() {\n  <Reaction />\n}\n",
            ),
            (
                "ui/react.component.lr",
                "component Reaction() {\n  <p>Nice</p>\n}\n",
            ),
        ],
        &[(
            "lib/days.lr",
            "import a from \"use\"\nimport { b } from \"type\"\nimport * as c from \"package\"\n\nfunction number days() { return 30 }\n",
        )],
    ];
    assert_all(|wrong| {
        for files in programs {
            wrong.check_correct(files);
        }
    });
}
