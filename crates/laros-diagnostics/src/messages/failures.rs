//! Failures (area `R`): calls that can fail for reasons of the platform, and what the code does about it.

messages! {
    R001 {
        Missing {
            holes: [call],
            text: "`«call»` can fail, so it needs a `?`",
            help: [
                "To hand the failure to whoever called this function, write a `?` behind the call, for example: `db.todos.all()?`.",
                "To do something else when it fails, use `match`, with an arm for `Failed`, for example: `Failed => []`.",
            ],
            quick_fix: 0 => "writes it",
        }
        // `db.products.byId(id)?.price`, whose `?.` is about a `null`.
        MissingAtTheEnd {
            holes: [call],
            text: "`«call»` can fail, so this needs a `?` at the end",
            help: [
                "To hand the failure on, write one `?` behind everything that follows the call, for example: `db.products.byId(id)?.price?`. A `?.` only skips a `null`.",
                "To do something else when it fails, use `match`, with an arm for `Failed`, for example: `Failed => []`.",
            ],
            quick_fix: 0 => "writes it",
        }
        // `if (db.tags.create(name) is Ok)`, where a `?` alone would take the `Result` away.
        GivesAResult {
            holes: [call],
            text: "`«call»` can also fail in a way that its `Result` doesn't show, so it needs a `?` or a `match`",
            help: [
                "That happens when the database or another service doesn't answer. To look at each case, use `match`, with an arm for `Ok`, one for `Err` and one for `Failed`.",
                "To hand both kinds of failure on, write a `?` and make the value a `Result` again, for example: `return Ok(db.notes.add(note)?)`.",
            ],
        }
    }
    R002 {
        NothingToPassOn {
            holes: [call],
            text: "`«call»` can't fail, so this `?` has nothing to pass on",
            help: ["Take the `?` out."],
            quick_fix: 0 => "takes it out",
        }
    }
    R003 {
        Read {
            holes: [],
            text: "If this fails, nobody sees it",
            help: [
                "Show something in this arm, or pass it on with `raise`.",
                "If that's meant, say why: `@allow(failedArmDoesNothing, \"reason\")`.",
            ],
        }
        // `retry` is the call that sends it again: `add.retry()`.
        Save {
            holes: [retry],
            text: "If this fails, nobody sees it",
            help: [
                "Offer to try again, for example: `Failed(GaveUp) => <button on:click=@{() => «retry»}>Try again</button>`.",
                "Or show something in this arm, or pass it on with `raise`.",
                "If that's meant, say why: `@allow(failedArmDoesNothing, \"reason\")`.",
            ],
        }
    }
    R004 {
        holes: [retry],
        text: "When the network is gone, this `raise` replaces the content, although trying again could be enough",
        help: [
            "Add an arm above it: `Failed(GaveUp) => <button on:click=@{() => «retry»}>Try again</button>`.",
            "If that's meant, say why: `@allow(failedArmRaisesGaveUp, \"reason\")`.",
        ],
    }
    R005 {
        holes: [run, retry],
        text: "`«run»` starts a new save",
        help: [
            "`«retry»` sends the failed one again.",
            "If a new save is meant, say why: `@allow(runInFailedArm, \"reason\")`.",
        ],
        quick_fix: 0 => "writes it",
    }
}
