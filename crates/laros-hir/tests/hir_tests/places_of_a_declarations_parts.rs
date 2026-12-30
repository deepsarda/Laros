//! Where each part of a declaration is, which is where an error about it points ([`ItemPart`]
//! says how each is counted). All of them are found in one walk, so they're compared here with
//! where a program that writes declarations put them, over many declarations of every kind.

use std::collections::BTreeMap;
use std::ops::Range;

use laros_diagnostics::{Code, ItemPart};
use laros_hir::lower_item_tree;
use laros_syntax::parse_file;

use crate::{fp, shown_codes};

/// More than any list written below has.
const MOST: u32 = 7;

/// A declaration as it's written, with the bytes each of its parts is at.
#[derive(Debug, Default)]
struct Written {
    src: String,
    parts: BTreeMap<ItemPart, Range<usize>>,
}

impl Written {
    fn text(&mut self, text: &str) {
        self.src.push_str(text);
    }

    fn part(&mut self, part: ItemPart, text: &str) {
        let start = self.src.len();
        self.text(text);
        let before = self.parts.insert(part, start..self.src.len());
        assert_eq!(before, None, "{part:?} is written twice");
    }
}

/// Every part a declaration may have with fewer than [`MOST`] in each of its lists.
fn every_part() -> Vec<ItemPart> {
    let mut parts = vec![ItemPart::Name];
    for n in 0..MOST {
        parts.extend([
            ItemPart::Param(n),
            ItemPart::Field(n),
            ItemPart::Attr(n),
            ItemPart::TypeParam(n),
            ItemPart::Member(n),
            ItemPart::Setting(n),
            ItemPart::Env(n),
            ItemPart::TokenGroup(n),
        ]);
        for m in 0..MOST {
            parts.extend([
                ItemPart::MemberField {
                    member: n,
                    field: m,
                },
                ItemPart::Token { group: n, token: m },
            ]);
        }
    }
    parts
}

/// The places of the one declaration in `src`, whose syntax errors are `codes`, looking for fewer
/// than [`MOST`] in each list, and where the whole of it is.
#[track_caller]
fn found(
    path: &str,
    src: &str,
    codes: &[Code],
) -> (BTreeMap<ItemPart, Range<usize>>, Range<usize>) {
    let parsed = parse_file(&fp(path), src);
    let errors = shown_codes(&parsed);
    assert_eq!(errors, codes, "{src}");
    assert_eq!(parsed.syntax().text(), src);
    let (tree, map) = lower_item_tree(&fp(path), &parsed.syntax());
    let [item] = tree.items.as_slice() else {
        panic!("one declaration, not {:?}, in {src}", tree.items);
    };
    let at = |part| {
        let range = map.item_range(&item.key, part)?;
        Some(usize::from(range.start())..usize::from(range.end()))
    };
    let parts = every_part()
        .into_iter()
        .filter_map(|part| Some((part, at(part)?)))
        .collect();
    (parts, at(ItemPart::Whole).expect("a declaration"))
}

/// Writes a declaration of one kind, as the numbers it's given have it.
type Writer = fn(&mut Numbers) -> Written;

/// Numbers that look random and are the same in every run.
struct Numbers(u64);

