//! JavaScript's `new` before a class that Laros has something else for, like `new Date()` or
//! `new Set(tags)` (API reference → 3.10 JavaScript globals and what replaces them). "Call the class's
//! name" would name a class that Laros has none of, or a call that means something else there:
//! `Set(tags)` is a set with one list in it. So the error says what to write for the class.
//!
//! **The name of a global of JavaScript's is looked up**, as the table of words has a row for each, which is
//! the line's error: `new` gives way to it. The name of any other class is part of the error about the
//! `new`, in one error node with it, so it gives no second one. What's in its `( )` is read as in any
//! call. A name that the file declares or imports is the file's own (Language specification → Modules
//! → Replaced JavaScript built-ins, rule 2), and is called as any class is. **A record that the file
//! declares is never called**: it's written out as `Todo { … }`, or by its name alone when it has no
//! fields (Language specification → Expressions → Type names as values).
//!
//! The lists, the sets and the maps of C# and Java are here too where they're made with no items: `new
//! List<string>()`, `new ArrayList<>()`, `new Dictionary<string, int>()` and `new int[2]`. [Those with
//! items](super::new_list) are read as what they hold.

use laros_base::{TextRange, TextSize};
use laros_diagnostics::{Arg, Code, NoteId, messages::S149};

use crate::SyntaxKind;
use crate::lexer::range_usize;
use crate::parser::ahead::code_at;
use crate::parser::expr::atoms::parse_path_expr;
use crate::parser::expr::called_class::{
    after_type_args, has_fields_behind, parse_uncalled_type_args,
};
use crate::parser::expr::code_to_write::{LEFT_OUT, write_whole_in_advice};
use crate::parser::expr::foreign_infix::write_instead;
use crate::parser::expr::foreign_ops::{PrefixWord, prefix_word_at};
use crate::parser::expr::made_with::{Made, code_instead, only_spread, params_of};
use crate::parser::expr::new_list::Collection;
use crate::parser::expr::own_names::{OwnName, own_name};
use crate::parser::expr::postfix::parse_postfix_chain;
use crate::parser::foreign::type_in_laros;
use crate::parser::parts::end_of_brackets;
use crate::parser::{CompletedMarker, Parser, note};
use crate::replaced_globals::{Replacement, replaced_js_global};

/// What to write for a class.
#[derive(Debug)]
enum Instead<'a> {
    /// Told already, with nothing of what the object is made with.
    Told(Arg),
    /// The code for what `class` is made with. It's written out once that was read.
    Code {
        class: &'a str,
        made: Option<Made<'a>>,
    },
}

/// A class behind the `new` at the cursor that isn't called in Laros.
#[derive(Debug)]
pub(super) struct ReplacedClass<'a> {
    instead: Instead<'a>,
    /// The parameters of the function that a promise is made with. The function goes with the
    /// promise, so nothing is said of them.
    params: Option<TextRange>,
    /// Where the `...` of a list with nothing else in it starts: what to write has none.
    spread: Option<TextSize>,
    /// The types of its items are part of the mistake, as what to write has them as Laros does, or not at
    /// all.
    drops_type_args: bool,
    /// Whether its name has a row in the table of words.
    has_a_row: bool,
}

