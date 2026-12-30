//! An attribute of an HTML element takes what its kind takes: a `boolean`, a `Link`, what a picture or a video comes
//! from, or a text value. `null` leaves any of them out.

use laros_diagnostics::messages::{T010, T011, T026};

use crate::programs::{Around, Says, assert_rows_alone};

use super::{WITH_PROPS, boolean_as_text, mismatch, not_a_text};

fn off_in_quotes(attribute: &str) -> Vec<Says> {
    vec![T026::OffInQuotes { attribute }.into()]
}

fn not_a_link(found: &str) -> Vec<Says> {
    vec![T010::StringForLink { found }.into()]
}

fn not_a_source(attribute: &str, found: &str) -> Vec<Says> {
    vec![T026::NotASource { attribute, found }.into()]
}

fn private(attribute: &str) -> Vec<Says> {
    let found = "Pii<string>";
    vec![T026::Private { attribute, found }.into()]
}

fn list_of_classes() -> Vec<Says> {
    let found = "List<string>";
    vec![T026::Class { found }.into()]
}

fn null_in_a_text() -> Vec<Says> {
    let (shown, ty) = ("subtitle", "string?");
    vec![T011::MaybeNullInText { shown, ty }.into()]
}

fn not_text(found: &str) -> Vec<Says> {
    vec![T011::NotTextInterp { found }.into()]
}

#[test]
fn an_attribute_that_is_on_by_being_there_takes_a_boolean() {
    assert_rows_alone(
        WITH_PROPS,
        &[
            ("<button disabled=@{open}>a</button>", &["open: boolean"]),
            ("<button disabled>a</button>", &[]),
            ("<details open=@{maybe}>a</details>", &["maybe: boolean?"]),
            (
                "<p hidden=@{count == 0}>a</p>",
                &["count: number", "0: number", "count == 0: boolean"],
            ),
            (
                "<label>a <input type=\"checkbox\" checked=@{open} /></label>",
                &["open: boolean"],
            ),
            ("<label>a <input required /></label>", &[]),
        ],
        vec![
            // Text is never `false`: in HTML, `disabled="false"` turns the button off.
            (
                "<button «disabled»=\"false\">a</button>",
                off_in_quotes("disabled"),
            ),
            (
                "<input «required»=\"required\" />",
                off_in_quotes("required"),
            ),
            // Quotes around a value make a text of it.
            (
                "<button «disabled»=\"@{open}\">a</button>",
                off_in_quotes("disabled"),
            ),
            (
                "<input type=\"checkbox\" checked=@{«\"yes\"»} />",
                mismatch("boolean?", "string"),
            ),
            // JavaScript takes 0, `null` and an empty text for `false`.
            (
                "<button disabled=@{«count»}>a</button>",
                mismatch("boolean?", "number"),
            ),
            (
                "<p hidden=@{«tags.length»}>a</p>",
                mismatch("boolean?", "number"),
            ),
            (
                "<button disabled=@{«subtitle»}>a</button>",
                mismatch("boolean?", "string?"),
            ),
        ],
    );
}

#[test]
fn an_attribute_that_says_true_or_false_takes_a_boolean_or_a_text() {
    assert_rows_alone(
        WITH_PROPS,
        &[
            (
                "<button aria-expanded=@{open}>a</button>",
                &["open: boolean"],
            ),
            (
                "<button aria-pressed=@{color == Red}>a</button>",
                &["color: Color", "Red: Color", "color == Red: boolean"],
            ),
            (
                "<button aria-pressed=@{maybe}>a</button>",
                &["maybe: boolean?"],
            ),
            ("<p draggable=@{true}>a</p>", &["true: boolean"]),
            ("<p contenteditable=@{open}>a</p>", &["open: boolean"]),
            (
                "<label>a <textarea spellcheck=@{false}></textarea></label>",
                &["false: boolean"],
            ),
            // In quotes, it's HTML's own text.
            ("<p aria-busy=\"true\">a</p>", &[]),
            ("<button aria-pressed=\"mixed\">a</button>", &[]),
            // Some of them have more words than these two.
            (
                "<a href=\"#top\" aria-current=@{if (open) \"page\" else null}>a</a>",
                &[
                    "open: boolean",
                    "\"page\": string",
                    "null: string?",
                    "if (open) \"page\" else null: string?",
                ],
            ),
            (
                "<table><thead><tr><th aria-sort=@{if (open) \"ascending\" else \"none\"}>a</th></tr></thead></table>",
                &[
                    "open: boolean",
                    "\"ascending\": string",
                    "\"none\": string",
                    "if (open) \"ascending\" else \"none\": string",
                ],
            ),
        ],
        vec![
            (
                "<button aria-pressed=@{«tags»}>a</button>",
                not_a_text("aria-pressed", "List<string>"),
            ),
            (
                "<p aria-label=@{«color»}>a</p>",
                not_a_text("aria-label", "Color"),
            ),
        ],
    );
}

