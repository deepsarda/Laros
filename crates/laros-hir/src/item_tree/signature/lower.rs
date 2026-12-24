//! Reads a declaration's [`Signature`] from its typed node.

use laros_base::Name;
use laros_syntax::ast::{self, AstNode};
use laros_syntax::{SyntaxElement, SyntaxKind, SyntaxNode};

use super::{
    CallableSig, Clause, CollectionSig, ConfigItem, Constraint, EnvEntry, Field, FunctionSig,
    Member, Param, RecordSig, Setting, SettingKey, Signature, TokenEntry, TokenGroup, UnionSig,
    WrittenType,
};
use crate::item_tree::decl::{attr_names, spelled};
use crate::item_tree::{ParamPlace, canonical_tokens, extract_plain_string_text, param_places};

/// The signature of `item`, of its own kind.
pub(in crate::item_tree) fn lower_signature(item: &ast::Item) -> Signature {
    match item {
        ast::Item::FunctionDecl(decl) => Signature::Function(FunctionSig {
            returns: decl.return_type().map(|ty| written(&ty)),
            type_params: type_params(decl.type_param_list()),
            params: params(decl.param_list()),
            clauses: clauses(decl.clauses()),
        }),
        ast::Item::ComponentDecl(decl) => Signature::Component(CallableSig {
            type_params: type_params(decl.type_param_list()),
            params: params(decl.param_list()),
            clauses: clauses(decl.clauses()),
        }),
        ast::Item::PageDecl(decl) => Signature::Page(CallableSig {
            type_params: Vec::new(),
            params: params(decl.param_list()),
            clauses: clauses(decl.clauses()),
        }),
        ast::Item::LayoutDecl(decl) => Signature::Layout(CallableSig {
            type_params: Vec::new(),
            params: params(decl.param_list()),
            clauses: clauses(decl.clauses()),
        }),
        ast::Item::StoreDecl(_) => Signature::Store,
        ast::Item::RecordDecl(decl) => Signature::Record(RecordSig {
            type_params: type_params(decl.type_param_list()),
            fields: decl
                .field_decls()
                .map(|field| lower_field(&field))
                .collect(),
        }),
        ast::Item::UnionDecl(decl) => Signature::Union(UnionSig {
            type_params: type_params(decl.type_param_list()),
            members: decl
                .union_members()
                .map(|member| Member {
                    attrs: attr_names(member.attributes()),
                    ty: member.ty().map(|ty| written(&ty)),
                    name: name_of(member.name_def()),
                    params: member.param_list().map(|list| params(Some(list))),
                })
                .collect(),
        }),
        ast::Item::NewtypeDecl(decl) => Signature::Newtype {
            base: decl.ty().map(|ty| written(&ty)),
        },
        ast::Item::InterfaceDecl(_) => Signature::Interface,
        ast::Item::ImplDecl(_) => Signature::Impl,
        ast::Item::CollectionDecl(decl) => Signature::Collection(CollectionSig {
            folder: decl
                .string_expr()
                .map(|folder| extract_plain_string_text(folder.syntax()).into()),
            fields: decl
                .field_decls()
                .map(|field| lower_field(&field))
                .collect(),
        }),
        ast::Item::TagDecl(decl) => Signature::Tag {
            params: params(decl.param_list()),
        },
        ast::Item::SessionDecl(_) => Signature::Session,
        ast::Item::CookieDecl(decl) => Signature::Cookie {
            ty: decl.ty().map(|ty| written(&ty)),
        },
        ast::Item::MetricDecl(decl) => Signature::Metric {
            ty: decl.ty().map(|ty| written(&ty)),
        },
        ast::Item::ConfigDecl(decl) => Signature::Config {
            items: config_items(decl.syntax()),
        },
        ast::Item::TokensDecl(decl) => Signature::Tokens {
            groups: decl
                .token_groups()
                .map(|group| lower_group(&group))
                .collect(),
        },
        ast::Item::ThemeDecl(decl) => Signature::Theme {
            groups: decl
                .token_groups()
                .map(|group| lower_group(&group))
                .collect(),
        },
        ast::Item::TestDecl(_) => Signature::Test,
        ast::Item::ValueDecl(decl) => Signature::Constant {
            ty: decl.ty().map(|ty| written(&ty)),
        },
        ast::Item::SetupStmt(_) => Signature::Setup,
    }
}

fn written(ty: &ast::Type) -> WrittenType {
    WrittenType::new(canonical_tokens(ty.syntax()))
}

/// The name a name definition spells; [`Name::missing`] when there's none.
fn name_of(name: Option<ast::NameDef>) -> Name {
    name.and_then(|name| spelled(name.syntax()))
        .unwrap_or_else(Name::missing)
}

fn type_params(list: Option<ast::TypeParamList>) -> Vec<Name> {
    list.into_iter()
        .flat_map(|list| list.type_params())
        .map(|param| name_of(param.name_def()))
        .collect()
}

/// A parameter list's parameters, a lost one at its place too. A parameter written as a function
/// nests a list of its own, as deep as the parser lets brackets nest.
fn params(list: Option<ast::ParamList>) -> Vec<Param> {
    laros_base::maybe_grow(|| {
        param_places(list.as_ref())
            .into_iter()
            .map(|place| match place {
                ParamPlace::Written(param) => Param {
                    attrs: attr_names(param.attributes()),
                    ty: param.ty().map(|ty| written(&ty)),
                    name: name_of(param.name_def()),
                    params: param.param_list().map(|list| params(Some(list))),
                    has_default: has_token(param.syntax(), SyntaxKind::EQ),
                },
                ParamPlace::Lost(_) => Param {
                    attrs: Vec::new(),
                    ty: None,
                    name: Name::missing(),
                    params: None,
                    has_default: false,
                },
            })
            .collect()
    })
}

