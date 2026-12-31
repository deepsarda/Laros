//! What stands behind each `@`: an attribute that Laros has, in front of something it goes on, with the arguments
//! that it takes (Language specification → Attributes → Syntax, rules 3 to 5). All of that is written down once, in
//! the library's file `attributes.lr`, where each attribute is a function.

use std::sync::LazyLock;

use laros_base::{FilePath, Name, TextRange};
use laros_diagnostics::messages::{F068, S206, T015};
use laros_diagnostics::{Anchor, Arg, Diagnostic, Edit, Message, nearest_name};
use laros_syntax::ast::{self, AstNode};
use laros_syntax::{SyntaxKind, SyntaxNode, SyntaxToken};

use crate::body::{Body, CallArg, Expr, TypeRef, TypeRefId};
use crate::file_kind::{FileKind, classify_file_kind};
use crate::item_tree::Signature;
use crate::literal::Literal;
use crate::resolve::{BodyResolution, Resolution};
use crate::settings::any_of;
use crate::std_lib::{LibraryFile, LibraryOwner, has_mark, text_argument};

/// An attribute, as `attributes.lr` declares it.
struct Attribute {
    name: &'static str,
    /// The names of the places in its `@on`.
    goes_on: Vec<&'static str>,
    /// The types in its `@holds`, of which it needs one behind it. Empty if it goes on any type.
    holds: Vec<&'static str>,
    /// Whether it's only planned: its name is reserved, and writing it is an error.
    is_later: bool,
    params: Vec<AttributeParam>,
}

/// A parameter of an attribute.
#[derive(Debug)]
pub struct AttributeParam {
    pub name: &'static Name,
    has_default: bool,
    /// Whether it's passed by its name alone, as each one with a default is.
    is_option: bool,
    /// Its position among the attribute's parameters.
    pub index: usize,
    /// Whether it's a list that takes its items one by one: `@reads(Todos, Users)`. The arguments behind them all
    /// have a name, like the `message:` of `@accept("image/png", "image/webp", message: "…")`.
    pub is_many: bool,
    pub(crate) takes: Takes,
    /// The cases that it takes, where it takes one of a union of the library: `Ip`.
    pub(crate) cases: Vec<&'static str>,
}

impl AttributeParam {
    /// The names of warnings that it takes: `unusedSelector` for the case `UnusedSelector` of the union `Lint`.
    fn lints(&self) -> impl Iterator<Item = String> {
        let cases = self.cases.iter().filter(|_| self.takes == Takes::Lint);
        cases.map(|case| case[..1].to_ascii_lowercase() + &case[1..])
    }
}

/// What an argument is for the one who looks up its names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Takes {
    /// A field's name.
    Field,
    /// A name that no code declares.
    Name,
    /// The name of a warning.
    Lint,
    /// A tag, the project's own or one that the config file declares.
    Tag,
    /// The name of a type, like `Viewer` in `by: Viewer`.
    Type,
    /// A list, so the name it starts with is no union's case.
    List,
    /// Any other value.
    Value,
}

/// What `attributes.lr` says.
struct Attributes {
    all: Vec<Attribute>,
    /// The name of each place, and an error's words for it: `Fields`, "a field".
    places: Vec<(&'static str, &'static str)>,
}

