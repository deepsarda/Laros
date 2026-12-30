//! What a test of `post?.author` says: "`post?.author` and `post.author` are the same path, so a test of one also holds
//! for the other. A test that only passes when `post?.author` isn't `null` says that `post` isn't `null` either"
//! (Language specification → Expressions → is, rule 5).

mod asking_again;
mod how_long_it_holds;
mod of_personal_data;
mod what_it_leaves_open;
mod what_it_says;

use laros_diagnostics::messages::T014;

use crate::programs::Says;
use crate::rows_in_a_project::InProject;

const POSTS: (&str, &str) = (
    "lib/posts.lr",
    "\
record Address { string city; string? zip }
record Person { string name; string? nick; Address home; Address? work; boolean isActive }
record Mod { string name; number since }
union Author = type Person | type Mod
union Kind = News | Event
record Post { number id; string title; string? kind; Kind sort; Author? by; Person? author; Person editor; List<string> tags; Post? next }
",
);

/// A row stands in a function whose `post` may be `null`, beside one that's always `there`.
const MAYBE: InProject<'static> = InProject {
    path: "lib/show.lr",
    item: "show",
    before: "\
import { Post, Person, Mod, Kind } from \"~/lib/posts\"
function string greet(string name) { return name }
function string later(() => string what) { return what() }
function string show(Post? post, Post there, string? word, boolean flag) {",
    after: "  return \"\"\n}\n",
    beside: &[POSTS],
    without_a_type: &[],
};

/// A row stands in a function whose `post` is always there.
const ALWAYS: InProject<'static> = InProject {
    before: "\
import { Post } from \"~/lib/posts\"
function string show(Post post) {",
    ..MAYBE
};

fn may_be_null_before(inner: &'static str, name: &'static str) -> Says {
    T014::NullableReceiver { inner, name }.into()
}

/// What's said of `post.title`.
fn post_may_be_null() -> Says {
    may_be_null_before("Post", "title")
}
