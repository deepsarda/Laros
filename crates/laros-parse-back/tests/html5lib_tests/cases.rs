//! The files of the suite: each case is a text, the element it stands in if it's no whole page, and its tree.

use std::fs;
use std::path::Path;

use laros_parse_back::html::{Context, NodeId, NodeKind, Tree};

/// A node on a line: how deep it stands, and what it is, as the suite writes it.
pub(crate) type Line = (usize, String);

#[derive(Debug)]
pub(crate) struct Case {
    /// The file, and the line where its text begins, like `tests1.dat:2`.
    pub(crate) name: String,
    pub(crate) text: String,
    /// The element that the text stands in, like `td` or `svg path`.
    around: Option<String>,
    /// Whether it's about a browser that runs no scripts.
    pub(crate) is_without_scripts: bool,
    pub(crate) tree: Vec<Line>,
}

impl Case {
    pub(crate) fn context(&self) -> Context<'_> {
        let Some(around) = &self.around else {
            return Context::Document;
        };
        match around.split_once(' ') {
            Some(("svg", name)) => Context::Svg(name),
            Some(("math", name)) => Context::MathMl(name),
            Some(_) => panic!("{}: an element of neither kind: {around}", self.name),
            None => Context::Html(around),
        }
    }
}

/// Every case of the suite, in the order of the files' names.
pub(crate) fn all_cases(suite: &Path) -> Vec<Case> {
    let files = fs::read_dir(suite.join("tree-construction")).expect("the suite's folder");
    let mut files: Vec<_> = files.map(|file| file.expect("a file").path()).collect();
    files.sort();
    files.iter().flat_map(|file| cases_of(file)).collect()
}

fn cases_of(file: &Path) -> Vec<Case> {
    let name = file.file_name().expect("a name").to_string_lossy();
    let text = fs::read_to_string(file).expect("the suite is UTF-8");
    let cases = text.strip_prefix("#data\n").expect("a case at the start");
    let mut line = 2;
    let read = cases
        .trim_end_matches('\n')
        .split("\n\n#data\n")
        .map(|case| {
            let name = format!("{name}:{line}");
            line += case.matches('\n').count() + 3;
            read_case(name, case)
        });
    read.collect()
}

fn read_case(name: String, case: &str) -> Case {
    // The text can be empty, and so can the list of errors.
    let case = format!("\n{case}\n");
    let (text, rest) = case.split_once("\n#errors\n").expect("the errors");
    let rest = format!("\n{rest}");
    let (above, tree) = rest.split_once("\n#document\n").expect("the tree");
    let mut above = above.lines();
    let is_without_scripts = above.clone().any(|line| line == "#script-off");
    let around = above
        .find(|line| *line == "#document-fragment")
        .and_then(|_| above.next());
    Case {
        name,
        text: text.strip_prefix('\n').unwrap_or_default().to_owned(),
        around: around.map(str::to_owned),
        is_without_scripts,
        tree: lines_of(tree),
    }
}

/// The tree of a case, without what the check's own tree doesn't have: the doctype, the attributes, the line above the
/// content of a `<template>`, and the copy of the chosen option in a `<selectedcontent>`.
fn lines_of(tree: &str) -> Vec<Line> {
    let mut nodes: Vec<Line> = Vec::new();
    for line in tree.trim_end_matches('\n').split('\n') {
        if let Some(node) = line.strip_prefix("| ") {
            let inside = node.trim_start_matches(' ');
            nodes.push(((node.len() - inside.len()) / 2, inside.to_owned()));
        } else {
            // A text with a line break in it.
            let (_, text) = nodes.last_mut().expect("the start of the text");
            *text += "\n";
            *text += line;
        }
    }

    let mut kept = Vec::new();
    // How deep the elements around stand that hold something that isn't kept, and whether it's all they hold.
    let mut around: Vec<(usize, bool)> = Vec::new();
    for (depth, node) in nodes {
        while around.last().is_some_and(|(above, _)| *above >= depth) {
            around.pop();
        }
        let is_dropped = around.iter().any(|(_, drops_all)| *drops_all);
        // An attribute stands on a line of its own too, like `class="a"`, or like `<=""` in one case.
        let is_node = match node.as_bytes()[0] {
            b'<' => node.ends_with('>') && !node.starts_with("<!DOCTYPE"),
            first => first == b'"',
        };
        if is_node && !is_dropped {
            kept.push((depth - around.len(), node.clone()));
        }
        if node == "content" || node == "<selectedcontent>" {
            around.push((depth, node != "content"));
        }
    }
    kept
}

/// A tree of ours as the suite writes it.
pub(crate) fn printed(tree: &Tree, is_page: bool) -> Vec<Line> {
    let mut lines = Vec::new();
    if is_page {
        print(tree, Tree::DOCUMENT, 0, &mut lines);
    } else {
        // Around a part of a page the parser puts an `<html>` that isn't the page's.
        for &root in tree.children(Tree::DOCUMENT) {
            print(tree, root, 0, &mut lines);
        }
    }
    lines
}

fn print(tree: &Tree, parent: NodeId, depth: usize, out: &mut Vec<Line>) {
    for &node in tree.children(parent) {
        let line = match tree.kind(node) {
            NodeKind::Element(element) => {
                let kind = match element.namespace() {
                    "http://www.w3.org/1999/xhtml" => "",
                    "http://www.w3.org/2000/svg" => "svg ",
                    "http://www.w3.org/1998/Math/MathML" => "math ",
                    other => panic!("an element of {other}"),
                };
                format!("<{kind}{}>", element.name())
            }
            NodeKind::Text(text) => format!("\"{text}\""),
            NodeKind::Comment(text) => format!("<!-- {text} -->"),
            NodeKind::Document => panic!("a document inside of the page"),
        };
        out.push((depth, line));
        print(tree, node, depth + 1, out);
    }
}
