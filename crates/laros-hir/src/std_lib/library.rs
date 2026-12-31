//! The standard library's own declarations: Laros files that the compiler carries with it, read
//! by the same parser and lowered by the same code as a project's files. A type with functions,
//! or one that code can't build with `{ }`, has a file of its own (`files/List.lr`). The other
//! records and unions stand together by topic (`files/failures.lr`). Rules for reading them:
//!
//! 1. A function whose first parameter has the file's type is called on a value, `names.has(x)`.
//!    Any other is called on the type's name, `List.range(0, 5)`.
//! 2. A fact, like `length`, is a field of the record with the type's name. `string` and `Currency`
//!    can't be declared as a record, so theirs is named `Facts`. A constant is read on the name of the
//!    type or module: `Instant.epoch`, `math.pi`.
//! 3. A name declared more than once has one form for each of its declarations: `sum` of a
//!    `List<number>`, and of a `List<Duration>`.
//! 4. The type parameters `E` and `S` of a live type ([`StdId::is_live`]) may be left off:
//!    `Async<Stats>` is an `Async<Stats, never, void>`.
//! 5. A type that isn't in the library's table, like the `PendingFacts` of an `Async`, is known
//!    in its own file only: no code can write its name. `Cookie` and `Collection` have a file for such a
//!    type: it's what a declaration of the project is where code uses its name. In the file of a module, one
//!    has the functions of what stands behind the module's name: those of `http.browser`. One with a type parameter
//!    is the module's name itself: the `Session` of `session` is about the record of the project's `session T`, and
//!    an `Identity` about what its `@identity` provider gives.
//! 6. `where T is HttpResponse` names a type and no interface, so it's the form for that type in `< >`:
//!    `http.get<HttpResponse>(url)`. The form for every other type comes after it.
//!
//! `@updates("append")` on `appended` declares both: `append` takes the same arguments, changes
//! the `mut` it's called on, and gives nothing back. With `@many` in front of a function, its last
//! parameter, a list, takes its items one by one: `math.max(a, b, c)`. A parameter with `@plain` takes
//! nothing with the label of personal data, because the value goes on to a log or to code of the project, and
//! not into the result: the `reason` of `orBug`. One with `@written` takes only a text written right in the call,
//! with something in it: the `reason` of `reveal`. With `@json` in front of a function, its arguments are
//! written as JSON, with `@body` its `body` is a request's or an answer's, and with `@form` its result is read
//! from a form. What one with `@leaves` is given goes to another service, so nothing in it has a label. One with
//! `@test` is for tests only. A function's name can be a word of the language here, like the `number` of
//! `format.number`. With `@events` in front of a component, its tag takes `on:` with every event of the browser,
//! as an element's does. A function with `@mocks` takes the name of one of the project's, exposed or not, and
//! answers for it: `network.fail(listTodos, 503)`.
//!
//! A file is read once per process, when it's first asked for, and it's no input of a query, so
//! no edit reads it again.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::sync::{Arc, LazyLock, OnceLock};

use laros_base::{FilePath, Name};

use super::table::STD_TABLE;
use super::{StdId, StdKind, find};
use crate::body::{Body, BodyOwner, CallArg, Expr, TypeRef, lower_signature_body};
use crate::file_kind::FileKind;
use crate::item_tree::{
    Item, ItemKey, ItemKind, ItemName, ItemTree, Param, Signature, lower_item_tree,
};
use crate::literal::Literal;
use crate::resolve::{BodyResolution, Resolution, resolve_signature_body};
use crate::scope::{FileBinding, FileScope, ProjectModules};

