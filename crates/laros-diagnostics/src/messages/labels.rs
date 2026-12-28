//! Label diagnostics (area `L`): personal-data wrapper rules.

messages! {
    L001 {
        holes: [inner],
        text: "`Pii<«inner»?>` puts the `?` inside `Pii`",
        help: ["Put the `?` outside: `Pii<«inner»>?`. That way a missing value is `null`, not a hidden `null`."],
    }
}
