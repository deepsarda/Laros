//! Which parser entry an example is parsed under, read from the example's own text.
//!
//! The spec's rule (Language specification → How to read this specification → Marks and
//! examples): **a fence holds one file, or one fragment**, and a fragment is what stands inside
//! a body, the arms of a `match`, a tag's content, or the entries of the config block. Its
//! compiler tests parse a fragment with the parser's four test-only entries (Compiler → 10. The
//! front end → Its method; Compiler → 19. The tools built on the compiler → The compiler's own
//! tests).
//!
//! The entry is decided by the example's own text, by the first row of this table that fits
//! its first code (what follows its leading comments and blank lines), and never by trying
//! entries until one accepts: the content entry reads any words as text, so trying it would
//! hide every syntax error of a fence that is really a body.
//!
//! | The first code | Entry |
//! | --- | --- |
//! | `@if`, `@else`, `@for`, `@match`, `@catch` or `@{` | a tag's content |
//! | `import`, `export`, `expose`, `function`, or a declaration word (`page`, `record`, `config`, …), after any attributes | a file |
//! | a first line `Pattern => …`: a `=>` outside brackets, with no `=` before it, not after `(` or `return` | a `match`'s arms |
//! | a lowercase name then `:`, or then `{` (but `effect`, `head` and `style`, which a body holds) | the config block's entries |
//! | anything else: a declaration with a type, `mut`, `if`, a call, a tag | a body's statements, unless an unindented line outside comments, strings and brackets starts a declaration only a file holds (a declaration word, `import`, `export` or `expose`): then a file, as `Type name = value` is a file's constant too |

/// The parser entry an example is parsed under.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Entry {
    /// A whole file.
    File,
    /// A body's statements.
    Body,
    /// A `match`'s arms.
    MatchArms,
    /// A tag's content.
    Content,
    /// The config block's entries.
    ConfigEntries,
}

impl Entry {
    /// Every entry, in the order reports list them.
    pub const ALL: [Self; 5] = [
        Self::File,
        Self::Body,
        Self::MatchArms,
        Self::Content,
        Self::ConfigEntries,
    ];

    /// How a report names the entry.
    pub const fn name(self) -> &'static str {
        match self {
            Self::File => "file",
            Self::Body => "body",
            Self::MatchArms => "match arms",
            Self::Content => "content",
            Self::ConfigEntries => "config entries",
        }
    }
}

/// The words that start a declaration at a file's top level, and only there: the parser's
/// list of declaration words (Language specification → Lexical structure → Keywords →
/// Contextual keywords), with the reserved words that start a file item.
const FILE_WORDS: &[&str] = &[
    "import",
    "export",
    "expose",
    "function",
    "component",
    "page",
    "layout",
    "store",
    "record",
    "union",
    "newtype",
    "interface",
    "impl",
    "collection",
    "tag",
    "session",
    "cookie",
    "metric",
    "config",
    "tokens",
    "theme",
    "test",
    "messages",
];

/// The `@` words of markup content (Language specification → Markup → Modes → Back to code
/// with @).
const CONTENT_AT_WORDS: &[&str] = &["if", "else", "for", "match", "catch"];

/// The lowercase words a body's statement starts with, before a `{`: a body's own blocks,
/// never a config entry.
const BODY_BLOCK_WORDS: &[&str] = &["effect", "head", "style"];

/// The entry `code`, one example's text, is parsed under.
pub fn choose_entry(code: &str) -> Entry {
    let at = skip_trivia(code, 0);
    let rest = &code[at..];
    let item = match rest.strip_prefix('@') {
        Some(after_at) if after_at.starts_with('{') => return Entry::Content,
        Some(after_at) if CONTENT_AT_WORDS.contains(&word_at(after_at)) => return Entry::Content,
        // Attributes, then what they're on: a file's declaration, or a body's.
        Some(_) => skip_trivia(code, skip_attributes(code, at)),
        None if starts_file_item(rest) => return Entry::File,
        None => {
            let line = rest.lines().next().unwrap_or_default();
            if is_arm_line(line) {
                return Entry::MatchArms;
            }
            if is_config_entry_line(line) {
                return Entry::ConfigEntries;
            }
            at
        }
    };
    if starts_file_item(&code[item..]) || has_unindented_file_only_item(code) {
        Entry::File
    } else {
        Entry::Body
    }
}