#[test]
fn the_address_of_a_link_is_a_link() {
    assert_rows_alone(
        WITH_PROPS,
        &[
            ("<a href=@{home}>a</a>", &["home: Link"]),
            ("<a href=@{next}>a</a>", &["next: Link?"]),
            ("<a href=\"#top\">a</a>", &[]),
            // An imported file, like a menu to download.
            ("<a href=@{clip}>a</a>", &["clip: FileAsset"]),
            ("<a href=@{cover}>a</a>", &["cover: ImageAsset"]),
            (
                "<a href=\"https://example.com/@{title}\">a</a>",
                &["title: string"],
            ),
            (
                "<form method=\"get\"><button formaction=@{home}>a</button></form>",
                &["home: Link"],
            ),
        ],
        vec![
            ("<a href=@{«title»}>a</a>", not_a_link("string")),
            ("<a href=@{«user.name»}>a</a>", not_a_link("string")),
            ("<a href=@{«subtitle»}>a</a>", not_a_link("string?")),
            ("<a href=@{«site»}>a</a>", not_a_link("Url")),
            // In quotes, it has an error of its own: `personal_data_in_an_address.rs`.
            ("<a href=@{«user.email»}>a</a>", private("href")),
            // Only an `<a>` leads to an imported file, and what someone just picked has no address yet.
            (
                "<button formaction=@{«clip»}>a</button>",
                mismatch("Link?", "FileAsset"),
            ),
            ("<a href=@{«photo»}>a</a>", mismatch("Link?", "Upload")),
        ],
    );
}

#[test]
fn an_address_from_elsewhere_is_made_a_link_first() {
    assert_rows_alone(
        WITH_PROPS,
        &[
            (
                "<a href=@{Link.from(site)}>a</a>",
                &["Link: no type", "site: Url", "Link.from(site): Link"],
            ),
            (
                "<a href=@{Link.parse(title) ?? home}>a</a>",
                &[
                    "Link: no type",
                    "title: string",
                    "Link.parse(title): Link?",
                    "home: Link",
                    "Link.parse(title) ?? home: Link",
                ],
            ),
        ],
        vec![],
    );
}

#[test]
fn a_picture_or_a_video_comes_from_an_address_an_imported_file_or_an_upload() {
    assert_rows_alone(
        WITH_PROPS,
        &[
            ("<img src=@{cover} alt=\"a\" />", &["cover: ImageAsset"]),
            ("<img src=@{small} alt=\"a\" />", &["small: ImageAsset?"]),
            (
                "<img src=@{small ?? cover} alt=\"a\" />",
                &[
                    "small: ImageAsset?",
                    "cover: ImageAsset",
                    "small ?? cover: ImageAsset",
                ],
            ),
            ("<img src=@{photo} alt=\"a\" />", &["photo: Upload"]),
            ("<img src=@{home} alt=\"a\" />", &["home: Link"]),
            // An address on another site, where a link has to say so with `Link.from`.
            ("<img src=@{site} alt=\"a\" />", &["site: Url"]),
            // What the error of a text says to write.
            (
                "<img src=@{Url.parse(title)} alt=\"a\" />",
                &["Url: no type", "title: string", "Url.parse(title): Url?"],
            ),
            ("<img src=\"https://example.com/a.png\" alt=\"a\" />", &[]),
            (
                "<video src=@{clip} poster=@{cover} controls></video>",
                &["clip: FileAsset", "cover: ImageAsset"],
            ),
        ],
        vec![
            (
                "<img src=@{«title»} alt=\"a\" />",
                not_a_source("src", "string"),
            ),
            // That's a text, and `src` takes the picture itself.
            (
                "<img src=@{«cover.url»} alt=\"a\" />",
                not_a_source("src", "string"),
            ),
            (
                "<img src=@{«user»} alt=\"a\" />",
                not_a_source("src", "User"),
            ),
            (
                "<video src=@{clip} poster=@{«title»}></video>",
                not_a_source("poster", "string"),
            ),
        ],
    );
}