/// The class behind the `new` at the cursor, if it's a record of the file's own, or if Laros has
/// something else for it and it isn't the file's own.
pub(super) fn replaced_class_at<'a>(p: &mut Parser<'a>) -> Option<ReplacedClass<'a>> {
    if prefix_word_at(p) != Some(PrefixWord::New) {
        return None;
    }
    let range = p.nth_range(1);
    if at_sized_array(p, range) {
        return Some(ReplacedClass::advising(use_instead(note(
            NoteId::UseListOrSet,
        ))));
    }
    if p.nth(1) != SyntaxKind::NAME {
        return None;
    }
    let text = p.text();
    let name = &text[range];
    let end = usize::from(range.end());
    let member = member_at(p, end);
    let own = own_name(p, name);
    // `new Todo { title: "a" }` has its fields written out.
    if let Some(OwnName::Record { has_fields }) = own
        && member.is_none()
        && after_type_args(p, end).kind != SyntaxKind::L_BRACE
        && !has_fields_behind(p, end)
    {
        let fields = if has_fields { " { … }" } else { "" };
        let record = format!("{name}{fields}");
        return Some(ReplacedClass::advising(write_instead(&record)));
    }
    // `ArrayList` is C#'s and Java's `List`. JavaScript's `Array` takes other arguments.
    let class = match Collection::of_class(p, name) {
        Some(Collection::List) if name != "Array" => "List",
        Some(Collection::Set) => "Set",
        Some(Collection::Map) => "Map",
        _ => name,
    };
    let is_laros_class = matches!(class, "Map" | "Set" | "List");
    let replacement = if class == "List" {
        Some(Replacement::Use(NoteId::UseListOrSet))
    } else {
        replaced_js_global(name, member)
    };
    // A class's name starts uppercase: `new fetch()` is no code of JavaScript's.
    if !(is_laros_class || replacement.is_some())
        || !name.starts_with(|c: char| c.is_ascii_uppercase())
        || own.is_some()
    {
        return None;
    }
    let mut made = Made::after_name(p, end);
    let is_named_otherwise = class != name;
    if let Some(made) = made.as_mut().filter(|_| is_named_otherwise) {
        made.write_types_in_laros(p, range);
    }
    if class == "Map" && is_named_otherwise {
        // `Map.from` takes a list of entries, and another language's class another map.
        made = made.filter(|made| made.is_empty(p));
        if let Some(made) = &mut made {
            made.args.clear(); // how many entries it has room for
        }
    }
    let params = made
        .as_ref()
        .filter(|_| name == "Promise")
        .and_then(|made| made.args.first().copied())
        .and_then(|function| params_of(p, function));
    let spread = made
        .as_ref()
        .filter(|_| is_laros_class)
        .and_then(|made| only_spread(p, made));
    let has_code = code_instead(p, class, made.as_ref()).is_some();
    let instead = match replacement {
        _ if has_code => Instead::Code { class, made },
        Some(Replacement::Use(instead)) => Instead::Told(use_instead(note(instead))),
        Some(Replacement::UseMember(instead)) => {
            let member = Arg::Text(member.unwrap_or_default().into());
            Instead::Told(use_instead(Arg::Note(instead, [member].into())))
        }
        Some(Replacement::Nothing) => {
            let name = Arg::Text(name.into());
            Instead::Told(Arg::Note(NoteId::WriteItWithout, [name].into()))
        }
        None => return None,
    };
    Some(ReplacedClass {
        instead,
        params,
        spread,
        drops_type_args: is_named_otherwise,
        has_a_row: !has_code && !is_laros_class,
    })
}

/// Whether an array of a size stands behind the `new` at the cursor, `int[2]`, whose type is at `ty`. With
/// a `(` behind it, `new classes[0](1)` calls JavaScript's class in a list.
fn at_sized_array(p: &mut Parser<'_>, ty: TextRange) -> bool {
    let text = &p.text()[ty];
    let is_type = text.starts_with(|c: char| c.is_ascii_uppercase())
        || p.nth(1).is_reserved_keyword()
        || type_in_laros(text).is_some();
    let open = code_at(p, ty.end().into());
    if !is_type || open.kind != SyntaxKind::L_BRACKET || open.break_before {
        return false;
    }
    let is_empty = code_at(p, open.end).kind == SyntaxKind::R_BRACKET;
    let end = end_of_brackets(p, open.start);
    !is_empty && end.is_some_and(|end| code_at(p, end).kind != SyntaxKind::L_PAREN)
}

fn use_instead(instead: Arg) -> Arg {
    Arg::Note(NoteId::UseInstead, [instead].into())
}

/// The name after the `.` at byte `at`, if one stands there: `NumberFormat` of `Intl.NumberFormat`.
fn member_at<'a>(p: &Parser<'a>, at: usize) -> Option<&'a str> {
    let dot = code_at(p, at);
    let name = code_at(p, dot.end);
    (dot.kind == SyntaxKind::DOT && name.kind == SyntaxKind::NAME)
        .then(|| &p.text()[name.start..name.end])
}

impl ReplacedClass<'_> {
    /// One of which only what to write is said.
    const fn advising(advice: Arg) -> Self {
        Self {
            instead: Instead::Told(advice),
            params: None,
            spread: None,
            drops_type_args: true,
            has_a_row: false,
        }
    }

    /// Reads the `new` at the cursor, the class's name, and what goes on after them.
    pub(super) fn parse(self, p: &mut Parser<'_>) -> CompletedMarker {
        let from = p.checkpoint();
        let word = p.current_range();
        let m = p.start();
        p.bump(); // `new`
        let class = if self.has_a_row {
            m.complete(p, SyntaxKind::ERROR);
            parse_path_expr(p)
        } else {
            p.bump(); // the class's name
            if self.drops_type_args && p.at(SyntaxKind::LT) {
                p.skip_type_args();
            }
            m.complete(p, SyntaxKind::ERROR)
        };
        let class = parse_uncalled_type_args(p, class);
        let value = parse_postfix_chain(p, class);
        let advice = match self.instead {
            Instead::Told(advice) => advice,
            Instead::Code { class, made } => {
                let code = code_instead(p, class, made.as_ref());
                let code = code.unwrap_or_else(|| LEFT_OUT.to_owned());
                if let Some(made) = made {
                    let whole = range_usize(word.start().into(), made.end);
                    write_whole_in_advice(p, whole, word, &code);
                }
                write_instead(&code)
            }
        };
        p.error_at(
            S149 {
                word: p.quote(word),
                fix: advice,
            },
            word,
        );
        p.make_part_of_error(self.params);
        if let Some(dots) = self.spread {
            p.drop_as_said(from, Code::S068, dots);
        }
        value
    }
}
