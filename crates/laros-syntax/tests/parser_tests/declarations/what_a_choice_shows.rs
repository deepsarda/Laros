//! What a choice shows, for each outcome of its tests. An advice whose test is turned round by mistake
//! parses like the right one, so the `if` it writes is compared with the choice it stands for by what each
//! of them shows. The choice is read here as its own language reads it, and nothing of the compiler is
//! asked.

use std::collections::BTreeSet;

/// A test, in terms of the ones that Laros writes without a `!`: `a != b` is `a == b` turned round.
#[derive(Clone)]
enum Test {
    One(String),
    Not(Box<Test>),
    And(Box<Test>, Box<Test>),
    Or(Box<Test>, Box<Test>),
}

/// What's shown: nothing, a markup, or one of two by a test.
enum Shown {
    Nothing,
    Markup(String),
    By(Test, Box<Shown>, Box<Shown>),
}

impl Test {
    fn names(&self, names: &mut BTreeSet<String>) {
        match self {
            Test::One(name) => {
                names.insert(name.clone());
            }
            Test::Not(test) => test.names(names),
            Test::And(a, b) | Test::Or(a, b) => {
                a.names(names);
                b.names(names);
            }
        }
    }

    fn holds(&self, held: &BTreeSet<&String>) -> bool {
        match self {
            Test::One(name) => held.contains(name),
            Test::Not(test) => !test.holds(held),
            Test::And(a, b) => a.holds(held) && b.holds(held),
            Test::Or(a, b) => a.holds(held) || b.holds(held),
        }
    }
}

impl Shown {
    fn names(&self, names: &mut BTreeSet<String>) {
        if let Shown::By(test, yes, no) = self {
            test.names(names);
            yes.names(names);
            no.names(names);
        }
    }

    fn where_hold(&self, held: &BTreeSet<&String>) -> &str {
        match self {
            Shown::Nothing => "",
            Shown::Markup(text) => text,
            Shown::By(test, yes, _) if test.holds(held) => yes.where_hold(held),
            Shown::By(_, _, no) => no.where_hold(held),
        }
    }
}

/// Whether `choice` and `other` show the same whatever the outcome of their tests.
fn show_the_same(choice: &str, other: &str) -> bool {
    let (choice, other) = (read(choice), read(other));
    let mut names = BTreeSet::new();
    choice.names(&mut names);
    other.names(&mut names);
    (0..1usize << names.len()).all(|outcome| {
        let held = names
            .iter()
            .enumerate()
            .filter(|(nth, _)| outcome & (1 << nth) != 0)
            .map(|(_, name)| name)
            .collect();
        choice.where_hold(&held) == other.where_hold(&held)
    })
}

/// Every way to turn round one test of `advice`, to join two with the other operator, or to leave out the
/// brackets around a part of it.
fn with_a_fault(advice: &str) -> Vec<String> {
    let mut faults = Vec::new();
    for (at, before) in advice.match_indices("if (") {
        let open = at + before.len();
        let close = open + closing(&advice[open..]);
        let (test, rest) = (&advice[open..close], &advice[close..]);
        faults.push(format!("{}!({test}){rest}", &advice[..open]));
        for (operator, other) in [("&&", "||"), ("||", "&&")] {
            for (joins, _) in test.match_indices(operator) {
                let (left, right) = (&test[..joins], &test[joins + operator.len()..]);
                faults.push(format!("{}{left}{other}{right}{rest}", &advice[..open]));
            }
        }
        for (bracket, _) in test.match_indices('(') {
            let is_call = test[..bracket].ends_with(|c: char| c.is_alphanumeric());
            if is_call {
                continue;
            }
            let end = bracket + 1 + closing(&test[bracket + 1..]);
            let (left, part, right) = (&test[..bracket], &test[bracket + 1..end], &test[end + 1..]);
            faults.push(format!("{}{left}{part}{right}{rest}", &advice[..open]));
        }
    }
    faults
}

/// Asserts that the `if` which `advice` writes shows what `choice` does for every outcome of the tests, and
/// that this check finds each fault that's planted in the advice.
#[track_caller]
pub(super) fn assert_shows_the_same(choice: &str, advice: &str) {
    assert!(show_the_same(choice, advice), "{choice:?} isn't {advice:?}");
    let faults = with_a_fault(advice);
    assert_ne!(faults, Vec::<String>::new(), "{advice:?} has no test");
    for fault in faults {
        assert!(!show_the_same(choice, &fault), "{fault:?} goes unseen");
    }
}