/// What a library file's functions belong to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum LibraryOwner {
    /// A name of the library's table: the type `List`.
    Std(StdId),
    /// What a declaration of a project is where code uses its name: the `Cookie` that `cookie string theme`
    /// declares. The table doesn't have it, so a project can still declare a `record Cookie`.
    Declaration(&'static str),
    /// Every `T?`.
    Nullable,
    /// A value of any type.
    AnyValue,
    /// Nothing: they're called by their name alone, `redirect("/blog")`.
    Everywhere,
    /// Nothing, as they're no functions of the library: each is an attribute, and `@on` says what it goes on.
    Attributes,
    /// Nothing, as nobody calls them: what `head { … }` takes in a `page`, and in a `layout` besides.
    Head,
    /// The file has none. It declares several types of one topic, its name: `failures`, or the built-in
    /// `components`.
    Types(&'static str),
}

/// What a function of the library writes its arguments as, or reads its result from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DataForm {
    /// The arguments are written as JSON: `json.stringify(cart)`.
    Json,
    /// The argument `body` is: a text and a file as they are, and all else as JSON.
    Body,
    /// The result is read from the fields of a form: `req.form<Contact>()`.
    Form,
}

/// One function of a library file, or one signature of a function of an npm package.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct LibraryFunction {
    pub key: ItemKey,
    /// Whether its first parameter is the value before the dot.
    pub on_a_value: bool,
    /// Whether its last parameter, a list, takes the items one by one: `math.max(a, b, c)`.
    pub takes_many: bool,
    pub marks: LibraryMarks,
}

/// What a library file says about its function in attributes. One of a package has none of it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct LibraryMarks {
    /// The name that changes a `mut` instead of giving a copy: `append` for `appended`.
    pub updates: Option<Name>,
    /// Its parameters that take nothing with the label of personal data: the `reason` of `orBug`, and all of
    /// `redirect`'s.
    pub plain_params: Vec<Name>,
    /// Its parameters that take only a text written right in the call: the `reason` of `reveal`.
    pub written_params: Vec<Name>,
    /// Its parameters whose text is put in as it's written, where JavaScript would read `$1` in it: the `with` of
    /// `replaceAll` with a `Regex` to find.
    pub literal_params: Vec<Name>,
    /// Its options that have no default. A call passes each by its name, like any other: the `key` of `crypto.hmac`.
    pub required_options: Vec<Name>,
    /// What it writes its arguments as, or reads its result from. `None` where it only works with them, and where it
    /// reads JSON.
    pub data: Option<DataForm>,
    /// Whether its arguments go to another service: the `body` of `http.post`.
    pub leaves: bool,
    /// Whether what it gives may only be passed straight on, to a package or another service: `password.reveal("…")`.
    pub is_passed_on: bool,
    /// Whether only a test may call it: `Password("hunter2")`.
    pub is_for_tests: bool,
    /// Whether its first argument is the name of a function that it answers for: `network.fail(listTodos, 503)`.
    pub mocks: bool,
}

/// One library file, as the front end reads it.
pub struct LibraryFile {
    owner: LibraryOwner,
    items: Arc<ItemTree>,
    signatures: BTreeMap<ItemKey, (Arc<Body>, Arc<BodyResolution>)>,
    functions: Vec<LibraryFunction>,
}

/// A library file before it's read.
struct Source {
    name: &'static str,
    owner: LibraryOwner,
    text: &'static str,
    read: OnceLock<LibraryFile>,
}

macro_rules! source {
    ($name:expr, $owner:expr) => {
        Source {
            name: $name,
            owner: $owner,
            text: include_str!(concat!("files/", $name, ".lr")),
            read: OnceLock::new(),
        }
    };
}

/// The files sorted by name: those of one type each, and then the others.
macro_rules! sources {
    (types: { $($ty:ident)* } others: { $($name:literal: $owner:expr,)* }) => {
        [
            $(source!(stringify!($ty), LibraryOwner::Std(StdId::must(stringify!($ty)))),)*
            $(source!($name, $owner),)*
        ]
    };
}