static ATTRIBUTES: LazyLock<Attributes> = LazyLock::new(|| {
    let file = LibraryFile::of(LibraryOwner::Attributes).expect("the library has the file");
    let (mut all, mut places) = (Vec::<Attribute>::new(), Vec::new());
    for item in &file.items().items {
        let Some((body, names)) = file.signature(&item.key) else {
            continue;
        };
        if let Signature::Union(union) = &item.signature {
            let named = body.signature_entries.union_attr_args.iter();
            places.extend(named.filter_map(|named| {
                let member = union.members.get(named.member)?;
                Some((member.name.as_str(), text_argument(body, &named.args)?))
            }));
        } else if let Signature::Function(function) = &item.signature {
            let has = |mark| has_mark(&item.attrs, mark);
            let takes_many = has("many");
            let params = function.params.iter().zip(&body.signature_types.params);
            let params = params.enumerate().map(|(index, (param, &ty))| {
                let is_many = takes_many && takes(body, ty, false) == Takes::List;
                AttributeParam {
                    name: &param.name,
                    has_default: param.has_default,
                    is_option: param.has_default || has_mark(&param.attrs, "option"),
                    index,
                    is_many,
                    takes: takes(body, ty, is_many),
                    cases: cases(file, names, ty),
                }
            });
            let attribute = Attribute {
                name: item.name.as_str(),
                goes_on: written_in(body, "on"),
                holds: written_in(body, "holds"),
                is_later: has("later"),
                params: params.collect(),
            };
            // One that takes different types has a form for each.
            match all.iter_mut().find(|it| it.name == attribute.name) {
                Some(first) => first.add_form(attribute),
                None => all.push(attribute),
            }
        }
    }
    Attributes { all, places }
});

/// What a parameter of the type `ty` takes, or one of its items where they're given one by one.
fn takes(body: &Body, ty: TypeRefId, is_many: bool) -> Takes {
    match &body.types[ty] {
        TypeRef::Nullable(ty) => takes(body, *ty, is_many),
        TypeRef::Named { path, args } => {
            match (path.segments.last().map(Name::as_str), &args[..]) {
                (Some("List"), &[item]) if is_many => takes(body, item, false),
                (Some("List"), _) => Takes::List,
                (Some("FieldName"), _) => Takes::Field,
                (Some("Name"), _) => Takes::Name,
                (Some("Lint"), _) => Takes::Lint,
                (Some("Tag"), _) => Takes::Tag,
                (Some("TypeName"), _) => Takes::Type,
                _ => Takes::Value,
            }
        }
        TypeRef::Function { .. } | TypeRef::Missing => Takes::Value,
    }
}

/// The cases of `ty` if it's a union of the library, or one of `file` that no project can name.
fn cases(file: &'static LibraryFile, names: &BodyResolution, ty: TypeRefId) -> Vec<&'static str> {
    let named = names.type_resolutions.get(ty);
    let declared = if let Some(&Resolution::Std(id)) = named {
        LibraryFile::declaration(id)
    } else if let Some(Resolution::Item(key)) = named {
        let name = key.name.ident();
        name.and_then(|name| file.type_named(name.as_str()))
    } else {
        None
    };
    let Some(Signature::Union(union)) = declared.map(|it| &it.signature) else {
        return Vec::new();
    };
    union.members.iter().map(|it| it.name.as_str()).collect()
}

/// Whether Laros has an attribute called `name`, also if it ships later.
#[must_use]
pub fn is_attribute(name: &Name) -> bool {
    ATTRIBUTES.all.iter().any(|it| it.name == name.as_str())
}

/// The parameter of `@attr` that each of its arguments `args` is for: `None` for one that it doesn't have, and for
/// all of an attribute that Laros doesn't have.
#[must_use]
pub fn params_of_attribute(attr: &Name, args: &[CallArg]) -> Vec<Option<&'static AttributeParam>> {
    let mut attributes = ATTRIBUTES.all.iter();
    let attribute = attributes.find(|it| it.name == attr.as_str());
    let mut place = 0;
    let param = |arg: &CallArg| attribute?.param(&mut place, arg.name.as_ref().map(Name::as_str));
    args.iter().map(param).collect()
}

impl Attribute {
    /// Adds what `form`, another one of the same attribute, takes.
    fn add_form(&mut self, form: Self) {
        for (param, other) in self.params.iter_mut().zip(form.params) {
            param.cases.extend(other.cases);
            if other.takes != Takes::Value {
                param.takes = other.takes;
            }
        }
    }

