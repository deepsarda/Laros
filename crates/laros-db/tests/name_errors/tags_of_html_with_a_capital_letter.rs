//! A tag of HTML that starts with a capital letter reads as a component's. Where the project has none called
//! that, the quick fix writes the tag.

use laros_diagnostics::messages::F007;

use crate::{Expected, assert_errors, error};

#[test]
fn each_common_tag_in_a_components_place_is_offered_in_lowercase() {
    let tags = [
        "A", "Article", "Aside", "Button", "Div", "Footer", "Form", "H1", "H2", "H3", "H4", "H5",
        "H6", "Header", "Img", "Input", "Label", "Li", "Main", "Nav", "Ol", "Option", "P", "Pre",
        "Section", "Select", "Span", "Table", "Tbody", "Td", "Textarea", "Th", "Thead", "Tr", "Ul",
        "Video",
    ];
    let elements = tags.map(|name| format!("  <«{name}» />\n")).concat();
    let expected: Vec<Expected> = tags
        .iter()
        .map(|&name| error(F007::Component { name }).rewritten_to_do(&name.to_ascii_lowercase()))
        .collect();
    let file = format!("component Card() {{\n{elements}}}\n");
    assert_errors(&[("ui/card.component.lr", &file)], &expected);
}