static SOURCES: [Source; 97] = sources! {
    types: {
        Action AppUpdate AriaRole Async BoundaryContext BrowserTab Bytes Counter Currency Draft
        Duration Field FieldName Form Gauge Histogram HttpResponse Idempotency InstallPrompt Instant JsValue
        Link List Location Locator Map Markup Money Optimistic OutboxEntry Owned Password Percent Pii
        PlainDate PlainDateTime PlainTime Rate Regex RegexMatch Request Response Result Run
        SafeHtml Screen Set Size Stream TimeZone Timer Upload Url WorkerValue ZonedDateTime
    }
    others: {
        "Collection": LibraryOwner::Declaration("Collection"),
        "Cookie": LibraryOwner::Declaration("Cookie"),
        "Task": LibraryOwner::Declaration("Task"),
        "any": LibraryOwner::AnyValue,
        "attributes": LibraryOwner::Attributes,
        "browser": LibraryOwner::Std(StdId::must("browser")),
        "clock": LibraryOwner::Std(StdId::must("clock")),
        "components": LibraryOwner::Types("components"),
        "config": LibraryOwner::Types("config"),
        "crypto": LibraryOwner::Std(StdId::must("crypto")),
        "device": LibraryOwner::Std(StdId::must("device")),
        "everywhere": LibraryOwner::Everywhere,
        "failures": LibraryOwner::Types("failures"),
        "format": LibraryOwner::Std(StdId::must("format")),
        "forms": LibraryOwner::Types("forms"),
        "head": LibraryOwner::Head,
        "html": LibraryOwner::Std(StdId::must("html")),
        "http": LibraryOwner::Std(StdId::must("http")),
        "identity": LibraryOwner::Std(StdId::must("identity")),
        "json": LibraryOwner::Std(StdId::must("json")),
        "live": LibraryOwner::Types("live"),
        "log": LibraryOwner::Std(StdId::must("log")),
        "math": LibraryOwner::Std(StdId::must("math")),
        "modules": LibraryOwner::Types("modules"),
        "network": LibraryOwner::Std(StdId::must("network")),
        "nullable": LibraryOwner::Nullable,
        "number": LibraryOwner::Std(StdId::must("number")),
        "outbox": LibraryOwner::Std(StdId::must("outbox")),
        "pages": LibraryOwner::Types("pages"),
        "platform": LibraryOwner::Types("platform"),
        "privacy": LibraryOwner::Std(StdId::must("privacy")),
        "push": LibraryOwner::Std(StdId::must("push")),
        "random": LibraryOwner::Std(StdId::must("random")),
        "server": LibraryOwner::Types("server"),
        "serverFiles": LibraryOwner::Std(StdId::must("serverFiles")),
        "session": LibraryOwner::Std(StdId::must("session")),
        "sources": LibraryOwner::Std(StdId::must("sources")),
        "string": LibraryOwner::Std(StdId::must("string")),
        "tests": LibraryOwner::Types("tests"),
        "text": LibraryOwner::Std(StdId::must("text")),
        "time": LibraryOwner::Std(StdId::must("time")),
        "values": LibraryOwner::Types("values"),
    }
};

impl Source {
    fn read(&self) -> &LibraryFile {
        self.read
            .get_or_init(|| LibraryFile::new(self.owner, &path_of(self.name), self.text))
    }
}

fn path_of(name: &str) -> FilePath {
    FilePath::new(&format!("{}{name}.lr", FilePath::LIBRARY))
        .expect("a library file's path is relative")
}