    /// The parameter for the argument called `name`, or for the one without a name at `place` among those without one,
    /// which goes on to the next then.
    fn param(&self, place: &mut usize, name: Option<&str>) -> Option<&AttributeParam> {
        let mut params = self.params.iter();
        if let Some(name) = name {
            return params.find(|it| it.name.as_str() == name);
        }
        let at = std::mem::replace(place, *place + 1);
        params.find(|it| it.is_many || it.index == at)
    }
}

/// The types that `@attr` goes on, as an error lists them, if `written` isn't one of them: "`string` or `List`". A
/// `List` there is one of anything. None where it doesn't go on the `place` at all, which has its own error.
#[must_use]
pub fn types_beside(attr: &Name, place: &str, written: &str) -> Option<String> {
    let mut attributes = ATTRIBUTES.all.iter();
    let attribute = attributes.find(|it| it.name == attr.as_str() && it.goes_on.contains(&place));
    let holds = &attribute?.holds;
    let name = written.split('<').next();
    let is_one = |it: &&str| *it == written || Some(*it) == name;
    let is_beside = !holds.is_empty() && !holds.iter().any(is_one);
    is_beside.then(|| any_of(holds.iter().map(|it| format!("`{it}`"))))
}

/// The names or the texts in the `@mark(…)` of the attribute with the signature `body`.
fn written_in<'b>(body: &'b Body, mark: &str) -> Vec<&'b str> {
    let mut attributes = body.signature_entries.attr_args.iter();
    let mark = attributes.find(|it| it.attr.as_str() == mark);
    let args = mark.into_iter().flat_map(|it| it.args.iter().flatten());
    let written = args.filter_map(|arg| {
        if let Expr::Lit(Literal::String(text)) = &body.exprs[arg.value] {
            return Some(&**text);
        }
        let Expr::Path(path) = &body.exprs[arg.value] else {
            return None;
        };
        path.segments.first().map(Name::as_str)
    });
    written.collect()
}

impl Attributes {
    /// An error's words for `place`.
    fn words(&self, place: &str) -> &'static str {
        let mut places = self.places.iter();
        let found = places.find(|(name, _)| *name == place);
        found.expect("`attributes.lr` names every place").1
    }

    /// The attributes that `file` knows. Those that are only for the library's own files are unknown in a project.
    fn known_in(&self, file: &FilePath) -> impl Iterator<Item = &Attribute> {
        let in_library = LibraryFile::at(file).is_some();
        let is_known =
            move |it: &&Attribute| in_library || it.goes_on.iter().any(|&place| place != LIBRARY);
        self.all.iter().filter(is_known)
    }
}

/// The place that only the library's own files have: a function, a record or a component of them.
const LIBRARY: &str = "Library";

/// Checks each attribute in the tree `root` of `file`: its name and what it stands in front of (`S206`), and whether
/// each of its parameters has an argument, and each argument a parameter (`T015`).
#[must_use]
pub fn check_attributes(file: &FilePath, root: &SyntaxNode) -> Vec<Diagnostic> {
    let in_library = LibraryFile::at(file).is_some();
    let is_route_file = classify_file_kind(file).kind == FileKind::RouteServer;
    let mut errors = Vec::new();
    // Worked out once for all attributes of a declaration, since each of the two goes through all of them.
    let (mut declaration, mut stands_on) = (None, Vec::new());
    // The name of the function they're in front of, where an HTTP method would make no route of it.
    let mut unrouted: Option<String> = None;
    for attribute in root.descendants().filter_map(ast::Attribute::cast) {
        let parent = attribute.syntax().parent();
        if parent != declaration {
            let node = parent.as_ref();
            stands_on = node.map_or_else(Vec::new, |it| places_of(it, in_library));
            let function = parent.clone().and_then(ast::FunctionDecl::cast);
            let function = function.filter(|_| !is_route_file);
            unrouted = function.and_then(|it| Some(it.name_def()?.syntax().text().to_string()));
            declaration = parent;
        }
        errors.extend(check_attribute(
            file,
            &attribute,
            &stands_on,
            unrouted.as_deref(),
        ));
    }
    errors
}

