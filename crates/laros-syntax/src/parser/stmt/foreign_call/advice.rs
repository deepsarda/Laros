//! What to write for a declaration that a function of React's gives the value of.

use laros_base::TextRange;
use laros_diagnostics::{Arg, NoteId};

use crate::SyntaxKind;
use crate::lexer::range_usize;
use crate::name_case::{name_of_value, right_name};
use crate::parser::ahead::{Ahead, code_at};
use crate::parser::decls::{UNTOLD, type_given_by};
use crate::parser::foreign::{is_element, written_in};
use crate::parser::parts::{end_of_brackets, end_of_part, type_of_field};
use crate::parser::stmt::foreign_call::require::import_for;
use crate::parser::stmt::foreign_call::state::{
    State, argument_at, lambda_body, value_in_laros_at,
};
use crate::parser::stmt::foreign_call::{
    Declared, ForeignCall, ForeignValue, Function, ValueInWords, WithGivenValue, WithoutValue,
};
use crate::parser::{Parser, note};

/// The one error for a declaration.
#[derive(Debug)]
pub(super) struct Advice {
    /// Where it stands, at the word it quotes.
    pub(super) at: TextRange,
    pub(super) instead: Arg,
    /// The value that it writes out as Laros does, so there's no error for how that's written.
    pub(super) copied: Option<TextRange>,
}

/// The form of a declaration in Laros.
#[derive(Debug)]
pub(in crate::parser::stmt) struct Form {
    /// The declaration that stands for it.
    pub(in crate::parser::stmt) written: String,
    pub(super) says: Says,
    /// The value that's copied into it.
    pub(in crate::parser::stmt) copied: Option<TextRange>,
}

/// What an error says beside a declaration's form.
#[derive(Debug)]
pub(super) enum Says {
    Nothing,
    /// How a use of what's declared is written, and how React has it.
    Uses {
        new: String,
        old: String,
    },
    /// Where an `import` stands.
    AtTheTop,
    /// What the form is, which is an example of it.
    What(NoteId),
    /// That it needs a type, and has this value.
    TypeAndValue(String),
}

impl Form {
    fn into_advice(self) -> Arg {
        match self.says {
            Says::Nothing => written_in(NoteId::WriteType, self.written),
            Says::Uses { new, old } => {
                let texts = [self.written, new, old].map(|text| Arg::Text(text.into()));
                Arg::Note(NoteId::WriteItAndItsUses, texts.into())
            }
            Says::AtTheTop => written_in(NoteId::WriteAtTheTop, self.written),
            Says::What(what) => {
                let args = [note(what), Arg::Text(self.written.into())];
                Arg::Note(NoteId::WriteOneLike, args.into())
            }
            Says::TypeAndValue(value) => {
                let args = [value, self.written].map(|text| Arg::Text(text.into()));
                Arg::Note(NoteId::WriteItsTypeAndValue, args.into())
            }
        }
    }
}

/// The form of `declaration` in Laros, where the code tells all of it.
pub(in crate::parser::stmt) fn form_of<'a>(
    p: &mut Parser<'a>,
    declaration: &ForeignValue<'a>,
) -> Option<Form> {
    match declaration {
        ForeignValue::OfAnotherForm(declaration) => another_form_of(p, declaration),
        ForeignValue::Given(declaration) => Some(with_value(p, declaration)),
        ForeignValue::Nothing(_) | ForeignValue::InWords(_) => None,
    }
}

fn another_form_of<'a>(p: &mut Parser<'a>, declaration: &ForeignCall<'a>) -> Option<Form> {
    match declaration.function {
        Function::UseState | Function::UseReducer => state(p, declaration),
        Function::UseRef | Function::Ref => kept_value(p, declaration),
        Function::UseMemo | Function::Derived => derived(p, declaration),
        Function::CreateContext => store(declaration),
        Function::Require => import_for(p, declaration),
        // One that's given a lambda is a function of the program's own, which is read as such.
        Function::UseCallback | Function::UseContext => None,
    }
}

