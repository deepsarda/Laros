//! The `import` that `const fs = require("fs")` is in Laros (Language specification → Modules →
//! Imports).

use crate::SyntaxKind;
use crate::lexer::range_usize;
use crate::parser::Parser;
use crate::parser::ahead::code_at;
use crate::parser::foreign::MOST_PARTS;
use crate::parser::stmt::foreign_call::advice::{Form, Says, text_of};
use crate::parser::stmt::foreign_call::{Declared, ForeignCall};

/// What a path names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Module {
    Package,
    /// One of Node's own.
    Node,
    /// A file of the project's.
    File,
}

/// The `import` for `declaration`, or `None` where its path or its names aren't told by plain
/// words.
pub(super) fn import_for(p: &Parser<'_>, declaration: &ForeignCall<'_>) -> Option<Form> {
    let argument = declaration.call.first_argument(p)?;
    let is_alone = code_at(p, argument.end).kind == SyntaxKind::R_PAREN;
    if argument.kind != SyntaxKind::STRING_CLOSE || !is_alone || !declaration.call.is_last {
        return None;
    }
    let (path, module) = path_in_laros(text_of(p, argument))?;
    let names = match (declaration.declared, module) {
        // One name is a package's default export, which is what `require` gives.
        (Declared::One { name, .. }, Module::Package) => name.to_owned(),
        (Declared::One { name, .. }, Module::Node | Module::File) => format!("* as {name}"),
        (Declared::Parts(open), _) => names_in(p, open)?,
    };
    Some(Form {
        written: format!("import {names} from \"{path}\""),
        says: Says::AtTheTop,
        copied: Some(range_usize(argument.start, argument.end)),
    })
}

/// The path in the string `written` as an `import` has it, and what it names.
fn path_in_laros(written: &str) -> Option<(String, Module)> {
    let path = written.get(1..written.len().checked_sub(1)?)?;
    let is_plain = |byte: u8| byte.is_ascii_alphanumeric() || b"@/._-~:".contains(&byte);
    if path.is_empty() || !path.bytes().all(is_plain) {
        return None;
    }
    if path.starts_with("./") || path.starts_with("../") {
        let file = path.rsplit('/').next()?;
        let path = match file.split_once('.') {
            None if !file.is_empty() => path,
            // A file of code is named without its ending. Any other has an import of its own form.
            Some((name, "js" | "jsx" | "ts" | "tsx" | "cjs" | "mjs")) if !name.is_empty() => {
                path.rsplit_once('.')?.0
            }
            _ => return None,
        };
        return Some((path.to_owned(), Module::File));
    }
    if path.starts_with("node:") {
        return Some((path.to_owned(), Module::Node));
    }
    if is_of_node(path.split('/').next()?) {
        return Some((format!("node:{path}"), Module::Node));
    }
    let is_package = path.starts_with(|c: char| c.is_ascii_alphanumeric() || c == '@');
    is_package.then(|| (path.to_owned(), Module::Package))
}

/// Whether Node has a module of its own called `name`, which Laros imports as `node:name`: a name
/// alone is a package's. These are Node's `builtinModules`, by their first part, but for its private
/// ones, which start with a `_`. Some more, like `node:test`, are only ever called with the `node:`.
fn is_of_node(name: &str) -> bool {
    matches!(
        name,
        "assert"
            | "async_hooks"
            | "buffer"
            | "child_process"
            | "cluster"
            | "console"
            | "constants"
            | "crypto"
            | "dgram"
            | "diagnostics_channel"
            | "dns"
            | "domain"
            | "events"
            | "fs"
            | "http"
            | "http2"
            | "https"
            | "inspector"
            | "module"
            | "net"
            | "os"
            | "path"
            | "perf_hooks"
            | "process"
            | "punycode"
            | "querystring"
            | "readline"
            | "repl"
            | "stream"
            | "string_decoder"
            | "sys"
            | "timers"
            | "tls"
            | "trace_events"
            | "tty"
            | "url"
            | "util"
            | "v8"
            | "vm"
            | "wasi"
            | "worker_threads"
            | "zlib"
    )
}

/// The names in the braces at byte `open`, as an `import` lists them: `{ join, sep as separator }`.
fn names_in(p: &Parser<'_>, open: usize) -> Option<String> {
    let mut token = code_at(p, open);
    if token.kind != SyntaxKind::L_BRACE {
        return None;
    }
    let mut names = Vec::new();
    while token.kind != SyntaxKind::R_BRACE {
        if names.len() == MOST_PARTS {
            names.push("…".to_owned());
            break;
        }
        let name = code_at(p, token.end); // after the `{` or a `,`
        if name.kind == SyntaxKind::R_BRACE {
            break;
        }
        if name.kind != SyntaxKind::NAME {
            return None;
        }
        let mut written = text_of(p, name).to_owned();
        token = code_at(p, name.end);
        if token.kind == SyntaxKind::COLON {
            let own = code_at(p, token.end);
            if own.kind != SyntaxKind::NAME {
                return None;
            }
            written = format!("{written} as {}", text_of(p, own));
            token = code_at(p, own.end);
        }
        names.push(written);
        if !matches!(token.kind, SyntaxKind::COMMA | SyntaxKind::R_BRACE) {
            return None;
        }
    }
    (!names.is_empty()).then(|| format!("{{ {} }}", names.join(", ")))
}