/// The first mistake in an attribute `written` in front of what's at the places `stands_on`.
fn check_attribute(
    file: &FilePath,
    written: &ast::Attribute,
    stands_on: &[&str],
    unrouted: Option<&str>,
) -> Option<Diagnostic> {
    let token = written.name_ref()?.syntax().first_token()?;
    let name = token.text();
    let anchor = |range| {
        let file = file.clone();
        Anchor::Syntax { file, range }
    };
    let error = |message: Message, range| Diagnostic::new(message, anchor(range));
    let mut known = ATTRIBUTES.known_in(file);
    let Some(attribute) = known.find(|it| it.name == name) else {
        let of_now = ATTRIBUTES.known_in(file).filter(|it| !it.is_later);
        let Some(near) = nearest_name(name, of_now.map(|it| it.name)) else {
            return Some(error(S206::Unknown { name }.into(), token.text_range()));
        };
        let error = error(S206::Near { name, near }.into(), token.text_range());
        let edit = Edit::unsafe_replace(error.anchor.clone(), near);
        return Some(error.with_edit(edit));
    };
    if attribute.is_later {
        let message = match name {
            "queue" => S206::Queue {}.into(),
            _ => S206::Later { name }.into(),
        };
        return Some(error(message, token.text_range()));
    }
    let here = ATTRIBUTES.words(stands_on.first()?);
    if !stands_on.iter().any(|it| attribute.goes_on.contains(it)) {
        let places = attribute.goes_on.iter().filter(|&&place| place != LIBRARY);
        let places = any_of(places.map(|it| ATTRIBUTES.words(it).to_owned()));
        return Some(error(
            S206::Misplaced { name, places, here }.into(),
            token.text_range(),
        ));
    }
    if METHODS.contains(&name)
        && let Some(function) = unrouted
    {
        let attribute = format!("@{name}");
        let function = function.to_owned();
        let message = F068 {
            attribute,
            function,
        };
        return Some(error(message.into(), written.syntax().text_range()));
    }
    if let Some(error) = check_arguments(written, attribute, token.text_range(), anchor) {
        return Some(error);
    }
    // The rules that a test checks a page by are those of axe-core, and it's axe-core that knows their names.
    if stands_on.contains(&"Tests") {
        return None;
    }
    let (lint, at) = unknown_lint(written, attribute)?;
    let lints = attribute.params.iter().flat_map(AttributeParam::lints);
    let lints: Vec<String> = lints.collect();
    let Some(near) = nearest_name(&lint, lints.iter().map(String::as_str)) else {
        return Some(error(S206::UnknownLint { name: lint }.into(), at));
    };
    let error = error(S206::NearLint { name: lint, near }.into(), at);
    let edit = Edit::unsafe_replace(error.anchor.clone(), near);
    Some(error.with_edit(edit))
}

/// The name in `@allow(…)` that no warning has, and its place.
fn unknown_lint(written: &ast::Attribute, attribute: &Attribute) -> Option<(String, TextRange)> {
    let args = written.attr_arg_list()?;
    let mut place = 0;
    args.args().find_map(|arg| {
        let name = arg.name_ref().and_then(|it| it.syntax().first_token());
        let param = attribute.param(&mut place, name.as_ref().map(SyntaxToken::text))?;
        let ast::Expr::PathExpr(lint) = arg.expr()? else {
            return None;
        };
        let (text, at) = (lint.syntax().text().to_string(), lint.syntax().text_range());
        let is_unknown = param.takes == Takes::Lint && param.lints().all(|it| it != text);
        is_unknown.then_some((text, at))
    })
}