/// The error for `declaration`. It stands at the `const` and writes out all of the declaration in
/// Laros. Where the code doesn't tell that, or there's none to write, it says what Laros has for the
/// function, and stands at the function unless Laros has a word of that name.
pub(super) fn advice_for<'a>(p: &mut Parser<'a>, declaration: &ForeignValue<'a>) -> Advice {
    let form = match declaration {
        ForeignValue::OfAnotherForm(declaration) => match another_form_of(p, declaration) {
            Some(form) => form,
            None => return in_words(p, declaration),
        },
        ForeignValue::Given(declaration) => with_value(p, declaration),
        ForeignValue::Nothing(WithoutValue {
            statement, called, ..
        }) => {
            let statement = note(statement.in_laros());
            return Advice {
                at: called.name,
                instead: Arg::Note(NoteId::WriteOnlyItsStatement, [statement].into()),
                copied: None,
            };
        }
        ForeignValue::InWords(ValueInWords {
            words,
            name,
            ty,
            instead,
            ..
        }) => {
            let ty = ty.and_then(|ty| type_of_field(p, ty, name));
            let ty = ty.map_or_else(|| UNTOLD.to_owned(), |(ty, _)| ty);
            let declared = format!("{words}{ty} {}", name_of_value(name));
            let args = [Arg::Text(declared.into()), note(*instead)];
            return Advice {
                at: p.current_range(),
                instead: Arg::Note(NoteId::WriteItsTypeAndUse, args.into()),
                copied: None,
            };
        }
    };
    Advice {
        at: p.current_range(),
        copied: form.copied,
        instead: form.into_advice(),
    }
}

/// [`advice_for`] a `declaration` whose code doesn't tell its form in Laros.
fn in_words<'a>(p: &mut Parser<'a>, declaration: &ForeignCall<'a>) -> Advice {
    let in_words = match declaration.function {
        Function::UseState | Function::UseReducer => NoteId::UseMut,
        Function::UseRef | Function::Ref => NoteId::UseRefOrMut,
        Function::UseMemo | Function::Derived => NoteId::UseDerived,
        Function::UseCallback => NoteId::UseTheFunction,
        Function::UseContext | Function::CreateContext => NoteId::UseAStore,
        Function::Require => NoteId::UseAnImport,
    };
    let instead = match (declaration.function, store_read_by(p, declaration)) {
        (Function::UseContext, Some(store)) => written_in(NoteId::ReadItFromAStore, store),
        _ => Arg::Note(NoteId::UseInstead, [note(in_words)].into()),
    };
    let at = if declaration.function.is_own_word() {
        p.current_range()
    } else {
        declaration.call.name
    };
    Advice {
        at,
        instead,
        copied: None,
    }
}

/// The part of what the function of `declaration` is given that has no place in Laros's form, so
/// how it's written is no error of its own.
pub(super) fn left_out_of(p: &mut Parser<'_>, declaration: &ForeignCall<'_>) -> Option<TextRange> {
    let call = declaration.call;
    let from = match declaration.function {
        Function::UseState | Function::UseReducer => return None,
        Function::UseRef | Function::Ref => {
            let type_args = &p.text()[call.type_args?];
            element_type(type_args)?;
            call.open.end
        }
        Function::CreateContext | Function::UseContext | Function::Require => call.open.end,
        // The values that a change of makes it run again.
        Function::UseMemo | Function::UseCallback | Function::Derived => {
            let first = call.first_argument(p)?;
            end_of_part(p, first.start).last
        }
    };
    Some(range_usize(from, call.end))
}

/// `number n = xs.length` for `const n = len(xs)`. Where the code doesn't tell the value, an example of
/// one stands there.
fn with_value<'a>(p: &mut Parser<'a>, declaration: &WithGivenValue<'a>) -> Form {
    let WithGivenValue {
        words,
        name,
        ty: written_type,
        value,
    } = *declaration;
    let told = value.in_laros(p);
    let copied = told.is_some().then(|| value.range());
    let code = told.unwrap_or_else(|| value.gives.example());
    let ty = written_type.and_then(|ty| type_of_field(p, ty, name));
    let (ty, code) = value.gives.declared_as(ty.map(|(ty, _)| ty), code);
    Form {
        written: format!("{words}{ty} {} = {code}", name_of_value(name)),
        says: match written_type {
            Some(_) => Says::Nothing,
            None => Says::TypeAndValue(code),
        },
        copied,
    }
}

/// `mut number count = 0` for `const [count, setCount] = useState(0)`.
fn state<'a>(p: &mut Parser<'a>, declaration: &ForeignCall<'a>) -> Option<Form> {
    let State {
        name,
        setter,
        value,
        set_to,
    } = State::of(p, declaration)?;
    Some(Form {
        written: format!("mut {} {name} = {}", value.ty, value.text),
        says: match setter {
            Some(setter) => Says::Uses {
                new: format!("{name} = {set_to}"),
                old: format!("{setter}(…)"),
            },
            None => Says::Nothing,
        },
        copied: value.copied,
    })
}

