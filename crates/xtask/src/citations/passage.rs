//! Splitting a file into the passages its citations stand in: a citation may be wrapped over two
//! lines of a comment, and no citation runs from one comment into another.

/// A run of a file's text that reads as one: a comment's lines up to a blank one, a paragraph of
/// a Markdown file, or a single line of anything else.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Passage {
    /// The text, one space for each line break, without the comment markers and without the
    /// backticks and `**` that set off a path or a title.
    pub(super) text: String,
    /// Whether it's words written for a reader, a comment or Markdown, and not code.
    pub(super) is_prose: bool,
    /// For each line, the offset in `text` where it starts, and its 1-based number in the file.
    starts: Vec<(usize, usize)>,
}

impl Passage {
    /// The 1-based line of the file that holds the byte at `offset` of the text.
    pub(super) fn line_at(&self, offset: usize) -> usize {
        let after = self.starts.partition_point(|&(start, _)| start <= offset);
        self.starts[after - 1].1
    }

    fn new(is_prose: bool) -> Self {
        Self {
            text: String::new(),
            is_prose,
            starts: Vec::new(),
        }
    }

    fn push_line(&mut self, words: &str, line: usize) {
        if !self.text.is_empty() {
            self.text.push(' ');
        }
        self.starts.push((self.text.len(), line));
        self.text.push_str(&plain(words));
    }
}

/// `text` without its backticks and `**`.
pub(super) fn plain(text: &str) -> String {
    text.replace('`', "").replace("**", "")
}

/// The passages of the file `rel_path`, whose text is `text`, in order; blank lines are in none.
pub(super) fn passages(rel_path: &str, text: &str) -> Vec<Passage> {
    let is_markdown = rel_path.ends_with(".md");
    let mut found: Vec<Passage> = Vec::new();
    // Whether the last passage found goes on with the next line of prose.
    let mut open = false;
    for (index, line) in text.lines().enumerate() {
        let line = line.trim();
        let prose = if is_markdown {
            Some(line)
        } else {
            comment_words(line)
        };
        if prose.unwrap_or(line).is_empty() {
            open = false;
            continue;
        }
        if !(open && prose.is_some()) {
            found.push(Passage::new(prose.is_some()));
        }
        open = prose.is_some();
        if let Some(passage) = found.last_mut() {
            passage.push_line(prose.unwrap_or(line), index + 1);
        }
    }
    found
}

/// The words of `line`, trimmed, when all of it is a comment: a Rust, grammar or JavaScript one,
/// or a TOML, YAML or shell one.
fn comment_words(line: &str) -> Option<&str> {
    if let Some(rest) = line.strip_prefix("//") {
        return Some(rest.trim_start_matches(['/', '!']).trim_start());
    }
    // `#[…]` and `#![…]` are Rust attributes.
    line.strip_prefix('#')
        .filter(|rest| !rest.starts_with(['[', '!']))
        .map(|rest| rest.trim_start_matches('#').trim_start())
}