/// The first mistake in what the attribute is given: at an argument, or at the attribute's name, which is `at_name`.
fn check_arguments(
    written: &ast::Attribute,
    attribute: &Attribute,
    at_name: TextRange,
    anchor: impl Fn(TextRange) -> Anchor,
) -> Option<Diagnostic> {
    let error = |message: Message, range| Diagnostic::new(message, anchor(range));
    let callee = format!("@{}", attribute.name);
    let list = written.attr_arg_list();
    let args: Vec<ast::Arg> = list.iter().flat_map(ast::AttrArgList::args).collect();
    if args.iter().any(|arg| arg.expr().is_none()) {
        return None; // the parser reported it
    }
    let mut given = vec![false; attribute.params.len()];
    let mut place = 0;
    for (at, arg) in args.iter().enumerate() {
        let name = arg.name_ref().and_then(|it| it.syntax().first_token());
        let name = name.as_ref();
        if let Some(param) = attribute.param(&mut place, name.map(SyntaxToken::text)) {
            if param.is_option && name.is_none() {
                let could_be = |it: &&AttributeParam| {
                    it.is_option && it.takes == param.takes && !given[it.index]
                };
                let names = attribute.params.iter().filter(could_be).map(|it| it.name);
                let (at, names) = (anchor(arg.syntax().text_range()), names.collect::<Vec<_>>());
                return Some(Diagnostic::without_name(at, &callee, &names, false));
            }
            if name.is_none() && place <= at {
                let at = arg.syntax().text_range();
                return Some(error(T015::PositionalBehindNamed {}.into(), at));
            }
            let is_second = std::mem::replace(&mut given[param.index], true);
            if is_second && !param.is_many {
                let at = name.map_or(arg.syntax().text_range(), SyntaxToken::text_range);
                let name = param.name.clone();
                return Some(error(T015::GivenTwice { name, callee }.into(), at));
            }
        } else if let Some(name) = name {
            // The items of a list have no name.
            let is_left = |it: &&AttributeParam| {
                let mut names = args.iter().filter_map(ast::Arg::name_ref);
                let is_written = names.any(|name| name.syntax().text() == it.name.as_str());
                !it.is_many && !given[it.index] && !is_written
            };
            let left = attribute.params.iter().filter(is_left);
            let left: Vec<_> = left.map(|it| (it.name.clone(), it.is_option)).collect();
            let at = anchor(name.text_range());
            return Some(Diagnostic::no_parameter(at, &callee, name.text(), &left));
        } else {
            let expected = match attribute.params.len() {
                0 => String::from("no arguments"),
                1 => String::from("1 argument"),
                count => format!("{count} arguments"),
            };
            let found = Arg::Count(u32::try_from(args.len()).unwrap_or(u32::MAX));
            let message = T015::WrongArgCount {
                callee,
                expected,
                found,
            };
            return Some(error(message.into(), arg.syntax().text_range()));
        }
    }
    let is_bound =
        |it: &AttributeParam| matches!(it.name.as_str(), "min" | "max") && given[it.index];
    if attribute.name == "length" && !attribute.params.iter().any(is_bound) {
        return Some(error(T015::NoLength {}.into(), at_name));
    }
    let missing = attribute.params.iter().find(|param| {
        let may_be_none = param.has_default || param.is_many && list.is_some();
        !given[param.index] && !may_be_none
    })?;
    if missing.takes == Takes::Tag {
        return Some(error(T015::NoTags { callee }.into(), at_name));
    }
    let name = missing.name.clone();
    Some(error(T015::MissingArg { callee, name }.into(), at_name))
}

