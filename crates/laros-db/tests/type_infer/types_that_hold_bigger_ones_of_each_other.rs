//! Generic types that hold each other in a ring, with a longer type argument each time. What walks through them never
//! comes to the same type again, and it ends all the same: soon, and without running out of stack.

use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::Duration;

use laros_diagnostics::Code;

use crate::rows_in_a_project::assert_files;
use crate::{infer_diags_rendered, make_db};

const PATH: &str = "lib/a.lr";

/// Runs `check` with a stack of 1 MiB, as the main thread of Windows has.
fn on_a_small_stack(check: impl FnOnce() + Send + 'static) {
    let thread = thread::Builder::new().stack_size(1 << 20).spawn(check);
    thread.expect("a thread").join().expect("no panic");
}

/// The unions `U0` to the last one, each with the next one for each of `arguments`, and the last one with `U0`.
fn ring_of_unions(count: usize, arguments: &[&str]) -> String {
    let union = |i: usize| {
        let next = (i + 1) % count;
        let members = arguments.iter().map(|it| format!("type U{next}<{it}> | "));
        let members: String = members.collect();
        format!("union U{i}<T> = {members}L{i}(T n, string t)\n")
    };
    (0..count).map(union).collect()
}

/// To know that no value fits two members, everything inside of each is looked at. That's 4 members at each level.
#[test]
fn a_ring_of_unions_with_many_members_is_checked_soon() {
    let text = "record Left<T> { T a }\nrecord Right<T> { T b }\n".to_owned()
        + &ring_of_unions(3, &["List<T>", "Set<T>", "Left<T>", "Right<T>"])
        + "function string f(U0<number> r) { return r.t }\n";
    let (done, is_done) = mpsc::channel();
    let check = thread::spawn(move || {
        assert_files(&[], vec![(PATH, &text, vec![])]);
        let _ = done.send(());
    });
    // It takes about a second, and took 44 where each member was opened again for each other one.
    let ended = is_done.recv_timeout(Duration::from_secs(30));
    assert_ne!(ended, Err(RecvTimeoutError::Timeout), "it takes too long");
    check.join().expect("no error");
}

#[test]
fn a_field_of_a_long_ring_of_unions_is_read_and_copied() {
    let text = ring_of_unions(60, &["List<T>"])
        + "\
function string f(U0<number> r) { return r.t }
function U0<number> copied(U0<number> r) { return r.with(t: \"a\") }
";
    on_a_small_stack(move || assert_files(&[], vec![(PATH, &text, vec![])]));
}

/// The records `R0` to the last one, each with the next one, and the last one with `R0` and `end`. And the package
/// `ring` with a type for each, whose `show` takes the first.
fn ring_of_records(count: usize, end: &str) -> (String, String) {
    let (mut records, mut types) = (String::new(), Vec::new());
    for i in 0..count {
        let next = (i + 1) % count;
        let it = if next == 0 { end } else { "T it" };
        records += &format!("record R{i}<T> {{ R{next}<List<T>>? next; {it} }}\n");
        let list = r#"{"named": {"name": "Array", "args": [{"param": "T"}]}}"#;
        let next = format!(r#"{{"named": {{"name": "A{next}", "args": [{list}]}}}}"#);
        types.push(format!(
            r#""A{i}": {{"typeParams": [{{"name": "T"}}], "fields": [
                {{"name": "next", "type": {{"union": [{next}, "null"]}}}},
                {{"name": "it", "type": {{"param": "T"}}}}
            ]}}"#
        ));
    }
    let first = r#"{"named": {"name": "A0", "args": ["number"]}}"#;
    types.push(format!(
        r#""Show": {{"calls": [{{"params": [{{"name": "it", "type": {first}}}], "returns": "void"}}]}}"#
    ));
    let exports = r#"{".": {"show": {"value": {"named": {"name": "Show"}}}}}"#;
    let types = types.join(", ");
    let package = format!(r#"{{"name": "ring", "exports": {exports}, "types": {{{types}}}}}"#);
    let text = format!(
        "import {{ show }} from \"ring\"\n{records}function Result<void, JsError> f(R0<number> r) {{ return show(r) }}\n"
    );
    (text, package)
}

#[test]
fn a_long_ring_of_records_is_given_to_a_package() {
    on_a_small_stack(|| {
        let (text, package) = ring_of_records(40, "T it");
        let beside = [(".laros/npm/ring.json", package.as_str())];
        assert_files(&beside, vec![(PATH, &text, vec![])]);
    });
}

/// Each record of the ring is compared, down to the last one.
#[test]
fn a_mistake_in_the_last_record_of_a_ring_is_found() {
    on_a_small_stack(|| {
        let (text, package) = ring_of_records(40, "string it");
        let db = make_db(&[(PATH, &text), (".laros/npm/ring.json", &package)]);
        let errors = infer_diags_rendered(&db, PATH, "f");
        let found: Vec<_> = errors.iter().map(|e| (e.code, e.text.as_deref())).collect();
        assert_eq!(found, [(Code::T010, Some("r"))]);
    });
}
