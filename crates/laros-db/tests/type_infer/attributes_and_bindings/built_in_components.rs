//! The components that no code imports, and an imported SVG: the props that the chapters give them (API reference → 12.5
//! Events, 13.3 Files, folders and routes, 14.2 Error boundaries and 14.3 Built-in components).

use laros_base::Name;
use laros_diagnostics::messages::{T010, T023, T026};
use laros_diagnostics::{Arg, Code, NoteId};

use crate::programs::{Program, Says, does_not_fit, types_of_generic_tags, wrong_errors};
use crate::rows_in_a_project::InProject;

const PAGE: InProject<'_> = InProject {
    path: "ui/page.component.lr",
    item: "Page",
    before: "\
import hero from \"./hero.png\"
import SearchIcon from \"./search.svg\"
record Contact { string id; string name }
component Page(
  List<Contact> contacts, string text, List<string> chunks, string? name, number count, boolean editing,
  ImageAsset cover, Url site, void done(), void bottom(boolean atBottom),
) {",
    after: "}",
    beside: &[("ui/hero.png", ""), ("ui/search.svg", "<svg></svg>")],
    without_a_type: &[],
};

fn missing(component: &'static str, prop: &'static str) -> Says {
    T023::MissingProp { component, prop }.into()
}

/// A component that needs content. Nobody can declare its `children` as `Markup?`, so the help doesn't say that.
fn needs_content(component: &'static str) -> Says {
    T023::BuiltInNeedsContent { component }.into()
}

/// One that has no `children`.
fn takes_no_content(component: &'static str) -> Says {
    T023::BuiltInTakesNoContent { component }.into()
}

/// A `<Window>` or a `<Document>`, which has no prop at all.
fn only_events(component: &'static str, prop: &'static str) -> Says {
    T023::BuiltInTakesOnlyEvents { component, prop }.into()
}

/// What each one takes, as it's written on its tag, in the order of its chapter.
const TAKES: [(&str, &[&str]); 7] = [
    (
        "Modal",
        &["open", "label", "on:close", "closeOnBackdrop", "class"],
    ),
    (
        "VirtualList",
        &[
            "items",
            "rowKey",
            "row",
            "estimatedRowHeight",
            "overscan",
            "gap",
            "horizontal",
            "class",
        ],
    ),
    (
        "FollowBottom",
        &["on:atBottomChanged", "threshold", "class"],
    ),
    ("Markdown", &["text", "class"]),
    ("Image", &["src", "alt", "sizes", "loading", "class"]),
    ("SearchIcon", &["alt", "class"]),
    ("Boundary", &["show"]),
];