impl LibraryFile {
    /// Every file, once, always in the same order.
    pub fn all() -> impl ExactSizeIterator<Item = &'static Self> {
        SOURCES.iter().map(Source::read)
    }

    /// The file that holds the declarations of `owner`, if there's one.
    #[must_use]
    pub fn of(owner: LibraryOwner) -> Option<&'static Self> {
        let source = SOURCES.iter().find(|source| source.owner == owner)?;
        Some(source.read())
    }

    /// The declaration of the type `id`: a record, a union or an interface. `None` for what isn't
    /// declared: a type of the language itself, like `boolean` and `Currency`, a name that only
    /// stands before a dot, like `Optimistic`, and a type that ships later.
    #[must_use]
    pub fn declaration(id: StdId) -> Option<&'static Item> {
        static FOUND: [OnceLock<Option<&'static Item>>; STD_TABLE.len()] =
            [const { OnceLock::new() }; STD_TABLE.len()];
        *FOUND[usize::from(id.0)].get_or_init(|| {
            let of_several = |source: &&Source| matches!(source.owner, LibraryOwner::Types(_));
            let several = SOURCES.iter().filter(of_several).map(Source::read);
            let mut files = Self::of(LibraryOwner::Std(id)).into_iter().chain(several);
            files.find_map(|file| file.type_named(id.name()))
        })
    }

    /// The declaration of the built-in component `name`. `Drawing` is what an import of an SVG gives.
    #[must_use]
    pub fn component(name: &str) -> Option<&'static Item> {
        let file = Self::of(LibraryOwner::Types("components"))?;
        let mut items = file.items.items.iter();
        items.find(|item| item.kind() == ItemKind::Component && item.name.as_str() == name)
    }

    /// Whether `name` is one of the four standard errors, which an `HttpError` is made of. Written bare in a union,
    /// one is the type, as with `type NotFound` (Types → Unions, rule 3). The names are listed here, since the
    /// library's own `HttpError` is lowered by this too.
    pub(crate) fn is_standard_error(name: &Name) -> bool {
        Self::STANDARD_ERRORS.contains(&name.as_str())
    }

    /// The names of the four standard errors.
    pub(crate) const STANDARD_ERRORS: [&str; 4] = ["NotFound", "Conflict", "Gone", "Unprocessable"];

    /// Whether the tag of the component `key` takes every event of the browser, as `<Window>` does.
    #[must_use]
    pub fn takes_events(key: &ItemKey) -> bool {
        let item = Self::at(&key.file).and_then(|file| file.items.find_item(key));
        item.is_some_and(|item| item.attrs.iter().any(|attr| attr.as_str() == "events"))
    }

    /// The declarations of the function that a call writes as `name`, on a value of the type `owner` or
    /// on its name, one for each form. `append` has those of `appended`, which updates.
    #[must_use]
    pub fn forms(owner: LibraryOwner, name: &Name, on_a_value: bool) -> Vec<LibraryFunction> {
        let functions = Self::of(owner).map_or(&[][..], Self::functions);
        let is_called = |it: &&LibraryFunction| {
            it.on_a_value == on_a_value
                && (it.key.name.ident() == Some(name) || it.marks.updates.as_ref() == Some(name))
        };
        functions.iter().filter(is_called).cloned().collect()
    }

    /// The key of `name`, a function of the type `of` that its file can't declare, since what it takes and gives
    /// depends on the body it's called in: `Async.all`, `Async.settled` and `Link.here`. It has no signature.
    #[must_use]
    pub fn key_of_undeclared(of: StdId, name: &Name) -> ItemKey {
        ItemKey {
            file: path_of(of.name()),
            kind: ItemKind::Function,
            name: ItemName::Ident(name.clone()),
            nth: 0,
            container: None,
        }
    }

    /// Every name that [`forms`](Self::forms) finds a function by, in written order.
    pub fn names_of_functions(
        owner: LibraryOwner,
        on_a_value: bool,
    ) -> impl Iterator<Item = &'static Name> {
        let functions = Self::of(owner).map_or(&[][..], Self::functions);
        let functions = functions
            .iter()
            .filter(move |it| it.on_a_value == on_a_value);
        functions.flat_map(|it| it.key.name.ident().into_iter().chain(&it.marks.updates))
    }

    /// The constants that code reads on the name of `owner`: `epoch` of `Instant`, `pi` of `math`.
    pub fn constants(owner: LibraryOwner) -> impl Iterator<Item = &'static Item> {
        let items = Self::of(owner).map_or(&[][..], |file| file.items.items.as_slice());
        items
            .iter()
            .filter(|item| item.kind() == ItemKind::Constant)
    }

    /// Whether a function of some type changes the value it's called on under this name, as `append` does.
    #[must_use]
    pub fn has_updating(name: &Name) -> bool {
        static NAMES: LazyLock<BTreeSet<&'static Name>> = LazyLock::new(|| {
            let functions = LibraryFile::all().flat_map(LibraryFile::functions);
            functions
                .filter_map(|it| it.marks.updates.as_ref())
                .collect()
        });
        NAMES.contains(name)
    }

    /// The library file at `path`: `None` for a file of the project.
    #[must_use]
    pub fn at(path: &FilePath) -> Option<&'static Self> {
        let name = path.in_library()?.strip_suffix(".lr")?;
        let source = SOURCES.iter().find(|source| source.name == name)?;
        Some(source.read())
    }

    fn new(owner: LibraryOwner, path: &FilePath, text: &str) -> Self {
        let root = laros_syntax::parse_file(path, text).syntax();
        let (items, source_map) = lower_item_tree(path, &root);
        let scope = names_of_the_file(&items);
        let mut signatures = BTreeMap::new();
        let mut functions = Vec::new();
        for item in items.all_items() {
            let owner_node = source_map
                .item_ptr(&item.key)
                .and_then(|ptr| BodyOwner::cast(ptr.to_node(&root)));
            let Some(node) = owner_node else { continue };
            let (body, _) = lower_signature_body(&node, &[]);
            // A test file sees every name that code can write, the test helpers' too.
            let resolution = resolve_signature_body(
                &item.key,
                FileKind::Test,
                &body,
                &scope,
                &ProjectModules::default(),
            );
            if item.kind() == ItemKind::Function {
                let on_a_value = is_on_a_value(owner, &body, &resolution);
                let params_marked =
                    |mark| params_with(&item.signature, |it| has_mark(&it.attrs, mark));
                functions.push(LibraryFunction {
                    key: item.key.clone(),
                    on_a_value,
                    takes_many: has_mark(&item.attrs, "many"),
                    marks: LibraryMarks {
                        updates: updates(&body),
                        plain_params: plain_params(&item.signature, on_a_value || works_out(owner)),
                        written_params: params_marked("written"),
                        literal_params: params_marked("literal"),
                        required_options: params_marked("option"),
                        data: data_form(&item.attrs),
                        leaves: has_mark(&item.attrs, "leaves"),
                        is_passed_on: has_mark(&item.attrs, "passed"),
                        is_for_tests: has_mark(&item.attrs, "test"),
                        mocks: has_mark(&item.attrs, "mocks"),
                    },
                });
            }
            signatures.insert(item.key.clone(), (Arc::new(body), Arc::new(resolution)));
        }
        Self {
            owner,
            items: Arc::new(items),
            signatures,
            functions,
        }
    }

    #[must_use]
    pub fn owner(&self) -> LibraryOwner {
        self.owner
    }

    #[must_use]
    pub fn items(&self) -> &Arc<ItemTree> {
        &self.items
    }

    /// The signature body of the declaration `key`, and the names in it.
    #[must_use]
    pub fn signature(&self, key: &ItemKey) -> Option<&(Arc<Body>, Arc<BodyResolution>)> {
        self.signatures.get(key)
    }

    /// The record whose fields are the owner's facts.
    #[must_use]
    pub fn facts(&self) -> Option<&Item> {
        let LibraryOwner::Std(owner) = self.owner else {
            return None;
        };
        let facts = self
            .type_named("Facts")
            .or_else(|| self.type_named(owner.name()));
        facts.filter(|item| item.kind() == ItemKind::Record)
    }

    /// The functions, in written order.
    #[must_use]
    pub fn functions(&self) -> &[LibraryFunction] {
        &self.functions
    }

    /// The type that the file declares under `name`.
    #[must_use]
    pub fn type_named(&self, name: &str) -> Option<&Item> {
        let mut items = self.items.items.iter();
        items.find(|item| item.name.as_str() == name && item.kind().is_type())
    }
}

