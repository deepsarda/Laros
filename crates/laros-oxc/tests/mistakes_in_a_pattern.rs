//! What `mistake_in_pattern` says is wrong with a pattern of JavaScript's in Unicode mode (Language specification →
//! Modules → The pattern passed to regex). The patterns stand here as JavaScript reads them, so with one backslash
//! where Laros code writes two.

use std::time::{Duration, Instant};

use laros_oxc::PatternMistake::{
    self, Backwards, BraceWithoutNumber, ClosesNothing, MeansNothing, NeverClosed, NothingToRepeat,
};
use laros_oxc::mistake_in_pattern;

fn range_with(set: &str) -> PatternMistake {
    let set = set.to_owned();
    PatternMistake::RangeWithSet { set }
}

fn backwards(first: &str, last: &str) -> PatternMistake {
    let (first, last) = (first.to_owned(), last.to_owned());
    Backwards { first, last }
}

/// A mistake without a kind of its own, with the pattern from there on.
fn other(rest: &str) -> PatternMistake {
    let rest = rest.to_owned();
    PatternMistake::Other { rest }
}

/// Reports each pattern whose first mistake is another one.
fn check(rows: &[(&str, PatternMistake)]) {
    let answers = rows.iter().map(|(pattern, mistake)| {
        let found = mistake_in_pattern(pattern);
        (pattern, Some(mistake.clone()), found)
    });
    let wrong: Vec<_> = answers
        .filter(|(_, mistake, found)| mistake != found)
        .collect();
    assert!(
        wrong.is_empty(),
        "the pattern, its mistake and the one found: {wrong:#?}"
    );
}

#[test]
fn a_correct_pattern_has_no_mistake() {
    let patterns = [
        "",
        "a|",
        "^$",
        // Those that look like a mistake below.
        r"[\w.-]",
        r"[\w-]",
        "[-a-z]",
        r"[a\-z]",
        r"\{name\}",
        r"\[a\]\(b\)",
        "a{2,}",
        "a{2}b{2,3}?",
        "(?:ab)+",
        r"(?<year>\d{4})-\k<year>",
        r"(a)\1",
        "(?=a)(?!b)(?<=c)(?<!d)",
        r"\p{L}+\P{Lu}\p{Script=Greek}",
        r"[\x00-\x1f]",
        r"\u{1F600}\u0041\uD83D\uDE00",
        "a+?b*?c??",
        "[]",
        "[^]",
        "[(*+?{}|^$.]",
        "[[]",
        "(?i:a)",
        // The same name in two groups of which only one can match.
        "(?<a>x)|(?<a>y)",
        "[😀-😂]",
        "größe|大小",
        // Whole ones, as people write them.
        "^[a-z0-9]+(?:-[a-z0-9]+)*$",
        r"^[^\s@]+@[^\s@]+\.[^\s@]+$",
        r"^\+?[1-9]\d{1,14}$",
        r"^(?:[01]\d|2[0-3]):[0-5]\d$",
        r"^#(?:[0-9a-f]{3}){1,2}$",
        r"^(?=.*\d)(?=.*[a-z]).{8,}$",
        r"\$\{name\}",
        r"https?:\/\/[^\s/$.?#].\S*",
    ];
    for pattern in patterns {
        assert_eq!(mistake_in_pattern(pattern), None, "{pattern}");
    }
}

#[test]
fn a_set_or_a_group_that_is_never_closed() {
    check(&[
        ("^[a-z", NeverClosed { opens: '[' }),
        ("([a-z)", NeverClosed { opens: '[' }),
        (r"[a-z\]", NeverClosed { opens: '[' }),
        (r"^[-\w", NeverClosed { opens: '[' }),
        ("^(ab+$", NeverClosed { opens: '(' }),
        ("(a(b)", NeverClosed { opens: '(' }),
        ("(?:ab", NeverClosed { opens: '(' }),
        ("(?<year>a", NeverClosed { opens: '(' }),
        (r"(a\)", NeverClosed { opens: '(' }),
    ]);
}

/// Inside a group too, which isn't blamed for the sign that it can't go on at.
#[test]
fn a_sign_that_closes_nothing() {
    check(&[
        ("ab)", ClosesNothing { closes: ')' }),
        ("(a)b)", ClosesNothing { closes: ')' }),
        ("a]", ClosesNothing { closes: ']' }),
        ("[a]]", ClosesNothing { closes: ']' }),
        ("a}", ClosesNothing { closes: '}' }),
        ("(a]b)", ClosesNothing { closes: ']' }),
        ("(a}b)", ClosesNothing { closes: '}' }),
        (r"(\d{4}-\d{2}})", ClosesNothing { closes: '}' }),
        (r"\(a)", ClosesNothing { closes: ')' }),
        (r"\[a]", ClosesNothing { closes: ']' }),
    ]);
}

