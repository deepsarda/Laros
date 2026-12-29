//! The project a whole file is looked up in: the other files the document prints, and those it
//! only names.

use std::collections::BTreeSet;

use laros_base::FilePath;
use laros_db::LarosDb;

use super::whole_files::WholeFile;

/// The files that the examples import or call and that the document prints in no example: an
/// image, a file in another language, and a file of `db/` that its section leaves to the
/// reader. Each holds just what the examples use.
pub(crate) const NOT_PRINTED: &[(&str, &str)] = &[
    ("app-icon.png", ""),
    ("routes/hero.png", ""),
    ("routes/tour/intro.mp4", ""),
    ("search.svg", ""),
    // Printed as TypeScript, in part.
    ("bindings/db.ts", ""),
    ("bindings/notes-index.ts", ""),
    ("bindings/posts.queries.ts", ""),
    // "The file is ui/banner.component.lr", says the page that writes it in another case.
    (
        "ui/banner.component.lr",
        "component Banner() { <p>Banner</p> }\n",
    ),
    (
        "db/auth.lr",
        concat!(
            "record AuthUser { string id }\n",
            "@reads\nfunction AuthUser? userFor(string token) { return null }\n",
            "@writes\nfunction void end(string token) { }\n",
        ),
    ),
    (
        "db/bookings.lr",
        "@reads\nfunction number startingWithin(Duration least) { return 0 }\n",
    ),
    (
        "db/chats.lr",
        concat!(
            "@reads\nfunction number messages(string owner) { return 0 }\n",
            "@writes\nfunction void add(string owner, string id) { }\n",
        ),
    ),
    (
        "db/clients.lr",
        "@reads\nfunction boolean overQuota(string id) { return false }\n",
    ),
    (
        "db/devices.lr",
        concat!(
            "@reads\nfunction number of(string owner) { return 0 }\n",
            "@writes\nfunction void save(string owner) { }\n",
            "@writes\nfunction void forget(string endpoint) { }\n",
        ),
    ),
    (
        "db/orgs.lr",
        "@reads\nfunction string firstOf(string user) { return user }\n",
    ),
    (
        "db/quota.lr",
        concat!(
            "@reads\nfunction number left(string owner) { return 1 }\n",
            "@writes\nfunction void use(string owner) { }\n",
        ),
    ),
];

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
