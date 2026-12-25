//! Compares the tree of a broken text with the tree of the text as it was meant.
//!
//! Recovery's promise is "a tree of the whole file, an error node where the text breaks off, and
//! everything around it intact" (Compiler → 10. The front end → The parser → Recovery). So the
//! broken text and its repaired form have the same nodes, with the same names and numbers in
//! them, and differ only in the punctuation that was wrong and in the error nodes that hold it.

use laros_syntax::{SyntaxElement, SyntaxKind, SyntaxNode};

use crate::{Diag, Entry, check};

/// Asserts that `broken` has exactly the errors `expected`, that its error nodes hold exactly
/// `skipped`, and that the rest of its tree is the tree of `meant`, which has no error.
pub(crate) fn assert_reads_as(
    entry: Entry,
    broken: &str,
    meant: &str,
    skipped: &[&str],
    expected: &[Diag],
) {
    assert_reads_as_without(|_| {}, entry, broken, meant, skipped, expected);
}

/// [`assert_reads_as`], for a broken text that lacks words of the text as it was meant: `lost` takes
/// them out of the outline of that one's tree.
pub(crate) fn assert_reads_as_without(
    lost: impl FnOnce(&mut Vec<String>),
    entry: Entry,
    broken: &str,
    meant: &str,
    skipped: &[&str],
    expected: &[Diag],
) {
    let checked = check(entry, broken);
    assert_eq!(checked.diags, expected, "diagnostics for {broken:?}");
    let repaired = check(entry, meant);
    assert_eq!(repaired.diags, [], "diagnostics for {meant:?}");

    let errors: Vec<String> = checked
        .root()
        .descendants()
        .filter(|node| node.kind() == SyntaxKind::ERROR)
        .map(|node| node.text().to_string())
        .collect();
    assert_eq!(errors, skipped, "error nodes of {broken:?}");
    let mut whole = outline(&repaired.root());
    lost(&mut whole);
    pretty_assert(&outline(&checked.root()), &whole, broken);
}

/// Takes `word` out of the `nth` line of an outline that reads `line`, and returns that line's place.
pub(crate) fn lose(lines: &mut [String], nth: usize, line: &str, word: &str) -> usize {
    let mut found = (0..lines.len()).filter(|&at| lines[at].trim_start() == line);
    let at = found.nth(nth).expect("a line that has the word");
    let kept = lines[at].strip_suffix(word).expect("the word at its end");
    let has_another = kept.trim().contains(' ');
    lines[at] = if has_another { kept.trim_end() } else { kept }.to_owned();
    at
}

/// The whole tree of `node` but its trivia, on one line: a node is `KIND[…]`, a token its text.
pub(crate) fn shape(node: &SyntaxNode) -> String {
    let parts: Vec<String> = node
        .children_with_tokens()
        .filter_map(|element| match element {
            SyntaxElement::Node(node) => Some(shape(&node)),
            SyntaxElement::Token(token) if token.kind().is_trivia() => None,
            SyntaxElement::Token(token) => Some(token.text().to_owned()),
        })
        .collect();
    format!("{:?}[{}]", node.kind(), parts.join(" "))
}

/// Every node of the tree but its error nodes, one line each, with its names, numbers and
/// keywords: what's left out is what an open string or a wrong bracket changes, which are
/// brackets, commas, semicolons, arrows, quotes and the text between them.
pub(crate) fn outline(root: &SyntaxNode) -> Vec<String> {
    let mut lines = Vec::new();
    let mut open = vec![(root.clone(), 0usize)];
    while let Some((node, depth)) = open.pop() {
        let words: Vec<String> = node
            .children_with_tokens()
            .filter_map(|element| element.into_token())
            .filter(|token| !token.kind().is_trivia() && is_word(token.text()))
            .filter(|token| !is_string_text(token.kind()))
            .map(|token| token.text().to_owned())
            .collect();
        lines.push(format!(
            "{:indent$}{:?} {}",
            "",
            node.kind(),
            words.join(" "),
            indent = depth * 2
        ));
        let mut children: Vec<_> = node
            .children()
            .filter(|child| child.kind() != SyntaxKind::ERROR)
            .map(|child| (child, depth + 1))
            .collect();
        children.reverse();
        open.extend(children);
    }
    lines
}

/// Every node and token of `root` but its trivia and the `;` that a line break may stand for, one
/// line each.
pub(crate) fn without_trivia(root: &SyntaxNode) -> Vec<String> {
    root.descendants_with_tokens()
        .filter_map(|element| match element {
            SyntaxElement::Node(node) => {
                let depth = node.ancestors().count();
                Some(format!("{:depth$}{:?}", "", node.kind()))
            }
            SyntaxElement::Token(token) if token.kind().is_trivia() || token.text() == ";" => None,
            SyntaxElement::Token(token) => {
                let depth = token
                    .parent()
                    .map_or(0, |node| node.ancestors().count() + 1);
                Some(format!(
                    "{:depth$}{:?} {:?}",
                    "",
                    token.kind(),
                    token.text()
                ))
            }
        })
        .collect()
}

/// Asserts that `first` and `second` read the same on two lines as on one: right below, below an
/// empty line, and below a comment. None of them is an error.
#[track_caller]
pub(crate) fn assert_goes_on(entry: Entry, first: &str, second: &str) {
    let on_one_line = format!("{first} {second}\nend()\n");
    let whole = check(entry, &on_one_line);
    assert_eq!(whole.diags, [], "{on_one_line:?}");
    for between in ["\n", "\n  ", "\r\n\r\n  ", " <!-- a note -->\n  "] {
        let input = format!("{first}{between}{second}\nend()\n");
        let checked = check(entry, &input);
        assert_eq!(checked.diags, [], "{input:?}");
        assert_eq!(
            without_trivia(&checked.root()),
            without_trivia(&whole.root()),
            "{input:?} isn't read as {on_one_line:?}"
        );
    }
}

/// Whether a token is a name, a number, a keyword or an operator.
fn is_word(text: &str) -> bool {
    !matches!(text, "(" | ")" | "[" | "]" | "{" | "}" | "," | ";" | "=>")
}

fn is_string_text(kind: SyntaxKind) -> bool {
    matches!(
        kind,
        SyntaxKind::STRING_OPEN
            | SyntaxKind::STRING_TEXT
            | SyntaxKind::STRING_CLOSE
            | SyntaxKind::MULTILINE_STRING_OPEN
            | SyntaxKind::MULTILINE_STRING_CLOSE
            | SyntaxKind::BAD_STRING
    )
}

fn pretty_assert(broken: &[String], meant: &[String], input: &str) {
    assert!(
        broken == meant,
        "the tree of {input:?} isn't the tree of the text as it was meant\n--- meant\n{}\n--- \
         broken\n{}",
        meant.join("\n"),
        broken.join("\n")
    );
}
