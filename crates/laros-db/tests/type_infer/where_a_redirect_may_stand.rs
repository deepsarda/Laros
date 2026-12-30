//! "`redirect` is where a page ends, written where `notFound` may stand": in the body of a page, a layout or a
//! component. A handler writes `navigate`, and a server function returns a value (API reference → 13.1 Going somewhere).

use laros_diagnostics::Message;
use laros_diagnostics::messages::T018;

use crate::clauses::assert_errors_beside;

const PAGE: &str = "routes/posts/page.lr";
const LAYOUT: &str = "routes/posts/layout.lr";
const COMPONENT: &str = "ui/write.component.lr";
const SERVER: &str = "shop.server.lr";
const ROUTE: &str = "routes/old/route.server.lr";
const LR: &str = "lib/a.lr";

const FILES: &[(&str, &str)] = &[(
    "posts.server.lr",
    r#"newtype UserId(string)
record SessionData { UserId userId }
record Viewer { UserId userId; string name }
record Post { string slug; string title }
record NewPost { string title }

@maxAge(30d)
session SessionData

@identity(user: userId)
function Viewer? currentViewer(SessionData data) { return Viewer { userId: data.userId, name: "Asha" } }

@public
expose function Viewer? getMe() uses Viewer? { return Viewer }

@public
expose function Result<Post, NotFound> getPost(string slug) {
  if (slug == "") { return Err(NotFound) }
  return Ok(Post { slug: slug, title: "A" })
}

@public
expose function Post addPost(NewPost post) { return Post { slug: "a", title: post.title } }
"#,
)];

const NAMES: [&str; 5] = ["Viewer", "Post", "NewPost", "getMe", "getPost"];

/// Imports what a program uses of [`FILES`].
fn imports_for(source: &str) -> String {
    let uses = |name: &&str| {
        let mut words = source.split(|c: char| !c.is_alphanumeric());
        words.any(|word| word == *name)
    };
    let names = NAMES.iter().chain(&["addPost"]).filter(|name| uses(name));
    names
        .map(|name| format!("import {{ {name} }} from \"~/posts.server\"\n"))
        .collect()
}

#[track_caller]
fn assert_errors(rows: Vec<(&'static str, &'static str, Vec<Message>)>) {
    assert_errors_beside(FILES, imports_for, rows);
}

fn on_a_server() -> Vec<Message> {
    vec![T018::RedirectOnServer {}.into()]
}

fn in_a_raw_route() -> Vec<Message> {
    vec![T018::RedirectInRawRoute {}.into()]
}

fn in_a_handler() -> Vec<Message> {
    vec![T018::RedirectInHandler {}.into()]
}

fn in_a_task() -> Vec<Message> {
    vec![T018::RedirectInTask {}.into()]
}

fn in_an_effect() -> Vec<Message> {
    vec![T018::RedirectInEffect {}.into()]
}

fn elsewhere() -> Vec<Message> {
    vec![T018::RaiseOutsideComponent {}.into()]
}

