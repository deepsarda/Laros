//! Where the marks stand. A terminal gives most characters one column, some two and some none, so
//! a mark's column isn't the number of characters before it ("The marks stand under the right
//! characters": `docs/errors.md`, What an error looks like).

use crate::assert_rows;

/// "A tab is printed as two spaces", wherever it stands: it doesn't go on to a tab stop.
#[test]
fn a_tab_is_two_spaces_wide() {
    assert_rows(&[
        ("\tif («a» = b) {\n", "  if (a = b) {", "      ^"),
        ("\t\tif («a» = b) {\n", "    if (a = b) {", "        ^"),
        (" \tif («a» = b) {\n", "   if (a = b) {", "       ^"),
        ("a\tb\tc «=» d\n", "a  b  c = d", "        ^"),
        // In the marked part, at its start, and all of it.
        ("a «b\tc» d\n", "a b  c d", "  ^^^^"),
        ("a«\tb» c\n", "a  b c", " ^^^"),
        ("a«\t»b\n", "a  b", " ^^"),
    ]);
}

/// The letters of Chinese, Japanese and Korean are two columns wide, and so are the full-width
/// forms of others. The half-width forms are one.
#[test]
fn a_wide_letter_counts_for_two() {
    assert_rows(&[
        (
            "string s = \"字典\" «+» 1\n",
            "string s = \"字典\" + 1",
            "                  ^",
        ),
        (
            "string s = «\"字典\"» + 1\n",
            "string s = \"字典\" + 1",
            "           ^^^^^^",
        ),
        ("\"ひらカナ\" «+» 1\n", "\"ひらカナ\" + 1", "           ^"),
        ("\"한국어\" «+» 1\n", "\"한국어\" + 1", "         ^"),
        ("\"ＡＢ！\" «+» 1\n", "\"ＡＢ！\" + 1", "         ^"),
        ("\"、。「」\" «+» 1\n", "\"、。「」\" + 1", "           ^"),
        // Past the first 65,536 characters.
        ("\"𠀀𠮷\" «+» 1\n", "\"𠀀𠮷\" + 1", "       ^"),
        ("\"ｶﾅ\" «+» 1\n", "\"ｶﾅ\" + 1", "     ^"),
    ]);
}

/// The letters and signs of most other scripts are one column wide, however many bytes they take.
#[test]
fn a_letter_of_several_bytes_counts_for_one() {
    assert_rows(&[
        (
            "\"café ñandú\" «+» 1\n",
            "\"café ñandú\" + 1",
            "             ^",
        ),
        ("\"Привет\" «+» 1\n", "\"Привет\" + 1", "         ^"),
        ("\"Ωμέγα\" «+» 1\n", "\"Ωμέγα\" + 1", "        ^"),
        ("\"שלום\" «+» 1\n", "\"שלום\" + 1", "       ^"),
        ("“₹20” → «x»\n", "“₹20” → x", "        ^"),
        ("«“Asha”» + 1\n", "“Asha” + 1", "^^^^^^"),
    ]);
}

#[test]
fn an_emoji_counts_for_two() {
    assert_rows(&[
        ("\"😀\" «+» 1\n", "\"😀\" + 1", "     ^"),
        ("\"👋🚀🎉\" «+» 1\n", "\"👋🚀🎉\" + 1", "         ^"),
        ("«😀😀» + 1\n", "😀😀 + 1", "^^^^"),
        // Some stand among signs that are one column wide.
        ("\"✅⭐⏰\" «+» 1\n", "\"✅⭐⏰\" + 1", "         ^"),
        ("\"✓★\" «+» 1\n", "\"✓★\" + 1", "     ^"),
    ]);
}

/// One of each group of characters that a terminal draws two columns wide, and of the groups around
/// them that take one (Unicode's `East_Asian_Width`).
#[test]
fn each_character_counts_for_the_columns_a_terminal_gives_it() {
    const WIDE: &str = "ᄀ⺀、ぁんァヶㄱ㈀㍿㐀一龥ꀀꥠ가힣豈︰！￠𠀀𲎯😀👋🤔🪐🟢🚀🀄🃏🈁✅⌚➕⬛";
    const NARROW: &str = "é×÷°±§¶†•…‰←→─│■□▲○●◎★☆♀♂♪✓✔❤☀☎©®™½²№℃Ωяשم₹€｡ｱﾝﾡ𝒳𐍈";
    let rows = |characters: &str, marks: &str| -> Vec<(String, String, String)> {
        let behind = " ".repeat(marks.len() + 1);
        characters
            .chars()
            .flat_map(|ch| {
                [
                    (format!("«{ch}» x\n"), format!("{ch} x"), marks.to_owned()),
                    (
                        format!("{ch} «x»\n"),
                        format!("{ch} x"),
                        format!("{behind}^"),
                    ),
                ]
            })
            .collect()
    };
    assert_rows(&rows(WIDE, "^^"));
    assert_rows(&rows(NARROW, "^"));
}

/// An accent written as a character of its own stands on the letter before it, and takes no column.
#[test]
fn an_accent_that_combines_counts_for_none() {
    assert_rows(&[
        ("\"cafe\u{301}\" «+» 1\n", "\"cafe\u{301}\" + 1", "       ^"),
        ("«cafe\u{301}» + 1\n", "cafe\u{301} + 1", "^^^^"),
        ("«e\u{301}»te\u{301} + 1\n", "e\u{301}te\u{301} + 1", "^"),
        // Several on one letter, and one on a wide letter.
        (
            "\"a\u{302}\u{323}\u{301}b\" «+» 1\n",
            "\"a\u{302}\u{323}\u{301}b\" + 1",
            "     ^",
        ),
        ("\"か\u{3099}\" «+» 1\n", "\"か\u{3099}\" + 1", "     ^"),
    ]);
}

