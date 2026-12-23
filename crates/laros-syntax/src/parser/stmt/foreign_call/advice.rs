//! What to write for a declaration that a function of React's gives the value of.

use laros_base::TextRange;
use laros_diagnostics::{Arg, NoteId};

use crate::SyntaxKind;
use crate::name_case::right_name;
use crate::parser::ahead::{Ahead, code_at};
use crate::parser::decls::type_given_by;
use crate::parser::foreign::{is_element, written_in};
use crate::parser::stmt::foreign_call::require::import_for;
use crate::parser::stmt::foreign_call::state::{State, lambda_body, value_in_laros_at};
use crate::parser::stmt::foreign_call::{Declared, ForeignCall, Function};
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

/// The form of a declaration in Laros, with the value copied into it.
#[derive(Debug)]
pub(super) struct Form {
    pub(super) instead: Arg,
    pub(super) copied: Option<TextRange>,
}

/// The error for `declaration`. It stands at the `const` and writes out all of the declaration in
/// Laros, or, where the code doesn't tell that, at the function and says what Laros has for it.
pub(super) fn advice_for<'a>(p: &mut Parser<'a>, declaration: &ForeignCall<'a>) -> Advice {
    let form = match declaration.function {
        Function::UseState | Function::UseReducer => state(p, declaration),
        Function::UseRef => kept_value(p, declaration),
        Function::UseMemo => derived(p, declaration),
        Function::CreateContext => store(declaration),
        Function::Require => import_for(p, declaration),
        // One that's given a lambda is a function of the program's own, which is read as such.
        Function::UseCallback | Function::UseContext => None,
    };
    if let Some(Form { instead, copied }) = form {
        return Advice {
            at: p.current_range(),
            instead,
            copied,
        };
    }
    let in_words = match declaration.function {
        Function::UseState | Function::UseReducer => NoteId::UseMut,
        Function::UseRef => NoteId::UseRefOrMut,
        Function::UseMemo => NoteId::UseDerived,
        Function::UseCallback => NoteId::UseTheFunction,
        Function::UseContext | Function::CreateContext => NoteId::UseAStore,
        Function::Require => NoteId::UseAnImport,
    };
    let instead = match (declaration.function, store_read_by(p, declaration)) {
        (Function::UseContext, Some(store)) => written_in(NoteId::ReadItFromAStore, store),
        _ => Arg::Note(NoteId::UseInstead, [note(in_words)].into()),
    };
    Advice {
        at: declaration.call.name,
        instead,
        copied: None,
    }
}

/// "Write `declaration`, and `new` for `old`."
fn with_uses(declaration: String, new: String, old: String) -> Arg {
    let texts = [declaration, new, old].map(|text| Arg::Text(text.into()));
    Arg::Note(NoteId::WriteItAndItsUses, texts.into())
}

/// `mut number count = 0` for `const [count, setCount] = useState(0)`.
fn state<'a>(p: &mut Parser<'a>, declaration: &ForeignCall<'a>) -> Option<Form> {
    let State {
        name,
        setter,
        value,
        set_to,
    } = State::of(p, declaration)?;
    let written = format!("mut {} {name} = {}", value.ty, value.text);
    let instead = match setter {
        Some(setter) => with_uses(
            written,
            format!("{name} = {set_to}"),
            format!("{setter}(…)"),
        ),
        None => written_in(NoteId::WriteType, written),
    };
    Some(Form {
        instead,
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
    let written = if let Some(element) = type_args.and_then(element_type) {
        format!("ref dom.{element} {name}")
    } else {
        let first = declaration.call.first_argument(p);
        let value = value_in_laros_at(p, first, type_args, name);
        if value.is_null && !value.is_told {
            return None;
        }
        copied = value.copied;
        format!("mut {} {name} = {}", value.ty, value.text)
    };
    Some(Form {
        instead: with_uses(written, name.to_owned(), format!("{name}.current")),
        copied,
    })
}

/// The type of an element that all of `written` is, `null` aside.
fn element_type(written: &str) -> Option<&str> {
    let mut types = written.split('|').map(str::trim);
    let element = types.next().filter(|ty| is_element(ty))?;
    types.all(|other| other == "null").then_some(element)
}

/// `derived number total = …` for `const total = useMemo(() => a + b, [a, b])`.
fn derived<'a>(p: &mut Parser<'a>, declaration: &ForeignCall<'a>) -> Option<Form> {
    let Declared::One { name, ty } = declaration.declared else {
        return None;
    };
    let first = declaration.call.first_argument(p)?;
    let body = lambda_body(p, first)?;
    let text = p.text();
    let written_type = declaration.call.type_args.map(|args| &text[args]).or(ty);
    let mut copied = None;
    let written = if body.kind == SyntaxKind::L_BRACE && written_type.is_none() {
        format!("derived {} {name} = …", type_given_by(p, body))
    } else {
        let value = value_in_laros_at(p, Some(body), written_type, name);
        copied = value.copied;
        format!("derived {} {name} = {}", value.ty, value.text)
    };
    Some(Form {
        instead: written_in(NoteId::WriteType, written),
        copied,
    })
}

/// `store Theme { … }` for `const ThemeContext = createContext("light")`.
fn store(declaration: &ForeignCall<'_>) -> Option<Form> {
    let Declared::One { name, .. } = declaration.declared else {
        return None;
    };
    let example = format!("store {} {{ … }}", store_name(name)?);
    let args = [note(NoteId::UseAStore), Arg::Text(example.into())];
    Some(Form {
        instead: Arg::Note(NoteId::WriteOneLike, args.into()),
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

/// `Theme` for a context called `ThemeContext`: Laros has no word for what isn't one.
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