#[test]
fn it_may_stand_wherever_markup_may() {
    assert_errors(vec![
        (PAGE, "page OldPosts() { redirect(\"/\") }", vec![]),
        (
            PAGE,
            "\
page Posts() {
  derived Viewer? me = await getMe()
  if (me == null) { redirect(\"/\") }
  <h1>Your posts</h1>
}",
            vec![],
        ),
        (
            PAGE,
            "\
page Posts() {
  url mut Link? next = null
  Form<NewPost, Post, never> form = formFor(addPost)
  <form action=@{form}><label>Title <input field=@{form.title} /></label><button>Save</button></form>
  match (form.status) {
    null | Pending => nothing
    Done => redirect(next ?? \"/\")
    Failed => <p role=\"alert\">Not saved.</p>
  }
}",
            vec![],
        ),
        (
            COMPONENT,
            "\
component Write() {
  Action<NewPost, Post, never> adding = action(addPost)
  <button on:click=@{() => adding.run(NewPost { title: \"A\" })}>Add</button>
  match (adding.status) {
    null | Pending => nothing
    Done(Post p) => redirect(\"/posts/@{p.slug}\")
    Failed => <p role=\"alert\">Not saved.</p>
  }
}",
            vec![],
        ),
        (
            COMPONENT,
            "\
component Write(boolean gone, Link? to) {
  <div>
    @if (gone) { redirect(\"/\") }
    @match (to) {
      Link place => redirect(place)
      null => <p>Here</p>
    }
  </div>
}",
            vec![],
        ),
        // It fits where a value goes, like `notFound`.
        (
            COMPONENT,
            "\
component Write(Post? post) {
  derived Post shown = post ?? redirect(\"/\")
  <p>@{shown.title}</p>
}",
            vec![],
        ),
        (
            LAYOUT,
            "\
layout PostsLayout(Markup children) {
  derived Viewer? me = await getMe()
  if (me == null) { redirect(\"/\") }
  <main>@{children}</main>
}",
            vec![],
        ),
        // "And in a `@catch` arm" (13.1).
        (
            PAGE,
            "\
page Posts() {
  <Boundary>
    <First />
    @catch (err, ctx) {
      match (err) {
        App(NotFound) => redirect(\"/\")
        _ => <p>Something went wrong.</p>
      }
    }
  </Boundary>
}

component First() {
  derived Post post = await getPost(\"first\")
  <p>@{post.title}</p>
}",
            vec![],
        ),
    ]);
}

#[test]
fn a_server_function_returns_a_value_and_its_page_redirects() {
    assert_errors(vec![
        (
            SERVER,
            "@public\nexpose function void save(string title) { log.info(\"a\", title: title); «redirect»(\"/\") }",
            on_a_server(),
        ),
        (
            SERVER,
            "\
@public
expose function string save(string title) {
  if (title == \"\") { «redirect»(\"/\") }
  return title
}",
            on_a_server(),
        ),
        // As in Remix.
        (
            SERVER,
            "@public\nexpose function string save(string title) { return «redirect»(\"/\") }",
            on_a_server(),
        ),
        (
            SERVER,
            "export function void leave() { «redirect»(\"/\") }",
            on_a_server(),
        ),
        (
            SERVER,
            "function void leave() { «redirect»(\"/\") }",
            on_a_server(),
        ),
        // A raw route and a provider have a redirect of their own.
        (
            ROUTE,
            "@public @get\nfunction Response old(Request req) { «redirect»(\"/\") }",
            in_a_raw_route(),
        ),
        (
            ROUTE,
            "@public @get\nfunction Response old(Request req) { return Response.redirect(\"/\") }",
            vec![],
        ),
        (
            SERVER,
            "\
record Member { string name }

@provides
function Result<Member, Denial> member() requires Viewer {
  if (Viewer.name == \"\") { «redirect»(\"/\") }
  return Ok(Member { name: Viewer.name })
}",
            on_a_server(),
        ),
        (
            SERVER,
            "\
record Member { string name }

@provides
function Result<Member, Denial> member() requires Viewer {
  if (Viewer.name == \"\") { return Err(Redirect(\"/\")) }
  return Ok(Member { name: Viewer.name })
}",
            vec![],
        ),
        // What the help says.
        (
            SERVER,
            "\
union SaveError = NeedsPlan | Taken

@public
expose function Result<string, SaveError> save(string title) {
  if (title == \"\") { return Err(NeedsPlan) }
  return Ok(title)
}",
            vec![],
        ),
    ]);
}

#[test]
fn the_function_of_an_action_or_a_form_saves_and_the_page_redirects() {
    assert_errors(vec![
        (
            COMPONENT,
            "\
component Write() {
  Action<void, void, never> adding = action(() => {
    addPost(NewPost { title: \"A\" })
    «redirect»(\"/posts\")
  })
  <button on:click=@{() => adding.run()}>Add</button>
}",
            in_a_task(),
        ),
        (
            COMPONENT,
            "\
component Write() {
  Action<void, void, never> adding = action(() => { addPost(NewPost { title: \"A\" }) })
  <button on:click=@{() => adding.run()}>Add</button>
  match (adding.status) {
    null | Pending => nothing
    Done => redirect(\"/posts\")
    Failed => <p role=\"alert\">Not saved.</p>
  }
}",
            vec![],
        ),
        (
            COMPONENT,
            "\
component Write() {
  Form<NewPost, void, never> form = formFor((NewPost post) => {
    addPost(post)
    «redirect»(\"/posts\")
  })
  <form action=@{form}><label>Title <input field=@{form.title} /></label><button>Save</button></form>
}",
            in_a_task(),
        ),
    ]);
}

#[test]
fn a_handler_navigates() {
    assert_errors(vec![
        (
            COMPONENT,
            "component Write() { <button on:click=@{() => «redirect»(\"/posts\")}>All</button> }",
            in_a_handler(),
        ),
        (
            COMPONENT,
            "component Write() { <button on:click=@{() => navigate(\"/posts\")}>All</button> }",
            vec![],
        ),
        (
            PAGE,
            "page Posts() { <button on:click=@{() => { log.info(\"a\"); «redirect»(\"/posts\") }}>All</button> }",
            in_a_handler(),
        ),
        (
            COMPONENT,
            "\
component Write(boolean isDone) {
  <button on:click=@{() => { if (isDone) { «redirect»(\"/posts\") } }}>All</button>
}",
            in_a_handler(),
        ),
        // "An action's or a form's `onDone:`" is a handler too.
        (
            COMPONENT,
            "\
component Write() {
  Form<NewPost, Post, never> form = formFor(addPost, onDone: (Post p) => «redirect»(\"/posts/@{p.slug}\"))
  <form action=@{form}><label>Title <input field=@{form.title} /></label><button>Save</button></form>
}",
            in_a_handler(),
        ),
        (
            COMPONENT,
            "\
component Write() {
  Form<NewPost, Post, never> form = formFor(addPost, onDone: (Post p) => navigate(\"/posts/@{p.slug}\"))
  <form action=@{form}><label>Title <input field=@{form.title} /></label><button>Save</button></form>
}",
            vec![],
        ),
        (
            COMPONENT,
            "component Write() {\n  after(3s) { «redirect»(\"/posts\") }\n  <p>Soon</p>\n}",
            in_a_handler(),
        ),
        (
            COMPONENT,
            "component Write() {\n  after(3s) { navigate(\"/posts\") }\n  <p>Soon</p>\n}",
            vec![],
        ),
    ]);
}

/// "Allowed where `notFound` is: in a page's, layout's or component's body" (13.1).
#[test]
fn it_may_not_stand_in_other_code() {
    assert_errors(vec![
        // As with `useEffect` in React. The body says it itself.
        (
            COMPONENT,
            "component Write(boolean isDone) {\n  effect { if (isDone) { «redirect»(\"/posts\") } }\n  <p>Soon</p>\n}",
            in_an_effect(),
        ),
        (
            COMPONENT,
            "component Write(boolean isDone) {\n  if (isDone) { redirect(\"/posts\") }\n  <p>Soon</p>\n}",
            vec![],
        ),
        (
            COMPONENT,
            "\
component Write() {
  function void leave() { «redirect»(\"/posts\") }
  <button on:click=@{leave}>All</button>
}",
            in_a_handler(),
        ),
        (
            LR,
            "function void leave() { «redirect»(\"/posts\") }",
            elsewhere(),
        ),
        // A function of one's own that's called like it isn't it.
        (
            LR,
            "function string redirected(string to) { return to }\nfunction string f() { return redirected(\"/posts\") }",
            vec![],
        ),
    ]);
}