/// Neither the start of a pattern, of a group or of a choice, nor a place like `^`, nor another sign that repeats.
#[test]
fn nothing_to_repeat() {
    check(&[
        ("*.png", NothingToRepeat { sign: '*' }),
        ("+a", NothingToRepeat { sign: '+' }),
        ("?a", NothingToRepeat { sign: '?' }),
        ("a++", NothingToRepeat { sign: '+' }),
        ("a**", NothingToRepeat { sign: '*' }),
        ("a|*", NothingToRepeat { sign: '*' }),
        ("(*a)", NothingToRepeat { sign: '*' }),
        ("^*", NothingToRepeat { sign: '*' }),
        (r"\b+", NothingToRepeat { sign: '+' }),
        ("(?=a)*", NothingToRepeat { sign: '*' }),
    ]);
}

#[test]
fn a_brace_without_a_number() {
    check(&[
        ("{name}", BraceWithoutNumber),
        ("({name})", BraceWithoutNumber),
        ("a{", BraceWithoutNumber),
        ("a{x}", BraceWithoutNumber),
        ("a{,3}", BraceWithoutNumber),
        ("^{$", BraceWithoutNumber),
    ]);
}

#[test]
fn a_backslash_that_means_nothing() {
    check(&[
        (r"\@", MeansNothing { behind: '@' }),
        (r"\_", MeansNothing { behind: '_' }),
        (r"a\-b", MeansNothing { behind: '-' }),
        (r"(a\ b)", MeansNothing { behind: ' ' }),
        (r"[\@]", MeansNothing { behind: '@' }),
        (r"\\\@", MeansNothing { behind: '@' }),
        (r"\é", MeansNothing { behind: 'é' }),
        (r"[a\😀]", MeansNothing { behind: '😀' }),
    ]);
}

#[test]
fn a_dash_between_a_set_and_another_character() {
    check(&[
        (r"^[\w-.]+@", range_with(r"\w")),
        (r"[+-\w]", range_with(r"\w")),
        (r"[\d-.]", range_with(r"\d")),
        (r"[\s-_]", range_with(r"\s")),
        (r"[\p{L}-x]", range_with(r"\p{L}")),
        (r"[a-\P{Lu}]", range_with(r"\P{Lu}")),
        (r"[\w-\d]", range_with(r"\w")),
        // The pattern for an email that many people copy.
        (r"^[\w-\.]+@([\w-]+\.)+[\w-]{2,4}$", range_with(r"\w")),
    ]);
}

#[test]
fn a_range_the_wrong_way_round() {
    check(&[
        ("[a-Z]", backwards("a", "Z")),
        ("[9-0]", backwards("9", "0")),
        ("[_-.]", backwards("_", ".")),
        ("[a-z9-0]", backwards("9", "0")),
        (r"[\+-\*]", backwards(r"\+", r"\*")),
        (r"[z-\n]", backwards("z", r"\n")),
        (r"[\\-A]", backwards(r"\\", "A")),
        ("[😂-😀]", backwards("😂", "😀")),
    ]);
}

/// A `\(` is only a sign, so what's behind it is no group. Behind a `\\`, which is a backslash, the `(` is one.
#[test]
fn a_parenthesis_with_a_backslash_opens_no_group() {
    check(&[
        (r"\(?[0-9", NeverClosed { opens: '[' }),
        (r"\(?*", NothingToRepeat { sign: '*' }),
        (r"\(?i)a", ClosesNothing { closes: ')' }),
        (r"\\(?", other("(?")),
        (r"\\(?i)a", other("(?i)a")),
        (r"\\\(?*", NothingToRepeat { sign: '*' }),
    ]);
}