/// The help says what `component` takes besides what the tag has `passed`, with `nearest` first when one is spelled
/// almost like `prop`.
fn unknown(
    component: &'static str,
    prop: &'static str,
    passed: &[&'static str],
    nearest: Option<&'static str>,
) -> Says {
    let takes = TAKES.iter().find(|(name, _)| *name == component);
    let (_, takes) = takes.expect("a component of the table");
    let is_other = |it: &&str| !passed.contains(it) && Some(*it) != nearest;
    let others = takes.iter().copied().filter(is_other);
    let left = nearest.into_iter().chain(others);
    let left = Arg::names(NoteId::Names, left.map(Name::new));
    T023::UnknownProp {
        component,
        prop,
        left,
    }
    .into()
}

fn no_text(component: &'static str, prop: &'static str, expected: &'static str) -> Says {
    T023::PropIsNoText {
        component,
        prop,
        expected,
    }
    .into()
}

fn mismatch(expected: &'static str, found: &'static str) -> Says {
    does_not_fit(found, expected).into()
}

/// The page with `row` in it.
fn with_page<T>(row: &str, check: impl Fn(Program<'_>) -> T) -> T {
    let source = format!("{}\n{row}\n{}", PAGE.before, PAGE.after);
    check(Program {
        path: PAGE.path,
        item: PAGE.item,
        source: &source,
        beside: PAGE.beside,
    })
}

#[test]
fn a_modal_has_content_and_a_label_and_is_told_whether_it_is_open() {
    PAGE.assert_types(&[
        (
            "<Modal open=@{editing} label=\"Rename the list\" on:close=@{() => done()}><p>Name</p></Modal>",
            &["editing: boolean", "done(): void", "() => done(): () => void"],
        ),
        (
            "<Modal open label=@{text} closeOnBackdrop=@{true} class=@{name}>@{text}</Modal>",
            &[
                "text: string",
                "true: boolean",
                "name: string?",
                "text: string",
            ],
        ),
    ]);
    PAGE.assert_mistakes(vec![
        (
            "<«Modal» label=\"Rename\">a</Modal>",
            missing("Modal", "open"),
            "<Modal open=@{editing} label=\"Rename\">a</Modal>",
        ),
        (
            "<«Modal» open=@{editing}>a</Modal>",
            missing("Modal", "label"),
            "<Modal open=@{editing} label=\"\">a</Modal>",
        ),
        (
            "<«Modal» open=@{editing} label=\"Rename\" />",
            needs_content("Modal"),
            "<Modal open=@{editing} label=\"Rename\"><p></p></Modal>",
        ),
        (
            "<Modal open=@{«text»} label=\"Rename\">a</Modal>",
            mismatch("boolean", "string"),
            "<Modal open=@{text != \"\"} label=\"Rename\">a</Modal>",
        ),
        (
            "<Modal «open»=\"true\" label=\"Rename\">a</Modal>",
            no_text("Modal", "open", "boolean"),
            "<Modal open label=\"Rename\">a</Modal>",
        ),
        (
            "<Modal open label=@{«name»}>a</Modal>",
            mismatch("string", "string?"),
            "<Modal open label=@{name ?? \"Rename\"}>a</Modal>",
        ),
        // What it's called is its `label`, and what's inside is its content.
        (
            "<Modal open label=\"Rename\" «title»=\"Rename\">a</Modal>",
            unknown("Modal", "title", &["open", "label"], None),
            "<Modal open label=\"Rename\"><h2>Rename</h2></Modal>",
        ),
        (
            "<Modal open label=\"Rename\">a<slot «footer»>b</slot></Modal>",
            unknown("Modal", "footer", &["open", "label"], None),
            "<Modal open label=\"Rename\">a<footer>b</footer></Modal>",
        ),
        (
            "<Modal open label=\"Rename\" on:close=@{done} closeOnBackdrop class=\"wide\" «title»=\"Rename\">a</Modal>",
            T023::NoPropLeft {
                component: "Modal",
                prop: "title",
            }
            .into(),
            "<Modal open label=\"Rename\" on:close=@{done} closeOnBackdrop class=\"wide\">a</Modal>",
        ),
        // Its one event is `close`, and `on:` stands in front of it.
        (
            "<Modal open label=\"Rename\" «onClose»=@{done}>a</Modal>",
            unknown("Modal", "onClose", &["open", "label"], Some("on:close")),
            "<Modal open label=\"Rename\" on:close=@{done}>a</Modal>",
        ),
        (
            "<Modal open label=\"Rename\" «on:click»=@{done}>a</Modal>",
            unknown("Modal", "click", &["open", "label"], None),
            "<Modal open label=\"Rename\"><button on:click=@{done}>a</button></Modal>",
        ),
        (
            "<Modal open label=\"Rename\" on:close=@{«bottom»}>a</Modal>",
            mismatch("() => void", "(boolean) => void"),
            "<Modal open label=\"Rename\" on:close=@{() => bottom(false)}>a</Modal>",
        ),
    ]);
}

#[test]
fn a_virtual_list_reads_the_type_of_its_rows_from_its_items() {
    const CONTACTS: &str = "<VirtualList items=@{contacts} rowKey=@{(Contact c) => c.id} row=@{(Contact c) => <p>@{c.name}</p>} class=\"contacts\" />";
    PAGE.assert_types(&[
        (
            CONTACTS,
            &[
                "contacts: List<Contact>",
                "c: Contact",
                "c.id: string",
                "(Contact c) => c.id: (Contact) => string",
                "c: Contact",
                "c.name: string",
                "<p>@{c.name}</p>: Markup",
                "(Contact c) => <p>@{c.name}</p>: (Contact) => Markup",
            ],
        ),
        // A text is markup too.
        (
            "<VirtualList items=@{chunks} rowKey=@{(string c) => c.length} row=@{(string c) => c} estimatedRowHeight=@{20} overscan=@{1} gap=@{4} horizontal />",
            &[
                "chunks: List<string>",
                "c: string",
                "c.length: number",
                "(string c) => c.length: (string) => number",
                "c: string",
                "(string c) => c: (string) => Markup",
                "20: number",
                "1: number",
                "4: number",
            ],
        ),
    ]);
    assert_eq!(
        with_page(CONTACTS, types_of_generic_tags),
        Ok(vec!["VirtualList <Contact, string>".to_owned()])
    );
    PAGE.assert_mistakes(vec![
        (
            "<«VirtualList» items=@{contacts} row=@{(Contact c) => c.name} />",
            missing("VirtualList", "rowKey"),
            "<VirtualList items=@{contacts} rowKey=@{(Contact c) => c.id} row=@{(Contact c) => c.name} />",
        ),
        (
            "<«VirtualList» items=@{contacts} rowKey=@{(Contact c) => c.id} />",
            missing("VirtualList", "row"),
            "<VirtualList items=@{contacts} rowKey=@{(Contact c) => c.id} row=@{(Contact c) => nothing} />",
        ),
        (
            "<VirtualList items=@{contacts} rowKey=@{(string «c») => c} row=@{(Contact c) => c.name} />",
            T010::LambdaParam {
                name: "c",
                written: "string",
                given: "Contact",
            }
            .into(),
            "<VirtualList items=@{chunks} rowKey=@{(string c) => c} row=@{(string c) => c} />",
        ),
        (
            "<VirtualList items=@{chunks} rowKey=@{(string c) => c} row=@{(string c) => c} «gap»=\"4\" />",
            no_text("VirtualList", "gap", "number"),
            "<VirtualList items=@{chunks} rowKey=@{(string c) => c} row=@{(string c) => c} gap=@{4} />",
        ),
        (
            "<VirtualList items=@{chunks} rowKey=@{(string c) => c} row=@{(string c) => c} «overscn»=@{4} />",
            unknown("VirtualList", "overscn", &["items", "rowKey", "row"], Some("overscan")),
            "<VirtualList items=@{chunks} rowKey=@{(string c) => c} row=@{(string c) => c} overscan=@{4} />",
        ),
        (
            "<«VirtualList» items=@{chunks} rowKey=@{(string c) => c} row=@{(string c) => c}>a</VirtualList>",
            takes_no_content("VirtualList"),
            "<VirtualList items=@{chunks} rowKey=@{(string c) => c} row=@{(string c) => c}></VirtualList>",
        ),
    ]);
    // `key` on a component means "start this instance over", so it takes no function.
    let key_for_row_key =
        "<«VirtualList» items=@{chunks} key=@{«(string c) => c»} row=@{(string c) => c} />";
    let says = [
        missing("VirtualList", "rowKey"),
        T026::NotAText {
            attribute: "key",
            found: "(string) => string",
        }
        .into(),
    ];
    let difference = with_page(key_for_row_key, |page| wrong_errors(page, &says));
    assert_eq!(difference, None);
}

#[test]
fn a_follow_bottom_has_content_and_says_when_the_reader_is_at_its_end() {
    PAGE.assert_types(&[
        ("<FollowBottom>@{text}</FollowBottom>", &["text: string"]),
        (
            "<FollowBottom threshold=@{20} on:atBottomChanged=@{bottom} class=\"chat\"><p>Hi</p></FollowBottom>",
            &["20: number", "bottom: (boolean) => void"],
        ),
    ]);
    PAGE.assert_mistakes(vec![
        (
            "<«FollowBottom» />",
            needs_content("FollowBottom"),
            "<FollowBottom>Hi</FollowBottom>",
        ),
        (
            "<FollowBottom «threshold»=\"20\">Hi</FollowBottom>",
            no_text("FollowBottom", "threshold", "number"),
            "<FollowBottom threshold=@{20}>Hi</FollowBottom>",
        ),
        (
            "<FollowBottom on:atBottomChanged=@{(number «n») => done()}>Hi</FollowBottom>",
            T010::LambdaParam {
                name: "n",
                written: "number",
                given: "boolean",
            }
            .into(),
            "<FollowBottom on:atBottomChanged=@{(boolean isThere) => done()}>Hi</FollowBottom>",
        ),
        (
            "<FollowBottom «on:scroll»=@{done}>Hi</FollowBottom>",
            unknown("FollowBottom", "scroll", &[], None),
            "<FollowBottom><p on:scroll=@{done}>Hi</p></FollowBottom>",
        ),
    ]);
}

#[test]
fn markdown_takes_a_text_or_the_chunks_of_one() {
    PAGE.assert_types(&[
        ("<Markdown text=\"*Hi*\" />", &[]),
        ("<Markdown text=@{text} />", &["text: string"]),
        (
            "<Markdown text=@{chunks} class=\"answer\" />",
            &["chunks: List<string>"],
        ),
    ]);
    PAGE.assert_mistakes(vec![
        (
            "<«Markdown» class=\"answer\" />",
            missing("Markdown", "text"),
            "<Markdown text=\"\" class=\"answer\" />",
        ),
        (
            "<Markdown text=@{«count»} />",
            mismatch("MarkdownText", "number"),
            "<Markdown text=\"@{count}\" />",
        ),
        (
            "<Markdown text=@{«name»} />",
            T010::MaybeNull { found: "string?" }.into(),
            "<Markdown text=@{name ?? \"\"} />",
        ),
        (
            "<«Markdown» text=@{text}>Hi</Markdown>",
            takes_no_content("Markdown"),
            "<Markdown text=@{text}></Markdown>",
        ),
        // Which HTML it lets through is fixed.
        (
            "<Markdown text=@{text} «allow»=@{text} />",
            unknown("Markdown", "allow", &["text"], None),
            "<Markdown text=@{text} class=@{text} />",
        ),
    ]);
    // The text goes into the prop, and not between the tags.
    let says = [takes_no_content("Markdown"), missing("Markdown", "text")];
    let between_the_tags = "<««Markdown»»>*Hi*</Markdown>";
    let difference = with_page(between_the_tags, |page| wrong_errors(page, &says));
    assert_eq!(difference, None);
}

#[test]
fn an_image_takes_an_imported_file_and_its_text() {
    PAGE.assert_types(&[
        (
            "<Image src=@{cover} alt=\"Our office\" />",
            &["cover: ImageAsset"],
        ),
        (
            "<Image src=@{cover} alt=\"\" sizes=\"50vw\" loading=@{Priority} class=\"hero\" />",
            &["cover: ImageAsset", "Priority: ImageLoading"],
        ),
        (
            "<Image src=@{cover} alt=@{text} loading=@{if (editing) Eager else Lazy} />",
            &[
                "cover: ImageAsset",
                "text: string",
                "editing: boolean",
                "Eager: ImageLoading",
                "Lazy: ImageLoading",
                "if (editing) Eager else Lazy: ImageLoading",
            ],
        ),
    ]);
    PAGE.assert_mistakes(vec![
        (
            "<«Image» alt=\"Our office\" />",
            missing("Image", "src"),
            "<Image src=@{hero} alt=\"Our office\" />",
        ),
        // The one accessibility rule that stops the build, so its sentence will be another one.
        (
            "<«Image» src=@{cover} />",
            Says::Something(Code::T023),
            "<Image src=@{cover} alt=\"\" />",
        ),
        // A picture whose address is known only while the app runs goes in an `<img>`.
        (
            "<Image src=@{«text»} alt=\"\" />",
            mismatch("ImageAsset", "string"),
            "<img src=@{site} alt=\"\" />",
        ),
        (
            "<Image «src»=\"/hero.png\" alt=\"\" />",
            no_text("Image", "src", "ImageAsset"),
            "<img src=\"/hero.png\" alt=\"\" />",
        ),
        (
            "<Image src=@{cover} alt=\"\" «loading»=\"lazy\" />",
            no_text("Image", "loading", "ImageLoading"),
            "<Image src=@{cover} alt=\"\" loading=@{Lazy} />",
        ),
        (
            "<Image src=@{cover} alt=\"\" «width»=@{200} />",
            unknown("Image", "width", &["src", "alt"], None),
            "<Image src=@{cover} alt=\"\" sizes=\"200px\" />",
        ),
        (
            "<«Image» src=@{cover} alt=\"\">Our office</Image>",
            takes_no_content("Image"),
            "<Image src=@{cover} alt=\"Our office\"></Image>",
        ),
    ]);
}

#[test]
fn an_imported_svg_takes_its_text_and_a_class() {
    PAGE.assert_types(&[
        ("<SearchIcon alt=\"Search\" class=\"icon\" />", &[]),
        (
            "<SearchIcon alt=@{text} class=@{name} />",
            &["text: string", "name: string?"],
        ),
    ]);
    PAGE.assert_mistakes(vec![
        // As of an `<Image>`.
        (
            "<«SearchIcon» class=\"icon\" />",
            Says::Something(Code::T023),
            "<SearchIcon alt=\"\" class=\"icon\" />",
        ),
        (
            "<SearchIcon alt=\"\" «size»=@{20} />",
            unknown("SearchIcon", "size", &["alt"], None),
            "<SearchIcon alt=\"\" />",
        ),
        (
            "<SearchIcon alt=\"Search\" «on:click»=@{done} />",
            unknown("SearchIcon", "click", &["alt"], None),
            "<button on:click=@{done}><SearchIcon alt=\"Search\" /></button>",
        ),
    ]);
}

#[test]
fn a_boundary_shows_its_fallback_in_place_of_its_content_or_above_it() {
    PAGE.assert_mistakes(vec![
        (
            "<«Boundary» />",
            needs_content("Boundary"),
            "<Boundary>\n@{text}\n@catch (err, ctx) { <p>Quote @{ctx.errorId}</p> }\n</Boundary>",
        ),
        (
            "<Boundary «show»=\"above\">\n@{text}\n@catch (err, ctx) { <p>Sorry</p> }\n</Boundary>",
            no_text("Boundary", "show", "FallbackPlace"),
            "<Boundary show=@{Above}>\n@{text}\n@catch (err, ctx) { <p>Sorry</p> }\n</Boundary>",
        ),
        (
            "<Boundary «fallback»=@{text}>\n<p>Hi</p>\n@catch (err, ctx) { <p>Sorry</p> }\n</Boundary>",
            unknown("Boundary", "fallback", &[], None),
            "<Boundary>\n<p>Hi</p>\n@catch (err, ctx) { <p>@{text}</p> }\n</Boundary>",
        ),
    ]);
}

/// "They take only `on:` bindings and render nothing."
#[test]
fn the_window_and_the_document_take_events_and_nothing_else() {
    PAGE.assert_types(&[
        (
            "<Window on:online=@{() => done()} on:beforeunload=@{done} />",
            &[
                "done(): void",
                "() => done(): () => void",
                "done: () => void",
            ],
        ),
        (
            "<Document on:visibilitychange=@{done} />",
            &["done: () => void"],
        ),
        // Which event it gets is unknown while nobody has saved the types of `dom`.
        (
            "<Window on:keydown=@{(string key) => done()} />",
            &["done(): void", "(string key) => done(): (string) => void"],
        ),
    ]);
    // They have no prop at all, so what the help says of the others' props doesn't fit.
    PAGE.assert_mistakes(vec![
        (
            "<Window «class»=\"wide\" />",
            only_events("Window", "class"),
            "<Window on:keydown=@{(dom.KeyboardEvent e) => done()} />",
        ),
        (
            "<Document «title»=@{text} />",
            only_events("Document", "title"),
            "<Document on:keydown=@{(dom.KeyboardEvent e) => done()} />",
        ),
        (
            "<«Window» on:online=@{done}>Hi</Window>",
            takes_no_content("Window"),
            "<Window on:online=@{done}></Window>",
        ),
        (
            "<Window «onkeydown»=@{done} />",
            only_events("Window", "onkeydown"),
            "<Window on:keydown=@{done} />",
        ),
        // Runs while the page is drawn, and not on the key.
        (
            "<Window on:keydown=@{«done()»} />",
            T026::NotAFunction {
                event: "on:keydown",
                found: "void",
            }
            .into(),
            "<Window on:keydown=@{() => done()} />",
        ),
    ]);
}
