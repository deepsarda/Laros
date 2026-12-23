//! A clause's word (`Clause`, Language specification → Effects and contexts → Clauses, and
//! Types → Generics for `where`): one of `where`, `requires`, `uses` and `reports`, in any order
//! after a parameter list. The words are contextual, so each is a name everywhere else.

use laros_syntax::ast::{Clause, ClauseKeyword};

use crate::{all, at, clean_file, text};

/// Each clause of `src`, by its word as an enum, its word's range and its text.
fn clauses(src: &str) -> Vec<(Option<ClauseKeyword>, std::ops::Range<usize>, String)> {
    all::<Clause>(&clean_file(src))
        .iter()
        .map(|clause| {
            let range = clause.keyword_token().expect("a word").text_range();
            (
                clause.keyword(),
                range.start().into()..range.end().into(),
                text(clause),
            )
        })
        .collect()
}

#[test]
fn each_clauses_word_is_its_keyword_in_written_order() {
    let src = concat!(
        "function void f<T>(T t) where T is Comparable requires User uses Db, Mail reports Oops {}\n",
        "component C() uses Location <!-- why --> requires User { <p>a</p> }\n",
    );
    assert_eq!(
        clauses(src),
        [
            (
                Some(ClauseKeyword::Where),
                at(src, "where", 0),
                "where T is Comparable".to_owned()
            ),
            (
                Some(ClauseKeyword::Requires),
                at(src, "requires", 0),
                "requires User".to_owned()
            ),
            (
                Some(ClauseKeyword::Uses),
                at(src, "uses", 0),
                "uses Db, Mail".to_owned()
            ),
            (
                Some(ClauseKeyword::Reports),
                at(src, "reports", 0),
                "reports Oops".to_owned()
            ),
            (
                Some(ClauseKeyword::Uses),
                at(src, "uses", 1),
                "uses Location".to_owned()
            ),
            (
                Some(ClauseKeyword::Requires),
                at(src, "requires", 1),
                "requires User".to_owned()
            ),
        ]
    );
}

/// A parameter and a constant named after the words, beside the one clause that uses one.
#[test]
fn a_clause_word_used_as_a_name_starts_no_clause() {
    let src = concat!(
        "function void f(string uses, string where) reports Oops {\n",
        "  string requires = uses\n",
        "  g(reports: requires)\n",
        "}\n",
    );
    assert_eq!(
        clauses(src),
        [(
            Some(ClauseKeyword::Reports),
            at(src, "reports", 0),
            "reports Oops".to_owned()
        )]
    );
}

#[test]
fn a_clause_words_text_and_keyword_are_each_others_in_exact_letter_case() {
    let words = ["requires", "uses", "reports", "where"];
    let keywords = [
        ClauseKeyword::Requires,
        ClauseKeyword::Uses,
        ClauseKeyword::Reports,
        ClauseKeyword::Where,
    ];
    assert_eq!(words.map(ClauseKeyword::from_text), keywords.map(Some));
    assert_eq!(keywords.map(ClauseKeyword::as_str), words);
    assert_eq!(
        ["Uses", "USES", "use", "uses ", "", "with"].map(ClauseKeyword::from_text),
        [None; 6]
    );
}