#[test]
fn every_other_attribute_takes_a_text_value() {
    assert_rows_alone(
        WITH_PROPS,
        &[
            ("<p title=@{title}>a</p>", &["title: string"]),
            ("<p title=@{subtitle}>a</p>", &["subtitle: string?"]),
            ("<p title=@{slogan}>a</p>", &["slogan: Owned<string>"]),
            ("<p id=@{user.id}>a</p>", &["user: User", "user.id: UserId"]),
            ("<p data-count=@{count}>a</p>", &["count: number"]),
            ("<p data-left=@{left}>a</p>", &["left: number?"]),
            (
                "<p class=\"card @{title} at-@{count}\">a</p>",
                &["title: string", "count: number"],
            ),
            (
                "<p class=@{if (open) \"wide\" else null}>a</p>",
                &[
                    "open: boolean",
                    "\"wide\": string",
                    "null: string?",
                    "if (open) \"wide\" else null: string?",
                ],
            ),
            (
                "<time datetime=@{day.text}>a</time>",
                &["day: PlainDate", "day.text: string"],
            ),
            (
                "<progress value=@{count} max=@{10} aria-label=\"a\"></progress>",
                &["count: number", "10: number"],
            ),
            (
                "<svg viewBox=\"0 0 @{count} 10\"></svg>",
                &["count: number"],
            ),
            ("<p popover id=\"menu\">a</p>", &[]),
            ("<a href=\"#top\" download>a</a>", &[]),
        ],
        vec![
            // Other frameworks have forms for a list of classes.
            ("<p class=@{«tags»}>a</p>", list_of_classes()),
            ("<p class=@{«[\"card\", title]»}>a</p>", list_of_classes()),
            // What a `data-` attribute gets most often, besides text.
            ("<p data-open=@{«open»}>a</p>", boolean_as_text("data-open")),
            (
                "<p data-color=@{«color»}>a</p>",
                not_a_text("data-color", "Color"),
            ),
            (
                "<time datetime=@{«day»}>a</time>",
                not_a_text("datetime", "PlainDate"),
            ),
            ("<p title=@{«user»}>a</p>", not_a_text("title", "User")),
            (
                "<p title=@{«price»}>a</p>",
                not_a_text("title", "Money<Inr>"),
            ),
            ("<p title=@{«user.email»}>a</p>", private("title")),
            ("<p «title»=\"Hi @{user.email}\">a</p>", private("title")),
            // In quotes, `null` leaves nothing out.
            ("<p class=\"card @{«subtitle»}\">a</p>", null_in_a_text()),
            ("<p title=\"On @{«day»}\">a</p>", not_text("PlainDate")),
            ("<p title=\"@{«price»}\">a</p>", not_text("Money<Inr>")),
        ],
    );
}

/// `srcdoc` holds a whole page as text.
#[test]
fn the_page_in_a_frame_is_safe_html() {
    assert_rows_alone(
        WITH_PROPS,
        &[(
            "<iframe srcdoc=@{body} title=\"a\"></iframe>",
            &["body: SafeHtml"],
        )],
        vec![(
            "<iframe srcdoc=@{«title»} title=\"a\"></iframe>",
            mismatch("SafeHtml?", "string"),
        )],
    );
}

/// The one attribute whose element decides: a `<form>` names the form that it sends.
#[test]
fn the_action_of_a_form_is_a_form() {
    let new_task = Around {
        path: "ui/new_task.component.lr",
        item: "NewTask",
        before: "\
record Task { string title }
union Trouble = Broken
component NewTask(Form<Task, void, Trouble> form, void save()) {
",
        after: "\n}\n",
    };
    assert_rows_alone(
        new_task,
        &[(
            "<form action=@{form}><button>a</button></form>",
            &["form: Form<Task, void, Trouble>"],
        )],
        vec![
            // React calls a function there.
            (
                "<form action=@{«save»}><button>a</button></form>",
                vec![
                    T026::FormAction {
                        found: "() => void",
                    }
                    .into(),
                ],
            ),
        ],
    );
}
