//! Variables: which can change, which goes stale, and which would keep a password.

messages! {
    T016 {
        NotMutable {
            holes: [name],
            text: "`«name»` isn't `mut`, so it can't change",
            help: [
                "To let it change, declare it with `mut`.",
                "If it's a parameter, copy it into a `mut` variable first, for example: `mut number left = count`.",
            ],
        }
        // `count = 1` and `names.append(name)`, where the variable is one of the file.
        AtTheTopOfAFile {
            holes: [name],
            text: "`«name»` can't change, because it's at the top of a file",
            help: [
                "For a changed copy, put it in a variable first, for example: `mut number left = count`.",
                "If one component or one function uses it, move it in there, with `mut` in front.",
                "If several components share it, put it in a store, in a file that ends in `.store.lr`, for example: `store Cart { mut number count = 0 }`.",
                "To remember it from one call to the server to the next, save it in your database.",
            ],
        }
        Prop {
            holes: [name, component],
            text: "`«name»` is a prop, so `«component»` can't change it",
            help: ["Call an event, for example `toggle(«name»)`, and let the parent change it."],
        }
        Steered {
            holes: [name, method, component],
            text: "`«name»` is a prop, so `«component»` can't call `«method»` on it",
            help: [
                "Let the parent do it: give `«component»` a prop `void «method»()`, and call `«method»()` here.",
                "Where you use `«component»`, say what it does, for example: `on:«method»=@{() => posts.«method»()}`.",
            ],
        }
        OwnedOutside {
            holes: [name, owner, here],
            text: "`«name»` belongs to «owner», so «here» can't assign it",
            help: ["Use a `for` loop, or return a value and assign it in «owner»."],
        }
        Store {
            holes: [name],
            text: "`«name»` is a store, so only its own functions can change it",
            help: ["Give `«name»` a function that makes the change, and call it here, for example: `Theme.toggle()`."],
        }
        NotAField {
            holes: [name],
            text: "`«name»` isn't a field, so nothing can be assigned to it",
            help: [
                "Assign the variable itself, for example: `names = []`.",
                "If it has a function that changes it, call that, for example: `currency.set(Usd)`.",
            ],
        }
        NarrowingEndedByLoop {
            holes: [name],
            text: "`«name»` is assigned inside a loop here, so its narrowing ended where the loop started",
            help: ["Copy `«name»` into a constant before or after the loop and test that constant."],
        }
        NarrowingEndedByHandler {
            holes: [name],
            text: "`«name»` may have changed by the time this code runs, so it has its wider type again",
            help: [
                "In a `match`, use the name that the arm gives the value, like `u` in `User u => …`.",
                "Or copy it into a constant and test the constant.",
            ],
        }
    }
    T032 {
        GoesStale {
            holes: [name, read, line],
            text: "`«name»` reads `«read»`, which can change, so it would go stale",
            help: ["Declare it with `derived`: `derived «line» = …`."],
        }
        GoesStaleByACall {
            holes: [name, called, read, line],
            text: "`«name»` calls `«called»`, which reads `«read»`. That can change, so `«name»` would go stale",
            help: ["Declare it with `derived`: `derived «line» = …`."],
        }
        UrlDefault {
            holes: [name, read],
            text: "The first value of `«name»` can't come from `«read»`, which can change",
            help: [
                "Write a fixed value, for example: `url mut string q = \"\"`.",
                "Or leave it out, and put a `?` behind the type, for example: `url mut string? q`.",
            ],
        }
    }
    T043 {
        Kept {
            holes: [name, what, field],
            text: "`«name»` is «what», and its type holds a `Password`, which lives only in a form until it's sent",
            help: ["Bind the input to a form field instead: `field=@{form.«field»}`."],
        }
        KeptByATag {
            holes: [component, name, param, what],
            text: "`«component»` keeps `«name»` as state, and here `«param»` is «what», which lives only in a form until it's sent",
            help: ["Pass `«component»` a value that isn't a `Password`, or bind the input to a form field."],
        }
    }
}
