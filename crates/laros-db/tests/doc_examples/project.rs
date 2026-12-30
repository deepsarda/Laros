//! The project a whole file is looked up in: the other files the document prints, and those it
//! only names.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::LazyLock;

use laros_base::FilePath;
use laros_db::LarosDb;
use laros_docs::BlockEvent;

use super::whole_files::WholeFile;

/// The files that the examples import or call and that the document prints in no example: an
/// image, a file in another language, and a file of `db/` that its section leaves to the
/// reader. Each holds just what the examples use.
pub(crate) const NOT_PRINTED: &[(&str, &str)] = &[
    ("app-icon.png", ""),
    ("routes/hero.png", ""),
    ("routes/tour/intro.mp4", ""),
    ("search.svg", ""),
    // "The file is ui/banner.component.lr", says the page that writes it in another case.
    (
        "ui/banner.component.lr",
        "component Banner() { <p>Banner</p> }\n",
    ),
    (
        "db/auth.lr",
        r#"record AuthUser { string id; string name }
@reads()
function AuthUser? userFor(string token) { return null }
@writes()
function void end(string token) { }
"#,
    ),
    (
        "db/bookings.lr",
        r#"import { UserId } from "~/identity.server"
newtype BookingId(string)
record Booking { BookingId id; UserId booker; ZonedDateTime starts }
@reads()
function List<Booking> startingWithin(Duration least) { return [] }
"#,
    ),
    (
        "db/chats.lr",
        r#"import { UserId } from "~/identity.server"
import { Message, Speaker } from "~/routes/chat/chat.server"
@reads()
function List<Message> messages(UserId owner) { return [] }
@writes()
function void add(UserId owner, string id, Speaker by, string text) { }
"#,
    ),
    (
        "db/clients.lr",
        r#"newtype ClientId(string)
@reads()
function boolean overQuota(ClientId id) { return false }
"#,
    ),
    (
        "db/devices.lr",
        r#"import { UserId } from "~/identity.server"
@reads()
function List<PushSubscription> of(UserId owner) { return [] }
@writes()
function void save(UserId owner, PushSubscription device) { }
@writes()
function void forget(Url endpoint) { }
"#,
    ),
    (
        "db/orgs.lr",
        r#"import { UserId } from "~/identity.server"
newtype OrgId(string)
@reads()
function OrgId firstOf(UserId user) { return OrgId("o_1") }
"#,
    ),
    (
        "db/quota.lr",
        r#"import { UserId } from "~/identity.server"
@reads()
function number left(UserId owner) { return 1 }
@writes()
function void use(UserId owner) { }
"#,
    ),
];

/// The binding files that the document prints, each by its path. One that several sections add to has all that they
/// print, without the lines that say `...`.
static BINDING_FILES: LazyLock<BTreeMap<String, String>> = LazyLock::new(|| {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let document = laros_docs::read_design_doc(&root).expect("the document");
    let mut files: BTreeMap<String, String> = BTreeMap::new();
    for block in laros_docs::scan_blocks(&document).expect("its blocks") {
        let BlockEvent::CodeFence { info, content, .. } = block else {
            continue;
        };
        let (first, code) = content.split_once('\n').unwrap_or((&content, ""));
        let path = first
            .trim_start_matches(|c: char| !c.is_alphabetic())
            .split([',', ':', ' '])
            .next()
            .unwrap_or_default();
        if info != "ts" || !path.starts_with("bindings/") || first.contains("(a sketch") {
            continue;
        }
        let file = files.entry(path.to_owned()).or_default();
        for line in code.lines().filter(|line| line.trim() != "...") {
            file.push_str(line);
            file.push('\n');
        }
    }
    files
});

/// The config file of an app that has every variable the examples read, and every outside service
/// they name. Each section prints the part of its config that it's about, so none of them declares
/// them all.
const CONFIG: (&str, &str) = (
    "app.config.lr",
    concat!(
        "config {\n",
        "  env {\n",
        "    string databaseUrl\n",
        "    @masked string? databaseToken = null\n",
        "    @masked string openaiKey\n",
        "    @masked string ratesKey\n",
        "    @masked string resendKey\n",
        "    @masked string stripeKey\n",
        "    @masked string stripeWebhookSecret\n",
        "    @masked string weatherKey\n",
        "  }\n",
        "  destinations {\n",
        "    blog: Destination { url: \"https://blog.example.com\" }\n",
        "    openai: Destination { url: \"https://api.openai.com\", packages: [\"openai\"] }\n",
        "    rates: Destination { url: \"https://api.rates.example\" }\n",
        "    resend: Destination { url: \"https://api.resend.com\", packages: [\"resend\"] }\n",
        "    stripe: Destination { url: \"https://api.stripe.com\", packages: [\"stripe\"] }\n",
        "    weather: Destination { url: \"https://api.weather.example\" }\n",
        "  }\n",
        "}\n",
    ),
);

/// The project that `file`, one of `files`, is looked up in: itself, at its path, among every
/// file the document names. A path that several examples print is the one [`nearest`] to it.
pub(crate) fn project_of(file: &WholeFile<'_>, files: &[WholeFile<'_>]) -> LarosDb {
    let mut db = LarosDb::default();
    for &(path, text) in NOT_PRINTED {
        db.set_file(file_path(path), text);
    }
    for (path, text) in &*BINDING_FILES {
        db.set_file(file_path(path), text.as_str());
    }
    for path in files.iter().map(|f| f.path).collect::<BTreeSet<_>>() {
        if let Some(printed) = nearest(path, file, files) {
            db.set_file(file_path(path), printed.example.code.as_str());
        }
    }
    db.set_file(file_path(CONFIG.0), CONFIG.1);
    db.set_file(file_path(file.path), file.example.code.as_str());
    db
}

/// The example that prints `path` for a reader of `file`: the one under the most of the
/// headings `file` stands under, and of those the longest, since a section about something else
/// prints less of it.
fn nearest<'a>(
    path: &str,
    file: &WholeFile<'_>,
    files: &'a [WholeFile<'a>],
) -> Option<&'a WholeFile<'a>> {
    files
        .iter()
        .filter(|other| other.path == path)
        .max_by_key(|other| {
            let shared = other
                .example
                .headings
                .iter()
                .zip(&file.example.headings)
                .take_while(|(a, b)| a == b)
                .count();
            (shared, other.example.code.len())
        })
}

pub(crate) fn file_path(path: &str) -> FilePath {
    FilePath::new(path).unwrap_or_else(|e| panic!("`{path}` is no path of a project: {e:?}"))
}