impl Numbers {
    fn below(&mut self, limit: u64) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        (self.0 >> 33) % limit
    }

    fn pick(&mut self, texts: &[&'static str]) -> &'static str {
        let limit = texts.len() as u64;
        texts[self.below(limit) as usize]
    }
}

/// `write` for each of a list's items, with `between` before all but the first.
fn list(
    written: &mut Written,
    numbers: &mut Numbers,
    least: u64,
    between: &str,
    mut write: impl FnMut(&mut Written, &mut Numbers, u32),
) {
    let count = least + numbers.below(u64::from(MOST) - least);
    for n in 0..count as u32 {
        if n > 0 {
            written.text(between);
        }
        write(written, numbers, n);
    }
}

fn attributes(written: &mut Written, numbers: &mut Numbers) {
    list(written, numbers, 0, "", |written, numbers, n| {
        let arguments = numbers.pick(&["", "(\"a\")", "(b, 1)"]);
        written.part(ItemPart::Attr(n), &format!("@a{n}{arguments}"));
        written.text(numbers.pick(&["\n", " ", "\n<!-- a comment -->\n"]));
    });
}

fn type_params(written: &mut Written, numbers: &mut Numbers) {
    if numbers.below(2) == 0 {
        return;
    }
    written.text("<");
    list(written, numbers, 1, ", ", |written, numbers, n| {
        written.part(ItemPart::TypeParam(n), &format!("T{n}"));
        written.text(numbers.pick(&["", " ", " <!-- a comment -->"]));
    });
    written.text(">");
}

fn function(numbers: &mut Numbers) -> Written {
    let mut written = Written::default();
    attributes(&mut written, numbers);
    written.text("function number ");
    written.part(ItemPart::Name, "go");
    type_params(&mut written, numbers);
    written.text("(");
    list(&mut written, numbers, 0, ", ", |written, numbers, n| {
        let ty = numbers.pick(&[
            "number",
            "List<Map<string, T0>>",
            "(number, string) => void",
        ]);
        let value = numbers.pick(&["", " = f(1, 2)"]);
        written.part(ItemPart::Param(n), &format!("{ty} p{n}{value}"));
    });
    // A lambda's parameters aren't the function's.
    written.text(") { return f((number a, number b) => a) }\n");
    written
}

fn record(numbers: &mut Numbers) -> Written {
    let mut written = Written::default();
    attributes(&mut written, numbers);
    written.text("record ");
    written.part(ItemPart::Name, "R");
    type_params(&mut written, numbers);
    written.text(" {\n  ");
    list(&mut written, numbers, 0, "\n  ", |written, numbers, n| {
        // A field's attributes are its own, and not the record's.
        let before = numbers.pick(&["", "@email ", "@email @named(\"a\") "]);
        written.part(ItemPart::Field(n), &format!("{before}string f{n}"));
    });
    written.text("\n}\n");
    written
}

fn union(numbers: &mut Numbers) -> Written {
    let mut written = Written::default();
    attributes(&mut written, numbers);
    written.text("union ");
    written.part(ItemPart::Name, "U");
    type_params(&mut written, numbers);
    written.text(" = ");
    list(
        &mut written,
        numbers,
        2,
        " | ",
        |written, numbers, member| {
            // A type has no name of its own to point at, and is counted with the cases.
            if numbers.below(3) == 0 {
                written.text(&format!("type M{member}"));
                return;
            }
            written.part(ItemPart::Member(member), &format!("M{member}"));
            if numbers.below(2) == 0 {
                written.text("(");
                list(written, numbers, 1, ", ", |written, _, field| {
                    written.text("number ");
                    written.part(
                        ItemPart::MemberField { member, field },
                        &format!("f{field}"),
                    );
                });
                written.text(")");
            }
        },
    );
    written.text("\n");
    written
}

/// Tokens or a theme, whose groups have tokens.
fn tokens(numbers: &mut Numbers) -> Written {
    let mut written = Written::default();
    if numbers.below(2) == 0 {
        written.text("tokens {\n  ");
    } else {
        written.text("theme ");
        written.part(ItemPart::Name, "Dark");
        written.text(" {\n  ");
    }
    list(
        &mut written,
        numbers,
        0,
        "\n  ",
        |written, numbers, group| {
            written.part(ItemPart::TokenGroup(group), &format!("group{group}"));
            written.text(" { ");
            list(written, numbers, 0, ", ", |written, _, token| {
                written.part(ItemPart::Token { group, token }, &format!("t{token}"));
                written.text(": 4px");
            });
            written.text(" }");
        },
    );
    written.text("\n}\n");
    written
}

/// A config's settings are counted through all of them, each before the ones nested in it, and so
/// are its variables, over all of its `env` blocks.
fn config(numbers: &mut Numbers) -> Written {
    fn settings(written: &mut Written, numbers: &mut Numbers, counts: &mut (u32, u32), depth: u32) {
        for _ in 0..numbers.below(4) {
            if counts.0 + 1 >= MOST || counts.1 + 2 >= MOST {
                return;
            }
            if depth == 0 && numbers.below(3) == 0 {
                written.text("  env { ");
                for _ in 0..numbers.below(3) {
                    written.text("string ");
                    written.part(ItemPart::Env(counts.1), &format!("e{}", counts.1));
                    written.text("; ");
                    counts.1 += 1;
                }
                written.text("}\n");
                continue;
            }
            let key = numbers.pick(&["port", "images", "\"/a b\""]);
            written.text("  ");
            written.part(ItemPart::Setting(counts.0), key);
            counts.0 += 1;
            if numbers.below(2) == 0 {
                written.text(" {\n");
                settings(written, numbers, counts, depth + 1);
                written.text("  }\n");
            } else {
                written.text(": 3\n");
            }
        }
    }
    let mut written = Written::default();
    written.text("config {\n");
    settings(&mut written, numbers, &mut (0, 0), 0);
    written.text("}\n");
    written
}

#[test]
fn every_part_of_a_declaration_is_where_it_was_written() {
    let kinds: [(&str, Writer); 5] = [
        ("lib/a.lr", function),
        ("lib/a.lr", record),
        ("lib/a.lr", union),
        ("app.tokens.lr", tokens),
        ("app.config.lr", config),
    ];
    for (path, write) in kinds {
        let mut numbers = Numbers(1);
        let mut seen = 0;
        for _ in 0..300 {
            let mut written = write(&mut numbers);
            let (parts, whole) = found(path, &written.src, &[]);
            // Tokens and a config have no name, and an error about it points at the whole.
            written.parts.entry(ItemPart::Name).or_insert(whole);
            assert_eq!(parts, written.parts, "{}", written.src);
            seen += parts.len();
        }
        assert!(seen > 1000, "{seen} parts in {path} test little");
    }
}

/// A union's case and a case's field are where their name is, and one without a name is all that's written of it: an
/// attribute in front of it may have an error all the same. A parameter lost to an error has no place, and neither
/// does a type parameter without a name. Both are counted, since such a parameter "keeps its place in every list"
/// (Compiler → 10. The front end → Bodies): the ones after it are still found by their number. A `,` too many stands
/// for no parameter.
#[test]
fn a_case_or_a_cases_field_without_a_name_is_all_of_it_and_a_lost_parameter_has_no_place() {
    for (src, codes, expected) in [
        (
            "function void go({ id }: Props, number n,\n  [y], string s = \"a\",\n  ...rest) { }\n",
            vec![Code::S108, Code::S108, Code::S188],
            vec![
                (ItemPart::Name, "go"),
                (ItemPart::Param(1), "number n"),
                (ItemPart::Param(3), "string s = \"a\""),
                (ItemPart::Param(4), "rest"),
            ],
        ),
        (
            "function void go(, number n,\n  , string s) { }\n",
            vec![Code::S020, Code::S020],
            vec![
                (ItemPart::Name, "go"),
                (ItemPart::Param(0), "number n"),
                (ItemPart::Param(1), "string s"),
            ],
        ),
        (
            "union U = A({ x }, number a,\n  [y], string b) | B\n",
            vec![Code::S108, Code::S108],
            vec![
                (ItemPart::Name, "U"),
                (ItemPart::Member(0), "A"),
                (ItemPart::Member(1), "B"),
                (
                    ItemPart::MemberField {
                        member: 0,
                        field: 1,
                    },
                    "a",
                ),
                (
                    ItemPart::MemberField {
                        member: 0,
                        field: 3,
                    },
                    "b",
                ),
            ],
        ),
        (
            "function void go<T, 1, U>(number a) { }\n",
            vec![Code::S013],
            vec![
                (ItemPart::Name, "go"),
                (ItemPart::Param(0), "number a"),
                (ItemPart::TypeParam(0), "T"),
                (ItemPart::TypeParam(2), "U"),
            ],
        ),
        (
            "union U = A(number a, string, boolean c) | type B | C\n",
            vec![Code::S020],
            vec![
                (ItemPart::Name, "U"),
                (ItemPart::Member(0), "A"),
                (ItemPart::Member(2), "C"),
                (
                    ItemPart::MemberField {
                        member: 0,
                        field: 0,
                    },
                    "a",
                ),
                (
                    ItemPart::MemberField {
                        member: 0,
                        field: 1,
                    },
                    "string",
                ),
                (
                    ItemPart::MemberField {
                        member: 0,
                        field: 2,
                    },
                    "c",
                ),
            ],
        ),
        (
            "union U = @named(\"a\") | B(@email string, number b)\n",
            // "A line shows one error", so the second one isn't there yet (docs/errors.md → One error for a line).
            vec![Code::S065],
            vec![
                (ItemPart::Name, "U"),
                (ItemPart::Member(0), "@named(\"a\")"),
                (ItemPart::Member(1), "B"),
                (
                    ItemPart::MemberField {
                        member: 1,
                        field: 0,
                    },
                    "@email string",
                ),
                (
                    ItemPart::MemberField {
                        member: 1,
                        field: 1,
                    },
                    "b",
                ),
            ],
        ),
    ] {
        let (parts, _) = found("lib/a.lr", src, &codes);
        let parts: Vec<_> = parts
            .into_iter()
            .map(|(part, range)| (part, &src[range]))
            .collect();
        let mut expected = expected;
        expected.sort_unstable();
        assert_eq!(parts, expected, "{src}");
    }
}
