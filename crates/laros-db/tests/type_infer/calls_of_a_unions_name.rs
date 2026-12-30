//! `Account(asha)`, which puts a member's value into its union where nothing else says which type is expected (Language
//! specification → Types → Using one type where another is expected). Its one argument is called `value`, as that of a
//! newtype is.

use laros_diagnostics::messages::{T010, T015};

use crate::programs::{Around, Says, assert_rows};

const IN_SHOW: Around = Around {
    path: "lib/a.lr",
    item: "show",
    before: "\
record User { string name }
record Guest { string code }
union Account = type User | type Guest
record Leaf<T> { T value }
union Tree<T> = type Leaf<T> | Bare
function void show(User user, Account account, Leaf<number> leaf, List<Leaf<number>> leaves) {
  ",
    after: "\n}\n",
};

fn mismatch(found: &'static str, expected: &'static str) -> Vec<Says> {
    vec![T010::Mismatch { found, expected }.into()]
}

#[test]
fn a_unions_name_takes_one_value_that_goes_into_the_union() {
    let callee = "Account";
    assert_rows(
        IN_SHOW,
        &[
            (
                "Account a = Account(user)",
                &["user: User", "Account(user): Account"],
            ),
            (
                "Account a = Account(value: user)",
                &["user: User", "Account(value: user): Account"],
            ),
            (
                "Account a = Account(account)",
                &["account: Account", "Account(account): Account"],
            ),
        ],
        vec![
            (
                "Account a = Account(«it»: user)",
                vec![
                    T015::UnknownArgName {
                        callee,
                        name: "it",
                        left: "`value`",
                    }
                    .into(),
                ],
            ),
            (
                "Account a = «Account()»",
                vec![
                    T015::MissingArg {
                        callee,
                        name: "value",
                    }
                    .into(),
                ],
            ),
            (
                "Account a = «Account(user, user)»",
                vec![
                    T015::WrongArgCount {
                        callee,
                        expected: "1 argument",
                        found: 2,
                    }
                    .into(),
                ],
            ),
            (
                "Account a = Account(«user.name»)",
                mismatch("string", "Account"),
            ),
        ],
    );
}

#[test]
fn a_generic_unions_name_takes_the_type_that_is_expected_of_it() {
    assert_rows(
        IN_SHOW,
        &[
            (
                "Tree<number> t = Tree(leaf)",
                &["leaf: Leaf<number>", "Tree(leaf): Tree<number>"],
            ),
            (
                "Tree<number> t = Tree<number>(leaf)",
                &["leaf: Leaf<number>", "Tree<number>(leaf): Tree<number>"],
            ),
            (
                "List<Tree<number>> all = leaves.map((Leaf<number> l) => Tree(l))",
                &[
                    "leaves: List<Leaf<number>>",
                    "l: Leaf<number>",
                    "Tree(l): Tree<number>",
                    "(Leaf<number> l) => Tree(l): (Leaf<number>) => Tree<number>",
                    "leaves.map((Leaf<number> l) => Tree(l)): List<Tree<number>>",
                ],
            ),
        ],
        vec![
            (
                "Tree<string> t = Tree(«leaf»)",
                mismatch("Leaf<number>", "Tree<string>"),
            ),
            (
                "Tree<string> t = Tree<string>(«leaf»)",
                mismatch("Leaf<number>", "Tree<string>"),
            ),
        ],
    );
}