fn lower_field(field: &ast::FieldDecl) -> Field {
    Field {
        attrs: attr_names(field.attributes()),
        ty: field.ty().map(|ty| written(&ty)),
        name: name_of(field.name_def()),
        has_default: has_token(field.syntax(), SyntaxKind::EQ),
    }
}

/// The clauses of a signature, in written order.
fn clauses(clauses: ast::AstChildren<ast::Clause>) -> Vec<Clause> {
    clauses.filter_map(|clause| lower_clause(&clause)).collect()
}

/// `None` only for a clause node the parser didn't make, which isn't a clause anyone wrote.
fn lower_clause(clause: &ast::Clause) -> Option<Clause> {
    let types = || clause.types().map(|ty| written(&ty)).collect();
    Some(match clause.keyword()? {
        ast::ClauseKeyword::Requires => Clause::Requires(types()),
        ast::ClauseKeyword::Uses => Clause::Uses(types()),
        ast::ClauseKeyword::Reports => Clause::Reports(types()),
        ast::ClauseKeyword::Where => {
            let constraint = |(param, interface): (Option<ast::NameRef>, Option<ast::Type>)| {
                let param = param.and_then(|name| spelled(name.syntax()));
                Constraint {
                    param: param.unwrap_or_else(Name::missing),
                    interface: interface.map(|ty| written(&ty)),
                }
            };
            Clause::Where(constraints(clause).into_iter().map(constraint).collect())
        }
    })
}

/// The two halves of each constraint of the `where` clause `clause`, in written order: `T` and
/// `A`, then `U` and `B`, of `where T is A, U is B`. They're read by place, between the commas, so
/// where an error took a half, as in `where T is , U is B`, what's left is no other constraint's.
pub(crate) fn constraints(clause: &ast::Clause) -> Vec<(Option<ast::NameRef>, Option<ast::Type>)> {
    let mut places = vec![(None, None)];
    for element in clause.syntax().children_with_tokens() {
        let kind = element.kind();
        if kind == SyntaxKind::COMMA {
            places.push((None, None));
        } else if let (Some(node), Some((param, interface))) =
            (element.into_node(), places.last_mut())
        {
            if ast::NameRef::can_cast(kind) {
                *param = ast::NameRef::cast(node);
            } else if ast::Type::can_cast(kind) {
                *interface = ast::Type::cast(node);
            }
        }
    }
    places.retain(|(param, interface)| param.is_some() || interface.is_some());
    places
}

/// The settings and `env` entries directly under `node` (the config, or a setting), in
/// written order.
fn config_items(node: &SyntaxNode) -> Vec<ConfigItem> {
    laros_base::maybe_grow(|| {
        let mut out = Vec::new();
        for child in node.children() {
            if let Some(entry) = ast::ConfigEntry::cast(child.clone()) {
                out.push(ConfigItem::Setting(Setting {
                    key: setting_key(entry.config_key()),
                    items: config_items(&child),
                }));
            } else if let Some(block) = ast::EnvBlock::cast(child) {
                let item = if has_token(block.syntax(), SyntaxKind::NAME) {
                    ConfigItem::Env
                } else {
                    ConfigItem::StrayEnv
                };
                out.extend(block.env_decls().map(|decl| {
                    item(EnvEntry {
                        attrs: attr_names(decl.attributes()),
                        is_public: has_token(decl.syntax(), SyntaxKind::PUBLIC_KW),
                        ty: decl.ty().map(|ty| written(&ty)),
                        name: name_of(decl.name_def()),
                        has_default: has_token(decl.syntax(), SyntaxKind::EQ),
                    })
                }));
            }
        }
        out
    })
}

/// The key of a setting, as its node spells it.
pub(crate) fn setting_key(key: Option<ast::ConfigKey>) -> SettingKey {
    let Some(key) = key else {
        return SettingKey::Missing;
    };
    if let Some(name) = key.name_ref().and_then(|name| spelled(name.syntax())) {
        return SettingKey::Name(name);
    }
    match key.string_expr() {
        Some(text) => SettingKey::Text(extract_plain_string_text(text.syntax()).into()),
        None => SettingKey::Missing,
    }
}

fn lower_group(group: &ast::TokenGroup) -> TokenGroup {
    TokenGroup {
        name: name_of(group.name_def()),
        entries: group
            .token_entries()
            .map(|entry| TokenEntry {
                name: name_of(entry.name_def()),
                value: token_value(&entry).into(),
            })
            .collect(),
    }
}

/// A design token's value as written: its string, or its CSS value.
fn token_value(entry: &ast::TokenEntry) -> String {
    if let Some(string) = entry.string_expr() {
        return canonical_tokens(string.syntax());
    }
    entry
        .syntax()
        .children_with_tokens()
        .filter_map(SyntaxElement::into_token)
        .find(|token| token.kind() == SyntaxKind::DESIGN_TOKEN_VALUE)
        .map(|token| token.text().to_owned())
        .unwrap_or_default()
}

/// Whether `node` has a `kind` token as a direct child: an `=` that starts a default, which
/// counts even when error recovery lost the value after it.
pub(crate) fn has_token(node: &SyntaxNode, kind: SyntaxKind) -> bool {
    node.children_with_tokens()
        .filter_map(SyntaxElement::into_token)
        .any(|token| token.kind() == kind)
}
