//! What becomes of the value of a statement or a call: one that nobody uses, a missing `return`, and `?`.

messages! {
    T017 {
        DroppedResult {
            holes: [],
            text: "This `Result` isn't used or handled",
            help: [
                "To pass the error up, write `?` behind it. The function around it has to return a `Result` too.",
                "To handle the error here, use `match`, for example: `match (save(note)) { Ok => {}; Err => { problem = \"It wasn't saved.\" } }`.",
            ],
        }
        // In the handler of an event, an `effect` or a test, which return nothing to anybody.
        DroppedWithoutCaller {
            holes: [],
            text: "This `Result` isn't used or handled, so nobody would notice an error",
            help: [
                "Say what happens then, with `match`, for example: `match (save(note)) { Ok => {}; Err => { problem = \"It wasn't saved.\" } }`.",
                "If it can't go wrong here, as in a test, say why, for example: `save(note).orBug(\"the test's own note is right\")`.",
            ],
        }
        DroppedSettled {
            holes: [],
            text: "Nothing looks at the list that `Async.settled` gives, so nobody would notice a failure",
            help: [
                "To look at each `Result`, keep the list in a variable.",
                "To leave when a call fails, use `Async.all`, with a `?` behind each call.",
            ],
        }
        UnusedValue {
            holes: [found],
            text: "This `«found»` isn't used",
            help: ["Save it in a variable, return it, or remove the expression if it isn't needed."],
        }
        // A call on a line of its own that does nothing else.
        OnlyAValue {
            holes: [call, found],
            text: "`«call»` only gives a `«found»`, and nothing uses it here",
            help: ["Save it in a variable, return it, or take the line out."],
        }
        // `names.appended("Ravi")`, where `append` changes the list itself.
        NewValueToUpdate {
            holes: [call, found, name, update],
            text: "`«call»` gives a new `«found»`, but nothing uses it here",
            help: [
                "To change `«name»`, use `«name».«update»`.",
                "To keep the new value beside the old one, save it in a variable.",
            ],
        }
        // `todo.with(done: true)`.
        NewValueOfAField {
            holes: [call, found, name, field, value],
            text: "`«call»` gives a new `«found»`, but nothing uses it here",
            help: [
                "To change `«name»`, write `«name».«field» = «value»`.",
                "To keep the new value beside the old one, save it in a variable.",
            ],
        }
        // `names.sorted()`, which no other function does to the list itself.
        NewValueToAssign {
            holes: [call, found, name],
            text: "`«call»` gives a new `«found»`, but nothing uses it here",
            help: [
                "To change `«name»`, write `«name» = «call»`.",
                "To keep the new value beside the old one, save it in a variable.",
            ],
        }
        MissingReturn {
            holes: [expected],
            text: "This function returns `«expected»`, and not every path gives one",
            help: ["Return a value of type `«expected»` on every path through the function."],
        }
        VoidReturnsValue {
            holes: [],
            text: "This function returns `void`, so `return` can't give a value",
            help: ["Write just `return`, or change the function's return type."],
        }
        ReturnMissingValue {
            holes: [expected],
            text: "This function returns `«expected»`, so `return` needs a value",
            help: ["Write a value of type `«expected»` after `return`."],
        }
    }
    T019 {
        OnNullable {
            holes: [inner],
            text: "`?` passes on failures, not `null`. This is a `«inner»?`",
            help: ["Turn the `null` into an error with `.orError(e)?`, or give a default with `??`."],
        }
        OnField {
            holes: [],
            text: "`?` works on a `Result` or a call that can fail, not a field",
            help: ["Remove `?` if the field is plain, or handle a nullable field with `??` or `.orError(e)?`."],
        }
        OnPlainValue {
            holes: [found],
            text: "`?` works on a `Result` or a call that can fail, and this is a `«found»`",
            help: ["Remove the `?`."],
        }
        OutsideResultFn {
            holes: [],
            text: "`?` on a `Result` works only in a function or lambda that returns a `Result`",
            help: ["Handle the `Result` with `match`, or change the function's return type to `Result<T, E>`."],
        }
        InTest {
            holes: [],
            text: "A `test` returns nothing, so its `?` has nowhere to pass the error",
            help: [
                "If it has to work for this test, write `.orBug(\"why it works\")`.",
                "If the error is what you're testing, compare it, for example: `assert openNote(\"1\") == Err(App(Empty))`.",
            ],
        }
        OnAsync {
            holes: [],
            text: "`?` can't pass this failure up, because an `Async` fails later, when its answer comes",
            help: [
                "To wait for the value, use `await` in a `derived` instead of the `?`.",
                "To handle the failure, use `match`, with a `Failed(e)` arm.",
            ],
        }
        // `getUser(id)?.name`, where it's a `Result`, and `load()?[0]`.
        GoesOnBehind {
            holes: [],
            text: "`?.` is only for a value that may be `null`, and nothing can follow a `?` that passes an error up",
            help: [
                "To pass the error up and go on with the value, write parentheses, for example: `(getUser(id)?).name`.",
                "Or give the value a name first, for example: `User user = getUser(id)?`.",
                "Where a call to the database, a package or the server is in front, write the `?` at the end, for example: `db.habits.of(owner).count()?`.",
            ],
        }
        NeverNull {
            holes: [found],
            text: "`?.` is only for a value that may be `null`, and this is a `«found»`",
            help: [
                "Write a `.` instead.",
                "If the call in front can fail, its `?` goes at the end, for example: `db.habits.of(owner).count()?`.",
            ],
            quick_fix: 0 => "writes `.`",
        }
        // `user ?? guest`, where the `user` is a `User`.
        NeverUsed {
            holes: [found],
            text: "`??` is only for a value that may be `null`, and this is a `«found»`",
            help: [
                "Leave the `??` out, and what's behind it: it's never used.",
                "If the value can be missing, its type needs a `?`, for example: `string? nickname`.",
            ],
            quick_fix: 0 => "takes it out, with what's behind it",
        }
        InSettled {
            holes: [],
            text: "`Async.settled` keeps every failure in its list, and this `?` would leave at the first one",
            help: ["Remove the `?`. A call that fails is an `Err` in the list."],
        }
        BehindAll {
            holes: [],
            text: "`Async.all` doesn't fail itself, only the calls in it do",
            help: ["Write a `?` behind each call instead, for example: `Async.all(charge(a)?, charge(b)?)`."],
        }
        StillInResult {
            holes: [value],
            text: "This is a `Result`, so it holds a `«value»` or an error",
            help: [
                "To pass the error up, write `?` behind it.",
                "To handle the error here, use `match`, with the arms `Ok(value)` and `Err(e)`.",
                "If it can't fail here, say why: `.orBug(\"…\")`.",
            ],
        }
        ErrMismatch {
            holes: [found, expected],
            text: "This `?` can return a `«found»`, and this function's error type is `«expected»`",
            help: ["Convert the error with `.mapError(...)`, or change this function's error type."],
        }
        LambdaMixedResult {
            holes: [ok],
            text: "This lambda's value is a `«ok»`, and its `?` can return an `Err`, so it has no one return type",
            help: ["Wrap the value in `Ok(...)`, or remove `?` to return the `Result` itself."],
        }
    }
    T021 {
        SetupReturnType {
            holes: [found],
            text: "A `setup` statement shouldn't leave an unused `«found»`",
            help: ["Use a setup call that returns `void`, or assign the result to a package setting."],
        }
    }
}