impl fmt::Debug for LibraryFile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("LibraryFile").field(&self.owner).finish()
    }
}

/// The types of a file that aren't in the library's table. The others are found there, as in a
/// project's file, so a `List` in `List.lr` is the type that a project means.
fn names_of_the_file(items: &ItemTree) -> FileScope {
    let types = items.items.iter().filter(|item| item.kind().is_type());
    let own = types.filter(|item| find(item.name.as_str()).is_none());
    let bindings = own.map(|item| (item.name.clone(), FileBinding::LocalItem(item.key.clone())));
    FileScope {
        bindings: bindings.collect(),
        ..FileScope::default()
    }
}

/// Whether the first parameter of the function with the signature `body` has the type `owner`.
fn is_on_a_value(owner: LibraryOwner, body: &Body, resolution: &BodyResolution) -> bool {
    let Some(&first) = body.signature_types.params.first() else {
        return false;
    };
    match owner {
        LibraryOwner::Std(id) => match resolution.type_resolutions.get(first) {
            Some(Resolution::Item(_)) => id.is_module(),
            found => found == Some(&Resolution::Std(id)),
        },
        LibraryOwner::Declaration(name) => {
            let first = resolution.type_resolutions.get(first);
            matches!(first, Some(Resolution::Item(key)) if key.name.ident().is_some_and(|it| it.as_str() == name))
        }
        LibraryOwner::Nullable => matches!(body.types[first], TypeRef::Nullable(_)),
        LibraryOwner::AnyValue => true,
        LibraryOwner::Everywhere
        | LibraryOwner::Attributes
        | LibraryOwner::Head
        | LibraryOwner::Types(_) => false,
    }
}