/// `ref dom.HTMLDivElement box` for `const box = useRef<HTMLDivElement>(null)`, and `mut number
/// runs = 0` for `const runs = useRef(0)`. A `null` alone may stand for either.
fn kept_value<'a>(p: &mut Parser<'a>, declaration: &ForeignCall<'a>) -> Option<Form> {
    let Declared::One { name, .. } = declaration.declared else {
        return None;
    };
    let text = p.text();
    let type_args = declaration.call.type_args.map(|args| &text[args]);
    let mut copied = None;
    let own_name = name_of_value(name);
    let written = if let Some(element) = type_args.and_then(element_type) {
        format!("ref dom.{element} {own_name}")
    } else {
        let first = declaration.call.first_argument(p);
        let value = first.map(|first| argument_at(p, first));
        let value = value_in_laros_at(p, value, type_args, name);
        if value.is_null && !value.is_told {
            return None;
        }
        copied = value.copied;
        format!("mut {} {own_name} = {}", value.ty, value.text)
    };
    // React keeps the value in `current`, and Vue in `value`.
    let kept_in = if declaration.function == Function::Ref {
        "value"
    } else {
        "current"
    };
    Some(Form {
        written,
        says: Says::Uses {
            new: own_name,
            old: format!("{name}.{kept_in}"),
        },
        copied,
    })
}

/// The type of an element that all of `written` is, `null` and `undefined` aside.
fn element_type(written: &str) -> Option<&str> {
    let mut types = written
        .split('|')
        .map(str::trim)
        .filter(|ty| !matches!(*ty, "null" | "undefined"));
    let element = types.next().filter(|ty| is_element(ty))?;
    types.next().is_none().then_some(element)
}

/// `derived number total = …` for `const total = useMemo(() => a + b, [a, b])`. Laros's own word may
/// be given the value itself: `derived(a + b)`.
fn derived<'a>(p: &mut Parser<'a>, declaration: &ForeignCall<'a>) -> Option<Form> {
    let Declared::One { name, ty } = declaration.declared else {
        return None;
    };
    let name = &name_of_value(name);
    let first = declaration.call.first_argument(p)?;
    let body = match lambda_body(p, first) {
        Some(body) => body,
        None if declaration.function == Function::Derived => value_alone(p, first)?,
        None => return None,
    };
    let text = p.text();
    let written_type = declaration.call.type_args.map(|args| &text[args]).or(ty);
    let mut copied = None;
    let written = if body.kind == SyntaxKind::L_BRACE && written_type.is_none() {
        format!("derived {} {name} = …", type_given_by(p, body))
    } else {
        let value = argument_at(p, body);
        let value = value_in_laros_at(p, Some(value), written_type, name);
        copied = value.copied;
        format!("derived {} {name} = {}", value.ty, value.text)
    };
    Some(Form {
        written,
        says: Says::Nothing,
        copied,
    })
}

/// The argument that starts with `first`, when it's the only one and no lambda.
fn value_alone(p: &mut Parser<'_>, first: Ahead) -> Option<Ahead> {
    let head_end = if first.kind == SyntaxKind::L_PAREN {
        end_of_brackets(p, first.start)?
    } else {
        first.end
    };
    let is_lambda = code_at(p, head_end).kind == SyntaxKind::FAT_ARROW;
    let next = end_of_part(p, first.start).next;
    (!is_lambda && next.kind == SyntaxKind::R_PAREN).then_some(first)
}

/// `store Theme { … }` for `const ThemeContext = createContext("light")`.
fn store(declaration: &ForeignCall<'_>) -> Option<Form> {
    let Declared::One { name, .. } = declaration.declared else {
        return None;
    };
    Some(Form {
        written: format!("store {} {{ … }}", store_name(name)?),
        says: Says::What(NoteId::UseAStore),
        copied: None,
    })
}

/// The store that `useContext(ThemeContext)` reads, when that names it.
fn store_read_by(p: &Parser<'_>, declaration: &ForeignCall<'_>) -> Option<String> {
    let context = declaration.call.first_argument(p)?;
    let is_alone = code_at(p, context.end).kind == SyntaxKind::R_PAREN;
    (is_alone && context.kind == SyntaxKind::NAME)
        .then(|| store_name(text_of(p, context)))
        .flatten()
}

/// `Theme` for a context called `ThemeContext`, as a store is named.
fn store_name(context: &str) -> Option<String> {
    let name = match context.strip_suffix("Context") {
        Some(name) if !name.is_empty() => name,
        _ => context,
    };
    if name.starts_with(|c: char| c.is_ascii_uppercase()) {
        Some(name.to_owned())
    } else {
        right_name(name, true)
    }
}

pub(super) fn text_of<'a>(p: &Parser<'a>, token: Ahead) -> &'a str {
    &p.text()[token.start..token.end]
}