/// Where the bracket closes that opened before `code`.
fn closing(code: &str) -> usize {
    let mut depth = 0usize;
    for (at, c) in code.char_indices() {
        match c {
            '(' => depth += 1,
            ')' if depth == 0 => return at,
            ')' => depth -= 1,
            _ => {}
        }
    }
    panic!("no bracket closes {code:?}")
}

fn read(code: &str) -> Shown {
    let tokens = tokens(code);
    let mut reader = Reader {
        tokens: &tokens,
        at: 0,
    };
    let shown = reader.shown();
    assert_eq!(reader.at, tokens.len(), "{code:?} is read whole");
    shown
}

/// Names, numbers, strings, signs, and each element as one.
fn tokens(code: &str) -> Vec<String> {
    const SIGNS: [&str; 9] = ["===", "!==", "==", "!=", "&&", "||", ">=", "<=", "="];
    let mut tokens = Vec::new();
    let mut rest = code.trim_start();
    while let Some(first) = rest.chars().next() {
        let is_tag = first == '<' && rest[1..].starts_with(|c: char| c.is_ascii_lowercase());
        let len = if is_tag {
            let end = rest.find("</").expect("a closing tag");
            end + rest[end..].find('>').expect("a closing tag's end") + 1
        } else if first == '"' {
            rest[1..].find('"').expect("a closing quote") + 2
        } else if first.is_alphanumeric() {
            rest.find(|c: char| !c.is_alphanumeric())
                .unwrap_or(rest.len())
        } else {
            let sign = SIGNS.iter().find(|sign| rest.starts_with(**sign));
            sign.map_or(1, |sign| sign.len())
        };
        tokens.push(rest[..len].to_owned());
        rest = rest[len..].trim_start();
    }
    tokens
}

struct Reader<'a> {
    tokens: &'a [String],
    at: usize,
}

