//! "What follows `is` is a type, or a union's case without its fields" (Language specification → Expressions),
//! so in `a is owner` a parameter, a constant or a function called `owner` is no type, wherever it's declared.

use crate::{assert_errors, assert_no_errors, no_type};

const LR: &str = "lib/a.lr";

#[test]
fn a_value_behind_is_is_an_unknown_type_wherever_its_declared() {
    for (file, name) in [
        (
            "function boolean f(string a, string owner) { return a is «owner» }\n",
            "owner",
        ),
        (
            "string owner = \"a\"\nfunction boolean f(string a) { return a is «owner» }\n",
            "owner",
        ),
        (
            "function void load() { }\nfunction boolean f(string a) { return a is «load» }\n",
            "load",
        ),
        (
            "import { owner } from \"./b\"\nfunction boolean f(string a) { return a is «owner» }\n",
            "owner",
        ),
        (
            "import { load } from \"./b\"\nfunction boolean f(string a) { return a is «load» }\n",
            "load",
        ),
    ] {
        let other = "string owner = \"a\"\nfunction void load() { }\n";
        assert_errors(&[(LR, file), ("lib/b.lr", other)], &[no_type(name)]);
    }
}

/// A type with the name of a value beside it, a currency, and a type parameter. That a type or a case of the
/// file's own or of another file may stand there is in `correct_code_like_another_languages`.
#[test]
fn a_type_behind_is_is_correct_beside_a_value_with_its_name_too() {
    for file in [
        "record Owner { string name }\nstring owner = \"a\"\nfunction boolean f(Owner? a) { return a is Owner && a.name == owner }\n",
        "import { Owner, owner } from \"./b\"\nfunction boolean f(Owner? a) { return a is Owner && a.name == owner }\n",
        "function boolean f(Owner? a, string owner) { return a is Owner && a.name == owner }\nrecord Owner { string name }\n",
        "function boolean f(Currency a) { return a is Inr }\n",
        "function boolean f<T>(T? a) { return a is T }\n",
    ] {
        let other = "record Owner { string name }\nstring owner = \"a\"\n";
        assert_no_errors(&[(LR, file), ("lib/b.lr", other)]);
    }
}