/// The vowel signs and the joining sign of Hindi, Thai's vowels and tones, and the vowels of Arabic
/// and Hebrew are characters of their own. Those above or below a letter take no column.
#[test]
fn a_sign_above_or_below_its_letter_counts_for_none() {
    assert_rows(&[
        // न म स ◌् त ◌े
        ("\"नमस्ते\" «+» 1\n", "\"नमस्ते\" + 1", "       ^"),
        ("«नमस्ते» + 1\n", "नमस्ते + 1", "^^^^"),
        // ह ◌ि न ◌् द ◌ी: two of its signs stand beside their letters.
        ("\"हिन्दी\" «+» 1\n", "\"हिन्दी\" + 1", "        ^"),
        // ท ◌ี ◌่ น ◌ี ◌่
        ("\"ที่นี่\" «+» 1\n", "\"ที่นี่\" + 1", "     ^"),
        // م ◌َ ر ◌ْ ح
        (
            "\"م\u{64e}ر\u{652}ح\" «+» 1\n",
            "\"م\u{64e}ر\u{652}ح\" + 1",
            "      ^",
        ),
    ]);
}

/// "The two joiners that Hindi, Persian and other scripts need for their spelling (U+200C and
/// U+200D) are printed as they are." They take no column.
#[test]
fn the_two_joiners_print_as_they_are_and_count_for_none() {
    assert_rows(&[
        (
            "\"क\u{94d}\u{200d}ष\" «+» 1\n",
            "\"क\u{94d}\u{200d}ष\" + 1",
            "     ^",
        ),
        ("«क\u{94d}\u{200d}ष» + 1\n", "क\u{94d}\u{200d}ष + 1", "^^"),
        (
            "\"می\u{200c}خواهم\" «+» 1\n",
            "\"می\u{200c}خواهم\" + 1",
            "          ^",
        ),
        // Where one joins nothing, it still doesn't move the marks.
        (
            "ab\u{200c}\u{200d}c «+» 1\n",
            "ab\u{200c}\u{200d}c + 1",
            "    ^",
        ),
    ]);
}

/// A family is joined from three emoji, and a skin tone or a sign for color follows its emoji. Where
/// the marks behind one stand isn't said, since terminals draw them in different widths. What stands
/// before one, and the line itself, are as in every other text.
#[test]
fn an_emoji_joined_from_several_prints_as_it_is() {
    for emoji in [
        "👨\u{200d}👩\u{200d}👧",
        "👍🏽",
        "❤\u{fe0f}",
        "1\u{fe0f}\u{20e3}",
        "🇮🇳",
    ] {
        assert_rows(&[(
            format!("«elif» \"{emoji}\"\n"),
            format!("elif \"{emoji}\""),
            String::from("^^^^"),
        )]);
        let behind = crate::Mistake::read(&format!("\"{emoji}\" «+» 1\n")).unwrap();
        let [source, marks] = behind.rows().unwrap();
        assert_eq!(source, format!("\"{emoji}\" + 1"));
        assert_eq!(marks.trim_start(), "^");
    }
}

/// A byte-order mark at a file's start is no part of its first line. Anywhere else it's an invisible
/// character like others.
#[test]
fn a_byte_order_mark_before_the_first_line_is_not_shown_or_counted() {
    assert_rows(&[
        ("\u{feff}«let» a = 1\n", "let a = 1", "^^^"),
        ("\u{feff}let «a» = 1\n", "let a = 1", "    ^"),
        ("\u{feff}let a = 1«»", "let a = 1", "         ^"),
        ("\u{feff}a\nlet «b» = 1\n", "let b = 1", "    ^"),
        ("\u{feff}\t字 «b» = 1\r\n", "  字 b = 1", "     ^"),
        ("a\n\u{feff}let «b» = 1\n", "�let b = 1", "     ^"),
        ("\u{feff}\u{feff}let «b» = 1\n", "�let b = 1", "     ^"),
    ]);
}

/// A line may end in a carriage return and a line feed. Neither is shown or counted.
#[test]
fn a_file_of_windows_line_breaks_prints_like_any_other() {
    assert_rows(&[
        (
            "a\r\n  } «elif» (total > 100) {\r\nb\r\n",
            "  } elif (total > 100) {",
            "    ^^^^",
        ),
        // At a line's end, the line break itself, and over several lines.
        (
            "number a = 1 +«»\r\n}\r\n",
            "number a = 1 +",
            "              ^",
        ),
        (
            "number a = 1 +«\r\n»}\r\n",
            "number a = 1 +",
            "              ^",
        ),
        (
            "a\r\n<p «class=\"a\r\n b\"»>\r\n",
            "<p class=\"a",
            "   ^^^^^^^^",
        ),
        // The last line, with no line break.
        ("a\r\nb «c»", "b c", "  ^"),
        ("a\r\nb c«»", "b c", "   ^"),
        // Spaces before the line break, and a range that starts inside of one.
        ("a «b»  \r\nc\r\n", "a b", "  ^"),
        ("a b\r«\n»c\r\n", "a b", "   ^"),
    ]);
}