/// The place that a node of each of these kinds is.
const PLACES: [(SyntaxKind, &str); 23] = [
    (SyntaxKind::PAGE_DECL, "Pages"),
    (SyntaxKind::LAYOUT_DECL, "Layouts"),
    (SyntaxKind::COMPONENT_DECL, "Components"),
    (SyntaxKind::STORE_DECL, "Stores"),
    (SyntaxKind::RECORD_DECL, "Records"),
    (SyntaxKind::FIELD_DECL, "Fields"),
    (SyntaxKind::NEWTYPE_DECL, "Newtypes"),
    (SyntaxKind::UNION_DECL, "Unions"),
    (SyntaxKind::UNION_MEMBER, "Cases"),
    (SyntaxKind::INTERFACE_DECL, "Interfaces"),
    (SyntaxKind::IMPL_DECL, "Impls"),
    (SyntaxKind::COLLECTION_DECL, "Collections"),
    (SyntaxKind::TAG_DECL, "Tags"),
    (SyntaxKind::SESSION_DECL, "Sessions"),
    (SyntaxKind::COOKIE_DECL, "Cookies"),
    (SyntaxKind::METRIC_DECL, "Metrics"),
    (SyntaxKind::CONFIG_DECL, "Configs"),
    (SyntaxKind::ENV_DECL, "EnvVariables"),
    (SyntaxKind::TOKENS_DECL, "Tokens"),
    (SyntaxKind::THEME_DECL, "Themes"),
    (SyntaxKind::TEST_DECL, "Tests"),
    (SyntaxKind::VALUE_DECL, "Values"),
    (SyntaxKind::FUNCTION_DECL, "Functions"),
];

/// The attributes that make a function a raw route.
pub const METHODS: [&str; 5] = ["get", "post", "put", "patch", "delete"];

/// The places that `node` is, the most exact one first. None for a part that takes no attribute at all, which
/// the parser said, and for one that has nothing but its attributes yet.
fn places_of(node: &SyntaxNode, in_library: bool) -> Vec<&'static str> {
    let has = |word| node.children_with_tokens().any(|it| it.kind() == word);
    let around = |levels| node.ancestors().nth(levels).map(|it| it.kind());
    let kind = node.kind();
    let attributes = node.children().filter_map(ast::Attribute::cast);
    if attributes.last().and_then(|it| it.syntax().last_token()) == node.last_token() {
        return vec![];
    }
    if kind == SyntaxKind::PARAM {
        // A parameter stands in a list, and that in the declaration.
        return match around(2) {
            Some(SyntaxKind::TAG_DECL) => vec!["TagParameters"],
            Some(SyntaxKind::UNION_MEMBER) => vec!["CaseFields"],
            _ => vec![],
        };
    }
    let Some(&(_, place)) = PLACES.iter().find(|(of, _)| *of == kind) else {
        return vec![];
    };
    let mut places = vec![place, "Declarations"];
    if in_library && matches!(kind, SyntaxKind::RECORD_DECL | SyntaxKind::COMPONENT_DECL) {
        places.push(LIBRARY);
    }
    if kind == SyntaxKind::FIELD_DECL || kind == SyntaxKind::UNION_MEMBER {
        places.pop();
    } else if kind == SyntaxKind::VALUE_DECL && has(SyntaxKind::LOCAL_KW) {
        places.insert(0, "Locals");
    } else if kind == SyntaxKind::FUNCTION_DECL {
        match around(1) {
            Some(SyntaxKind::INTERFACE_DECL) => return vec![],
            Some(SyntaxKind::IMPL_DECL) => places[0] = "Methods",
            _ if in_library => places[0] = LIBRARY,
            _ => {
                if is_raw_route(node) {
                    places.insert(0, "RawRoutes");
                }
                if has(SyntaxKind::KW_EXPOSE) {
                    places.insert(0, "ExposedFunctions");
                }
            }
        }
    }
    places
}

/// Whether the function `node` has the attribute of an HTTP method.
fn is_raw_route(node: &SyntaxNode) -> bool {
    let attributes = node.children().filter_map(ast::Attribute::cast);
    let mut names = attributes.filter_map(|it| it.name_ref()?.syntax().first_token());
    names.any(|name| METHODS.contains(&name.text()))
}