impl Reader<'_> {
    fn next(&self) -> &str {
        self.tokens.get(self.at).map_or("", String::as_str)
    }

    fn takes(&mut self, one_of: &[&str]) -> bool {
        let takes = one_of.contains(&self.next());
        self.at += usize::from(takes);
        takes
    }

    #[track_caller]
    fn expects(&mut self, token: &str) {
        assert!(
            self.takes(&[token]),
            "{token:?} in {:?} at {}",
            self.tokens,
            self.at
        );
    }

    fn is_at_markup(&self) -> bool {
        self.next().len() > 2 && self.next().starts_with('<')
    }

    /// A choice, an `if`, a block, a markup or `null`.
    fn shown(&mut self) -> Shown {
        if self.is_at_markup() {
            self.at += 1;
            return Shown::Markup(self.tokens[self.at - 1].clone());
        }
        if self.takes(&["null"]) {
            return Shown::Nothing;
        }
        if self.takes(&["{"]) {
            let shown = self.shown();
            self.expects("}");
            return shown;
        }
        if self.takes(&["if"]) {
            self.expects("(");
            let test = self.any_of();
            self.expects(")");
            let yes = self.shown();
            let no = if self.takes(&["else"]) {
                self.shown()
            } else {
                Shown::Nothing
            };
            return Shown::By(test, Box::new(yes), Box::new(no));
        }
        if self.is_whole_in_brackets() {
            self.expects("(");
            let shown = self.shown();
            self.expects(")");
            return shown;
        }
        let test = self.any_of();
        // React's `a && <p>x</p>`.
        if self.takes(&["&&", "and"]) {
            return Shown::By(test, Box::new(self.shown()), Box::new(Shown::Nothing));
        }
        self.expects("?");
        let yes = self.shown();
        self.expects(":");
        Shown::By(test, Box::new(yes), Box::new(self.shown()))
    }

    /// Whether a bracket opens here around a whole choice, and not around a test.
    fn is_whole_in_brackets(&self) -> bool {
        let mut depth = 0usize;
        for (at, token) in self.tokens.iter().enumerate().skip(self.at) {
            match token.as_str() {
                "(" => depth += 1,
                ")" => depth -= 1,
                _ => {}
            }
            if depth == 0 {
                let after = self.tokens.get(at + 1).map_or("", String::as_str);
                return token == ")"
                    && at > self.at
                    && matches!(after, "" | ":" | ")" | "}" | "else");
            }
        }
        false
    }

    fn any_of(&mut self) -> Test {
        let mut test = self.all_of();
        while self.takes(&["||", "or"]) {
            test = Test::Or(Box::new(test), Box::new(self.all_of()));
        }
        test
    }

    fn all_of(&mut self) -> Test {
        let mut test = self.one();
        loop {
            let before = self.at;
            if !self.takes(&["&&", "and"]) {
                return test;
            }
            if self.is_at_markup() {
                self.at = before;
                return test;
            }
            test = Test::And(Box::new(test), Box::new(self.one()));
        }
    }

    /// One test. A `not` turns all of it round, and a `!` only the value right behind it, so `!a is B` asks
    /// for the type of `!a`.
    fn one(&mut self) -> Test {
        if self.takes(&["not"]) {
            return Test::Not(Box::new(self.one()));
        }
        let is_turned_round = self.takes(&["!"]);
        if self.next() == "(" {
            self.at += 1;
            let test = self.any_of();
            self.expects(")");
            return if is_turned_round {
                Test::Not(Box::new(test))
            } else {
                test
            };
        }
        let value = self.operand();
        let is_alone = ["", ")", "?", "&&", "||", "and", "or"].contains(&self.next());
        if is_turned_round && is_alone {
            return Test::Not(Box::new(Test::One(value)));
        }
        let left = if is_turned_round {
            format!("! {value}")
        } else {
            value
        };
        let equals = |right: String| Test::One(format!("{left} == {right}"));
        let not = |test| Test::Not(Box::new(test));
        if self.takes(&["==", "==="]) {
            return equals(self.operand());
        }
        if self.takes(&["!=", "!=="]) {
            return not(equals(self.operand()));
        }
        for order in ["<", ">", "<=", ">="] {
            if self.takes(&[order]) {
                return Test::One(format!("{left} {order} {}", self.operand()));
            }
        }
        // Laros's own `l.has(a)` is read by `operand`, and so is the `includes` of a text.
        let has = |list: String| {
            let method = if list.starts_with('"') {
                "includes"
            } else {
                "has"
            };
            Test::One(format!("{list} . {method} ( {left} )"))
        };
        if self.takes(&["in"]) {
            return has(self.operand());
        }
        if self.takes(&["not"]) {
            self.expects("in");
            return not(has(self.operand()));
        }
        if self.takes(&["is", "instanceof"]) {
            let is_not = self.takes(&["not"]);
            let mut test = None;
            loop {
                let right = self.operand();
                let one = match right.as_str() {
                    "null" | "undefined" | "None" | "nil" => equals("null".to_owned()),
                    _ => Test::One(format!("{left} is {right}")),
                };
                test = Some(match test {
                    None => one,
                    Some(test) => Test::Or(Box::new(test), Box::new(one)),
                });
                // After `is`, an `or` goes on with a type, whose name starts uppercase, or with `null`.
                let after = self.tokens.get(self.at + 1).map_or("", String::as_str);
                let goes_on = self.next() == "|"
                    || self.next() == "or"
                        && (after == "null" || after.starts_with(|c: char| c.is_ascii_uppercase()));
                if !goes_on {
                    break;
                }
                self.at += 1;
            }
            let test = test.expect("a type");
            return if is_not { not(test) } else { test };
        }
        Test::One(left)
    }

    /// A value or a type, up to an operator of a test: its tokens with one space between two.
    fn operand(&mut self) -> String {
        const ENDS: [&str; 24] = [
            "",
            ")",
            "?",
            ":",
            "{",
            "}",
            "&&",
            "||",
            "and",
            "or",
            "not",
            "in",
            "is",
            "instanceof",
            "==",
            "===",
            "!=",
            "!==",
            "<",
            ">",
            "<=",
            ">=",
            "|",
            "else",
        ];
        let mut parts: Vec<&str> = Vec::new();
        let mut depth = 0usize;
        loop {
            let token = self.tokens.get(self.at).map_or("", String::as_str);
            // `List<Todo>`: a `<` right after a type's name opens type arguments.
            let is_generic = depth == 0
                && token == "<"
                && parts
                    .last()
                    .is_some_and(|part| part.starts_with(char::is_uppercase));
            if depth == 0 && ENDS.contains(&token) && !is_generic {
                break;
            }
            match token {
                "(" | "<" => depth += 1,
                ")" | ">" => depth -= 1,
                _ => {}
            }
            parts.push(token);
            self.at += 1;
        }
        assert_ne!(
            parts,
            Vec::<&str>::new(),
            "a value in {:?} at {}",
            self.tokens,
            self.at
        );
        parts.join(" ")
    }
}
