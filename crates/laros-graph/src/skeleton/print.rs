//! A skeleton as text, for `laros inspect` and the tests.

use std::fmt::{self, Write as _};

use crate::body_graph::PartKind;
use crate::facts::ElemSet;
use crate::print::{input, name_of, texts};

use super::keys::{Hole, PartSkeleton};
use super::model::{Handed, Insert, Inserted, SkeletonKind, SkeletonShape, Step, StepKind};

/// `Part match cart#0`. A step that has no second one beside it needs no number.
impl fmt::Display for Step {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (word, is_numbered) = match self.kind {
            StepKind::Use => ("Use", true),
            StepKind::Insert => ("Insert", true),
            StepKind::Children => ("Children", true),
            StepKind::Body => ("Body", false),
            StepKind::For => ("For", false),
            StepKind::If => ("If", false),
            StepKind::Arm => ("Arm", true),
            StepKind::Await => ("Await", false),
            StepKind::Boundary => ("Boundary", false),
            StepKind::Part => ("Part", true),
        };
        f.write_str(word)?;
        // `match add.status`: what a part is, and then what it tests.
        let own = usize::from(self.kind == StepKind::Part);
        for (at, name) in self.name.iter().enumerate() {
            let before = if at <= own { ' ' } else { '.' };
            write!(f, "{before}{name}")?;
        }
        if is_numbered {
            write!(f, "#{}", self.nth)?;
        }
        if self.is_keyed {
            f.write_str(" keyed")?;
        }
        Ok(())
    }
}

/// Writes out what each part of `shape` depends on by `skeleton`, what makes it ship by itself, and the reads that a
/// `Read(…)` in there names.
#[must_use]
pub fn print_keys(shape: &SkeletonShape, skeleton: &PartSkeleton) -> String {
    let hole = |hole: &Hole| match hole {
        Hole::Input(of) => input(of),
        Hole::Read(at) => {
            let callee = &skeleton.reads[*at as usize].callee;
            format!("Read({at} {})", name_of(callee))
        }
        Hole::Bound(at) => format!("Bound({at} {})", shape.bound[*at as usize].name),
        Hole::Cut(at) => format!("Cut({at} {})", shape.bound[*at as usize].name),
    };
    let line = |direct: Vec<String>, via_arg: &ElemSet<Hole>| {
        let mut line = direct.join(", ");
        if line.is_empty() {
            line.push_str("none");
        }
        if !via_arg.is_empty() {
            let _ = write!(line, "; via_arg {}", texts(via_arg, hole).join(", "));
        }
        line
    };
    let mut out = String::new();
    for (at, read) in skeleton.reads.iter().enumerate() {
        let key = line(texts(&read.function, input), &read.argument);
        let _ = writeln!(out, "read {at:>3}  {}  {key}", name_of(&read.callee));
    }
    for (at, (shape, part)) in shape.parts.iter().zip(&skeleton.parts).enumerate() {
        let own = shape.steps.last().map(Step::to_string).unwrap_or_default();
        let key = line(texts(&part.key.direct, hole), &part.key.via_arg);
        let shows = if part.is_read { "  (a read)" } else { "" };
        let _ = write!(out, "key  {at:>3}  {own}{shows}  {key}");
        for reason in &part.reasons {
            let _ = write!(out, "  +{reason:?}");
        }
        out.push('\n');
    }
    out
}

/// Writes out `shape`: what it takes and what it requires, then a line for each part, with the part that it's in, the prop
/// of a component that it fills, and the steps from there.
#[must_use]
pub fn print_shape(shape: &SkeletonShape) -> String {
    let mut out = String::new();
    let takes = |root: usize| {
        let bound = shape.bound.iter().filter(|it| it.root as usize == root);
        let names: Vec<&str> = bound.map(|it| it.name.as_str()).collect();
        names.join(", ")
    };
    let requires: Vec<&str> = shape.gate.iter().map(|it| it.name()).collect();
    for (word, names) in [("takes", takes(0)), ("requires", requires.join(", "))] {
        if !names.is_empty() {
            let _ = writeln!(out, "{word}  {names}");
        }
    }
    for (at, part) in shape.parts.iter().enumerate() {
        let kind = match part.kind {
            SkeletonKind::Root => "root",
            SkeletonKind::Await(_) => "await",
            SkeletonKind::Part(PartKind::Element) => "element",
            SkeletonKind::Part(PartKind::If) => "if",
            SkeletonKind::Part(PartKind::For) => "for",
            SkeletonKind::Part(PartKind::Match) => "match",
            SkeletonKind::Part(PartKind::Text) => "text",
            SkeletonKind::Part(PartKind::Insertion) => "insertion",
            SkeletonKind::Part(PartKind::Use) => "use",
            SkeletonKind::Part(PartKind::Boundary) => "boundary",
        };
        let parent = part
            .parent
            .map_or_else(String::new, |it| format!("in {it}"));
        let fills = part.fills.iter().map(|prop| format!("{prop}: "));
        let fills: String = fills.collect();
        let steps: Vec<String> = part.steps.iter().map(Step::to_string).collect();
        let steps = steps.join(" › ");
        let is_opaque = |it: &Insert| it.part as usize == at && it.value == Inserted::Opaque;
        let passed = shape.uses.iter().filter(|it| it.part as usize == at);
        let passed = passed.flat_map(|it| &it.passed).map(|it| {
            let value = match it.value {
                Handed::Bound(at) => shape.bound[at as usize].name.to_string(),
                Handed::Body(root) => format!("body {root}"),
            };
            format!("  {}={value}", it.prop)
        });
        let passed: String = passed.collect();
        let opaque = if shape.inserts.iter().any(is_opaque) {
            "  (made when it runs)"
        } else {
            ""
        };
        // What the first one takes stands above all parts.
        let params = Some(takes(at)).filter(|it| at > 0 && !it.is_empty());
        let params = params.map_or_else(String::new, |it| format!("  takes {it}"));
        let _ = writeln!(
            out,
            "{at:>3}  {kind:<9} {parent:<6}  {fills}{steps}{params}{passed}{opaque}"
        );
    }
    out
}