/// Whether `text` starts with a word that starts a file item: one of [`FILE_WORDS`], not
/// followed on its line by what continues a setup statement (`page.title = "x"`,
/// `config(…)`), as the parser reads a declaration word, or by a config entry's `:`.
fn starts_file_item(text: &str) -> bool {
    let word = word_at(text);
    if !FILE_WORDS.contains(&word) {
        return false;
    }
    let after = text[word.len()..].trim_start_matches([' ', '\t']);
    let continues = after.starts_with(['.', '(', '[', ':'])
        || after.starts_with("?.")
        || (after.starts_with('=') && !after.starts_with("=="));
    !continues
}

/// Whether a line of `code` that starts unindented, outside comments, strings and brackets,
/// starts a declaration only a file holds: a file item but `function`, which a body declares
/// too.
fn has_unindented_file_only_item(code: &str) -> bool {
    let bytes = code.as_bytes();
    let mut bracket_depth = 0usize;
    let mut line_start = true;
    let mut i = 0usize;
    while i < bytes.len() {
        if line_start && bracket_depth == 0 {
            let line = &code[i..];
            if word_at(line) != "function" && starts_file_item(line) {
                return true;
            }
        }
        line_start = bytes[i] == b'\n';
        match bytes[i] {
            b'"' => {
                i = skip_string(bytes, i);
                continue;
            }
            b'<' if bytes[i..].starts_with(b"<!--") => {
                i = skip_comment(bytes, i);
                continue;
            }
            b'(' | b'[' | b'{' => bracket_depth += 1,
            b')' | b']' | b'}' => bracket_depth = bracket_depth.saturating_sub(1),
            _ => {}
        }
        i += 1;
    }
    false
}

/// Whether `line`, an example's first line of code, is a `match` arm: a `=>` outside brackets
/// and strings, with no assignment's `=` before it, on a line that starts neither a lambda
/// (`(`) nor a `return` of one.
fn is_arm_line(line: &str) -> bool {
    if line.starts_with('(') || word_at(line) == "return" {
        return false;
    }
    let bytes = line.as_bytes();
    let mut depth = 0usize;
    let mut i = 0usize;
    while i < bytes.len() {
        match bytes[i] {
            b'"' => {
                i = skip_string(bytes, i);
                continue;
            }
            b'<' if bytes[i..].starts_with(b"<!--") => return false,
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => depth = depth.saturating_sub(1),
            b'=' if depth == 0 => {
                if bytes.get(i + 1) == Some(&b'>') {
                    return true;
                }
                let joined_before = i > 0 && matches!(bytes[i - 1], b'=' | b'!' | b'<' | b'>');
                let joined_after = bytes.get(i + 1) == Some(&b'=');
                if !joined_before && !joined_after {
                    // An assignment or a declaration's `=`: a `=>` after it is a lambda's.
                    return false;
                }
                if joined_after {
                    i += 1;
                }
            }
            _ => {}
        }
        i += 1;
    }
    false
}

/// Whether `line`, an example's first line of code, is a config entry: a lowercase name, then
/// `:` or a `{` that opens a nested block of entries.
fn is_config_entry_line(line: &str) -> bool {
    let word = word_at(line);
    if !word.starts_with(|c: char| c.is_ascii_lowercase()) {
        return false;
    }
    let after = line[word.len()..].trim_start_matches([' ', '\t']);
    after.starts_with(':') || (after.starts_with('{') && !BODY_BLOCK_WORDS.contains(&word))
}

/// The name at the start of `text`: ASCII letters, digits and `_`, not starting with a digit.
/// Empty when `text` doesn't start with one.
fn word_at(text: &str) -> &str {
    let len = text
        .bytes()
        .take_while(|b| b.is_ascii_alphanumeric() || *b == b'_')
        .count();
    let word = &text[..len];
    if word.starts_with(|c: char| c.is_ascii_digit()) {
        ""
    } else {
        word
    }
}

/// The offset of the first byte from `at` that isn't whitespace or inside a `<!-- -->` comment.
fn skip_trivia(code: &str, mut at: usize) -> usize {
    let bytes = code.as_bytes();
    loop {
        while at < bytes.len() && bytes[at].is_ascii_whitespace() {
            at += 1;
        }
        if !bytes[at..].starts_with(b"<!--") {
            return at;
        }
        at = skip_comment(bytes, at);
    }
}

