//! "There's no `try` and no `catch`" (Language specification → Errors). All of a `catch` goes away, so what
//! stands in its parentheses has no error of its own, and the block below knows its names.

use laros_diagnostics::words::Place;

use crate::{Expected, assert_errors, of_word, unknown_function};

/// Asserts that `code`, in a function with a parameter `e`, has the errors `expected`.
#[track_caller]
fn assert_in_a_function(code: &str, expected: &[Expected]) {
    let file = format!(
        "function void f(string e) {{\n  {code}\n}}\nfunction void save() {{ }}\nfunction void show(string a) {{ }}\n"
    );
    assert_errors(&[("lib/a.lr", &file)], expected);
}

#[test]
fn nothing_in_the_parentheses_of_a_refused_catch_is_a_mistake_of_its_own() {
    let refused = |word: &str| [of_word(word, Place::Statement)];
    for code in [
        // C#: a type alone, and a `catch` for each type.
        "«try» {\n    save()\n  } catch (HttpRequestException) {\n    save()\n  }",
        "«try» {\n    save()\n  } catch (IOException x) {\n    show(x)\n  } catch (Exception x) {\n    show(x)\n  }",
        // Java: two types for one name.
        "«try» {\n    save()\n  } catch (IOException | SQLException x) {\n    save()\n  }",
        // JavaScript: the function has an `e` of its own.
        "«try» {\n    save()\n  } catch (e) {\n    show(e)\n  }",
    ] {
        assert_in_a_function(code, &refused("try"));
    }
    let alone = "«catch» (HttpRequestException) {\n    save()\n  }";
    assert_in_a_function(alone, &refused("catch"));
}

#[test]
fn an_unknown_name_in_the_block_of_a_refused_catch_is_an_error() {
    assert_in_a_function(
        "«try» {\n    save()\n  } catch (Exception x) {\n    show(x)\n    «undo»()\n  }",
        &[of_word("try", Place::Statement), unknown_function("undo")],
    );
}
