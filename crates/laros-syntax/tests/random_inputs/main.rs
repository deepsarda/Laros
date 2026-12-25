//! Property tests of the syntax front end over random input: generated Laros text of every
//! mode, and mutations of the spec's examples and the snapshots' sources
//! (`laros_test_support::fuzz`). On every input, through the parser entry its label names:
//!
//! 1. Nothing panics: lexing in every mode, parsing, structural validation, printing each
//!    error's message and fix.
//! 2. The tree is lossless: its text is the input, byte for byte, and its root spans it.
//! 3. Every range is in bounds: the tokens cover the input end to end, in order; no node but
//!    the root and an empty element's `CONTENT` is empty; no node but the root starts or ends
//!    with trivia; every error, and every anchor it quotes or edits, lies inside the input on
//!    character boundaries. Each lexer mode, run alone over the whole input, makes progress:
//!    every token but `EOF` takes a byte or more and ends inside the input on a character
//!    boundary.
//! 4. Parsing is deterministic: the same input parses to an equal tree with equal errors.
//! 5. A file is never wrong in silence: when anything in its tree is wrong, by the tree alone
//!    (`wrong_parts`), it has an error.
//! 6. An attribute that an error says to write has no error (`attribute_advice`).
//! 7. Parsing terminates, and no input takes many times what others of its length do (the
//!    runner's check).
//!
//! Text the generator writes from the spec's grammar also parses with no error, in every kind of
//! file and through every entry (`well_formed`), and parsing takes time linear in the text, over
//! each construct nested and repeated (`growth`).
//!
//! What the compiler's own tests are about, too: each of their texts inside something that nothing
//! closes (`inside_something_unfinished`), and mixed at random, in each other's places
//! (`mixed_texts`). On the same mixes, each edit that an error suggests mends that error, and leaves
//! the code beside it as it was (`suggested_edits`).
//!
//! A word that's a keyword in some places is a name everywhere else. The same text keeps its tree
//! when its names become such words (`renamed`), and it often holds one directly after a value, a
//! `?`, a block, an element or a lambda (`words_after`, which counts them). Not random at all:
//! each such word in each form and place, and each pair of them (`keywords_as_names`).
//! Neither is each text that breaks off with a `new()` below it, whose type the parser looks for in what
//! it read before (`new_below_broken_text`), nor each beginning of markup in a hole that nothing closes
//! (`markup_in_an_open_hole`).
//!
//! Each case runs on a thread with a 1 MiB stack; a failure prints its seed, its case index
//! and its input, minimized and whole, and the command that runs it alone (see
//! `laros_test_support::fuzz::Fuzz`, which also says how to run for longer).

mod attribute_advice;
mod bare_braces;
mod broken_lines;
mod clause_on_the_next_line;
mod generated;
mod growth;
mod inside_something_unfinished;
mod invariants;
mod keywords_as_names;
mod known_failures;
mod line_breaks;
mod literals;
mod markup_in_an_open_hole;
mod mixed_texts;
mod mutated;
mod new_below_broken_text;
mod printed;
mod renamed;
mod required;
mod several_names_in_something_unfinished;
mod silent;
mod stray_character_before_an_operator;
mod suggested_edits;
mod tree_shape;
mod well_formed;
mod words_after;
mod wrong_parts;

pub(crate) use invariants::check_input;