pub(crate) fn has_mark(attrs: &[Name], mark: &str) -> bool {
    attrs.iter().any(|attr| attr.as_str() == mark)
}

/// Whether the functions of `owner` do nothing but work out a result, so that a label on what they take is on the
/// result too. What any other takes may leave the program, like the body of an `http.post` or a `Response(…)`, so the
/// types that the names table lists among what's called aren't here.
fn works_out(owner: LibraryOwner) -> bool {
    const MODULES: [StdId; 6] = [
        StdId::must("crypto"),
        StdId::must("format"),
        StdId::must("html"),
        StdId::must("json"),
        StdId::must("math"),
        StdId::must("text"),
    ];
    matches!(owner, LibraryOwner::Std(id) if id.kind() == StdKind::Type || MODULES.contains(&id))
}

/// The parameters with a `@plain`, and all of a function that takes no labels.
fn plain_params(signature: &Signature, takes_labels: bool) -> Vec<Name> {
    params_with(signature, |it| {
        !takes_labels || has_mark(&it.attrs, "plain")
    })
}

/// The names of the parameters that `is_one` takes.
fn params_with(signature: &Signature, is_one: impl Fn(&Param) -> bool) -> Vec<Name> {
    let Signature::Function(function) = signature else {
        return Vec::new();
    };
    let params = function.params.iter().filter(|it| is_one(it));
    params.map(|it| it.name.clone()).collect()
}

fn data_form(attrs: &[Name]) -> Option<DataForm> {
    let marks = [
        ("json", DataForm::Json),
        ("body", DataForm::Body),
        ("form", DataForm::Form),
    ];
    let found = marks.iter().find(|(mark, _)| has_mark(attrs, mark))?;
    Some(found.1)
}

/// The text of the `@updates("…")` in the signature `body`.
fn updates(body: &Body) -> Option<Name> {
    let attrs = &body.signature_entries.attr_args;
    let attr = attrs.iter().find(|attr| attr.attr.as_str() == "updates")?;
    text_argument(body, &attr.args).map(Name::new)
}

/// The text that the attribute with the arguments `args` in `body` is given first, as in `@updates("append")`.
pub(crate) fn text_argument<'a>(body: &'a Body, args: &Option<Vec<CallArg>>) -> Option<&'a str> {
    let argument = args.as_ref()?.first()?;
    let Expr::Lit(Literal::String(text)) = &body.exprs[argument.value] else {
        return None;
    };
    Some(text)
}