/// Parts of other languages' patterns, and what's rare.
#[test]
fn a_mistake_without_a_kind_shows_the_pattern_from_there_on() {
    check(&[
        // Python's name for a group, flags in front, what PHP has, a comment, and the ends of a text in Ruby.
        (r"a(?P<year>\d{4})", other(r"(?P<year>\d{4})")),
        ("(?i)abc", other("(?i)abc")),
        ("a(?>b)", other("(?>b)")),
        ("a(?#note)", other("(?#note)")),
        (r"\Aab\Z", other(r"\Aab\Z")),
        (r"^ab\z", other(r"\z")),
        ("(?", other("(?")),
        ("a(?<year", other("(?<year")),
        // A group that isn't there.
        (r"a\1", other(r"\1")),
        (r"(a)\2b", other(r"\2b")),
        (r"a\k<year>", other(r"\k<year>")),
        (r"(?<year>a)\k<day>", other(r"\k<day>")),
        // The number of a character that isn't whole, and a property that no character has. Those of `\u` and `\p`
        // begin at what's behind the backslash.
        (r"a\x4", other(r"\x4")),
        (r"a\u12", other("u12")),
        (r"\p{Foo}", other("Foo}")),
        ("{2}", other("{2}")),
        ("a{3,1}b", other("{3,1}b")),
        ("a{2}{3}", other("{3}")),
        (r"abc\", other(r"\")),
        // The name is taken, so it's the second one.
        ("(?<a>x)(?<a>y)", other("a>y)")),
    ]);
}

/// Oxc gives a place in bytes. Each kind takes the pattern apart there.
#[test]
fn a_mistake_behind_characters_of_several_bytes() {
    let rows = [
        ("(", NeverClosed { opens: '(' }),
        ("(ä]é)", ClosesNothing { closes: ']' }),
        ("|*", NothingToRepeat { sign: '*' }),
        ("{", BraceWithoutNumber),
        (r"\é", MeansNothing { behind: 'é' }),
        (r"[ä\w-é]", range_with(r"\w")),
        ("[é-ä]", backwards("é", "ä")),
        ("(?i)é", other("(?i)é")),
        (r"\Zé", other(r"\Zé")),
    ];
    let rows = rows.map(|(end, mistake)| (format!("größe 大小 😀{end}"), mistake));
    check(
        &rows
            .each_ref()
            .map(|(pattern, mistake)| (&**pattern, mistake.clone())),
    );
}

/// Of several mistakes it's the first one, also where a `\A` that Oxc would read stands in front.
#[test]
fn only_the_first_mistake_counts() {
    check(&[
        ("a]b)", ClosesNothing { closes: ']' }),
        ("[a-Z]+*", backwards("a", "Z")),
        ("*[a-", NothingToRepeat { sign: '*' }),
        (r"\Aab\Aab\z", other(r"\Aab\Aab\z")),
    ]);
}

/// What's wrong with `pattern`, which has to be there within a second. Other programs can keep the processor for a
/// while, so it's slow only if it's slow each time.
fn mistake_in_time(pattern: &str) -> Option<PatternMistake> {
    for _ in 0..5 {
        let start = Instant::now();
        let mistake = mistake_in_pattern(pattern);
        if start.elapsed() < Duration::from_secs(1) {
            return mistake;
        }
    }
    let start: String = pattern.chars().take(20).collect();
    panic!("{start}… takes more than a second each time");
}

/// A thread's own stack has no room for a parser that's in so many calls.
#[test]
fn groups_nested_thousands_deep() {
    for open in ["(", "(?:", "(?=", "(?<!a|"] {
        let open_groups = open.repeat(5_000);
        let closed = format!("{open_groups}a{}", ")".repeat(5_000));
        assert_eq!(mistake_in_time(&closed), None, "{open}");
        let never_closed = NeverClosed { opens: '(' };
        assert_eq!(mistake_in_time(&open_groups), Some(never_closed), "{open}");
        let one_too_many = format!("{closed})");
        let closes_nothing = ClosesNothing { closes: ')' };
        assert_eq!(
            mistake_in_time(&one_too_many),
            Some(closes_nothing),
            "{open}"
        );
    }
}

/// It takes about a tenth of the second, unoptimized, so only work that grows faster than the pattern takes it all.
#[test]
fn a_pattern_of_a_hundred_thousand_characters() {
    let part = r"[a-z\d]{2,3}é|(b)*";
    let long = part.repeat(100_000 / part.chars().count() + 1);
    assert_eq!(mistake_in_time(&long), None);
    let mistake = mistake_in_time(&format!("{long}[é"));
    assert_eq!(mistake, Some(NeverClosed { opens: '[' }));
}

/// Signs in any order, with characters of several bytes between them: there's always an answer, and what it shows
/// stands in the pattern.
#[test]
fn any_pattern_has_an_answer() {
    const PARTS: &[&str] = &[
        "a", "9", "é", "😀", "-", "^", "$", ".", "*", "+", "?", "(", ")", "[", "]", "{", "}", "|",
        "\\", "\\", "\\w", "(?", "(?<é>", "\\k<", "\\p{", "\\u", "{2,", "[^", "<", ">", ",", "=",
        "!", "\\A", " ",
    ];
    let mut state = 1_u64;
    let mut below = |end: usize| {
        // The numbers of a linear congruential generator, whose high bits are the good ones.
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        (state >> 33) as usize % end
    };
    // Each answer starts a thread, so there aren't thousands.
    for _ in 0..500 {
        let length = 1 + below(8);
        let pattern: String = (0..length).map(|_| PARTS[below(PARTS.len())]).collect();
        let is_shown = match mistake_in_pattern(&pattern) {
            None | Some(BraceWithoutNumber) => true,
            Some(NeverClosed { opens: sign } | ClosesNothing { closes: sign }) => {
                pattern.contains(sign)
            }
            Some(NothingToRepeat { sign }) => pattern.contains(sign),
            Some(MeansNothing { behind }) => pattern.contains(&format!("\\{behind}")),
            Some(PatternMistake::RangeWithSet { set }) => pattern.contains(&set),
            Some(Backwards { first, last }) => pattern.contains(&format!("{first}-{last}")),
            Some(PatternMistake::Other { rest }) => pattern.ends_with(&rest) && !rest.is_empty(),
        };
        assert!(is_shown, "{pattern}: {:?}", mistake_in_pattern(&pattern));
    }
}
