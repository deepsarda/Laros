//! What stands behind each `@`: an attribute that Laros has, in front of something it goes on (Language
//! specification → Attributes → Syntax, rules 3 and 4). Which there are, and what each goes on, is written down
//! once, in the library's file `attributes.lr`.

use std::sync::LazyLock;

use laros_base::{FilePath, Name};
use laros_diagnostics::messages::S206;
use laros_diagnostics::{Anchor, Diagnostic, Edit, Message, nearest_name};
use laros_syntax::ast::{self, AstNode};
use laros_syntax::{SyntaxKind, SyntaxNode};

use crate::body::{Body, Expr};
use crate::item_tree::Signature;
use crate::std_lib::{LibraryFile, LibraryOwner, text_argument};

/// An attribute, as `attributes.lr` declares it.
struct Attribute {
    name: &'static str,
    /// The names of the places in its `@on`.
    goes_on: Vec<&'static str>,
}

/// What `attributes.lr` says.
struct Attributes {
    all: Vec<Attribute>,
    /// The name of each place, and an error's words for it: `Fields`, "a field".
    places: Vec<(&'static str, &'static str)>,
}

static ATTRIBUTES: LazyLock<Attributes> = LazyLock::new(|| {
    let file = LibraryFile::of(LibraryOwner::Attributes).expect("the library has the file");
    let bodies = file.items().items.iter().filter_map(|item| {
        let (body, _) = file.signature(&item.key)?;
        Some((item, &**body))
    });
    let (mut all, mut places) = (Vec::new(), Vec::new());
    for (item, body) in bodies {
        if let Signature::Union(union) = &item.signature {
            places.extend(
                body.signature_entries
                    .union_attr_args
                    .iter()
                    .filter_map(|named| {
                        let member = union.members.get(named.member)?;
                        Some((member.name.as_str(), text_argument(body, &named.args)?))
                    }),
            );
        } else {
            let name = item.name.as_str();
            let goes_on = places_in_its_on(body);
            all.push(Attribute { name, goes_on });
        }
    }
    Attributes { all, places }
});

/// The names in the `@on` of the attribute with the signature `body`.
fn places_in_its_on(body: &Body) -> Vec<&str> {
    let mut attributes = body.signature_entries.attr_args.iter();
    let on = attributes.find(|it| it.attr.as_str() == "on");
    let places = on.into_iter().flat_map(|it| it.args.iter().flatten());
    let names = places.filter_map(|place| match &body.exprs[place.value] {
        Expr::Path(path) => path.segments.first().map(Name::as_str),
        _ => None,
    });
    names.collect()
}

impl Attributes {
    /// An error's words for `place`.
    fn words(&self, place: &str) -> &'static str {
        let mut places = self.places.iter();
        let found = places.find(|(name, _)| *name == place);
        found.expect("`attributes.lr` names every place").1
    }

    /// The names of the attributes that `file` can use. Those of the library's own files are unknown in a project.
    fn names(&self, file: &FilePath) -> impl Iterator<Item = &'static str> {
        let in_library = LibraryFile::at(file).is_some();
        let is_known =
            move |it: &&Attribute| in_library || !it.goes_on.contains(&LIBRARY_FUNCTIONS);
        self.all.iter().filter(is_known).map(|it| it.name)
    }
}

/// The place that only the library's own files have.
const LIBRARY_FUNCTIONS: &str = "LibraryFunctions";

/// Checks each attribute in the tree `root` of `file`: its name, and what it stands in front of (`S206`).
#[must_use]
pub fn check_attributes(file: &FilePath, root: &SyntaxNode) -> Vec<Diagnostic> {
    let attributes = root.descendants().filter_map(ast::Attribute::cast);
    attributes
        .filter_map(|it| check_attribute(file, &it))
        .collect()
}

fn check_attribute(file: &FilePath, attribute: &ast::Attribute) -> Option<Diagnostic> {
    let token = attribute.name_ref()?.syntax().first_token()?;
    let name = token.text();
    let at = Anchor::Syntax {
        file: file.clone(),
        range: token.text_range(),
    };
    let error = |message: Message| Some(Diagnostic::new(message, at.clone()));
    let names: Vec<&str> = ATTRIBUTES.names(file).collect();
    if !names.contains(&name) {
        let Some(near) = nearest_name(name, names) else {
            return error(S206::Unknown { name }.into());
        };
        let edit = Edit::unsafe_replace(at.clone(), near);
        return error(S206::Near { name, near }.into()).map(|error| error.with_edit(edit));
    }
    let goes_on = &ATTRIBUTES.all.iter().find(|it| it.name == name)?.goes_on;
    let stands_on = places_of(
        &attribute.syntax().parent()?,
        LibraryFile::at(file).is_some(),
    );
    let here = stands_on.first()?;
    if stands_on.iter().any(|place| goes_on.contains(place)) {
        return None;
    }
    let places: Vec<&str> = goes_on.iter().map(|it| ATTRIBUTES.words(it)).collect();
    let (last, others) = places.split_last()?;
    let places = if others.is_empty() {
        String::from(*last)
    } else {
        format!("{} or {last}", others.join(", "))
    };
    let here = ATTRIBUTES.words(here);
    error(S206::Misplaced { name, places, here }.into())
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
const METHODS: [&str; 5] = ["get", "post", "put", "patch", "delete"];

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
    if kind == SyntaxKind::FIELD_DECL || kind == SyntaxKind::UNION_MEMBER {
        places.pop();
    } else if kind == SyntaxKind::VALUE_DECL && has(SyntaxKind::LOCAL_KW) {
        places.insert(0, "Locals");
    } else if kind == SyntaxKind::FUNCTION_DECL {
        match around(1) {
            Some(SyntaxKind::INTERFACE_DECL) => return vec![],
            Some(SyntaxKind::IMPL_DECL) => places[0] = "Methods",
            _ if in_library => places[0] = LIBRARY_FUNCTIONS,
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
