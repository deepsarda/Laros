//! The generator's own tests: it reaches every mode and every hazard it's meant to, and a text
//! is a pure function of its seed. That a smooth text is well formed is a test of the parser
//! too, so it's in `laros-syntax`'s `random_inputs`.

use super::generate::{Roughness, Shape, Snippet, snippet, source};
use super::{Rng, corpus, mutate};

fn generated_texts(count: usize) -> Vec<String> {
    let snippets = [
        Snippet::Body,
        Snippet::Content,
        Snippet::Config,
        Snippet::MatchArms,
    ];
    (0..count)
        .map(|i| {
            let mut rng = Rng::for_case(11, i);
            let roughness = Roughness::random(&mut rng);
            if i % 5 == 4 {
                snippet(&mut rng, snippets[i / 5 % snippets.len()], roughness)
            } else {
                source(&mut rng, Shape::ALL[i % Shape::ALL.len()], roughness)
            }
        })
        .collect()
}

#[test]
fn generated_text_reaches_every_mode_and_every_hazard() {
    let texts = generated_texts(3_000);
    let markers = [
        // Each mode's openings.
        "style {", "tokens {", "theme ", "config {", "head {", "\"\"\"", "${", "@{", "<!--", "</",
        "@if (", "@for (", "@match (", "url(", // Hazards.
        "\u{feff}", "\r\n", "\r", "\t", "\u{a0}", "\0", "é", "<é3x>", "<3", "===", "++", "//",
        "1__000", "10px", "\\u{",
    ];
    for marker in markers {
        assert!(
            texts.iter().any(|t| t.contains(marker)),
            "no generated text holds {marker:?}"
        );
    }
    for end in ["<", "\"", "<!--", "@{", "${", "(", "{"] {
        assert!(
            texts.iter().any(|t| t.ends_with(end)),
            "no generated text ends with {end:?}"
        );
    }
    let smooth = (0..200)
        .map(|i| {
            let mut rng = Rng::for_case(12, i);
            source(&mut rng, Shape::Component, Roughness::SMOOTH)
        })
        .filter(|t| t.contains("\r") && !t.contains("\r\n"))
        .count();
    assert_eq!(smooth, 0, "a smooth text holds a lone carriage return");
}

#[test]
fn a_case_is_a_pure_function_of_its_seed_and_index() {
    let make = |seed, index| {
        let mut rng = Rng::for_case(seed, index);
        let roughness = Roughness::random(&mut rng);
        let text = source(&mut rng, Shape::Page, roughness);
        let example = &rng.pick(corpus()).text;
        (text, mutate(&mut rng, example, 3))
    };
    assert_eq!(make(5, 17), make(5, 17));
    assert_ne!(make(5, 17), make(5, 18));
}