/// The offset after the comment opening at `open` (comments nest, as Laros reads them); the end
/// of `bytes` when it never closes.
fn skip_comment(bytes: &[u8], open: usize) -> usize {
    let mut depth = 0usize;
    let mut at = open;
    while at < bytes.len() {
        if bytes[at..].starts_with(b"<!--") {
            depth += 1;
            at += 4;
        } else if bytes[at..].starts_with(b"-->") {
            depth -= 1;
            at += 3;
            if depth == 0 {
                break;
            }
        } else {
            at += 1;
        }
    }
    at
}

/// The offset after the attributes that start at `at`: each `@name`, with its arguments in
/// parentheses when it has them, and the trivia between them.
fn skip_attributes(code: &str, mut at: usize) -> usize {
    let bytes = code.as_bytes();
    while code[at..].starts_with('@') {
        at += 1 + word_at(&code[at + 1..]).len();
        if bytes.get(at) == Some(&b'(') {
            at = skip_parens(bytes, at);
        }
        let next = skip_trivia(code, at);
        if !code[next..].starts_with('@') {
            return at;
        }
        at = next;
    }
    at
}

/// The offset after the parenthesized group opening at `open`, strings skipped; the end of
/// `bytes` when it never closes.
fn skip_parens(bytes: &[u8], open: usize) -> usize {
    let mut depth = 0usize;
    let mut i = open;
    while i < bytes.len() {
        match bytes[i] {
            b'"' => {
                i = skip_string(bytes, i);
                continue;
            }
            b'(' => depth += 1,
            b')' => {
                depth -= 1;
                if depth == 0 {
                    return i + 1;
                }
            }
            _ => {}
        }
        i += 1;
    }
    bytes.len()
}

/// What stands around a place inside a string.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum StringPart {
    /// The text of a `"…"` string, which stands on one line.
    Line,
    /// The text of a `"""…"""` string, which spans lines.
    Lines,
    /// The code of an `@{ }`, or of braces inside one, which stands on one line.
    Code,
}

/// The offset after the string opening at `open`, a `"…"` or a `"""…"""`, as Laros reads one
/// (Language specification → Lexical structure → Literals → Strings): a `\` escapes the
/// character after it, and an `@{ }` holds code, whose own strings, holes and comments end
/// nothing around them. A line break ends the holes and the one-line strings still open on its
/// line, so one left open ends there; a `"""` left open runs to the end of `bytes`.
fn skip_string(bytes: &[u8], open: usize) -> usize {
    let (part, mut at) = open_string(bytes, open);
    let mut parts = vec![part];
    while at < bytes.len() {
        if bytes[at] == b'\n' {
            while parts.last().is_some_and(|&part| part != StringPart::Lines) {
                parts.pop();
            }
        }
        let Some(&part) = parts.last() else {
            return at;
        };
        let rest = &bytes[at..];
        match (part, rest[0]) {
            (StringPart::Code, b'"') => {
                let (part, after) = open_string(bytes, at);
                parts.push(part);
                at = after;
            }
            (StringPart::Code, b'<') if rest.starts_with(b"<!--") => at = skip_comment(bytes, at),
            (StringPart::Code, b'{') => {
                parts.push(StringPart::Code);
                at += 1;
            }
            (StringPart::Code, b'}') | (StringPart::Line, b'"') => {
                parts.pop();
                at += 1;
            }
            (StringPart::Lines, b'"') if rest.starts_with(b"\"\"\"") => {
                parts.pop();
                at += 3;
            }
            // A line break is never escaped: a one-line string ends there all the same.
            (StringPart::Line | StringPart::Lines, b'\\') if rest.get(1) != Some(&b'\n') => at += 2,
            // JavaScript's `${` opens code here too, in an example of what's wrong.
            (StringPart::Line | StringPart::Lines, b'@' | b'$') if rest.get(1) == Some(&b'{') => {
                parts.push(StringPart::Code);
                at += 2;
            }
            _ => at += 1,
        }
    }
    bytes.len()
}

/// Which kind of string opens at `at`, a `"`, and the offset where its text starts.
fn open_string(bytes: &[u8], at: usize) -> (StringPart, usize) {
    if bytes[at..].starts_with(b"\"\"\"") {
        (StringPart::Lines, at + 3)
    } else {
        (StringPart::Line, at + 1)
    }
}
