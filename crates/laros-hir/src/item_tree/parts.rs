//! Where each part of a declaration is, found in one walk over it.

use std::collections::BTreeMap;
use std::iter;

use laros_base::{ItemKind, TextRange};
use laros_diagnostics::ItemPart;
use laros_syntax::ast::{self, AstNode};
use laros_syntax::{SyntaxKind, SyntaxNode, SyntaxToken};

use super::{ConfigPart, config_parts, param_places, sharing_word};

/// The range of each part of a declaration that is there: a type parameter with no name, say, or a
/// parameter lost to an error, has none. [`ItemPart::Whole`] isn't here either, since the
/// declaration's own pointer has it.
///
/// All of them are found at once, because an error may stand at each: to look for every one from
/// the declaration's start would take time quadratic in their number.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PartRanges(BTreeMap<ItemPart, TextRange>);

impl PartRanges {
    /// Where the parts of `decl`, a declaration of the kind `kind`, are, counted as [`ItemPart`] says.
    pub(super) fn of(kind: ItemKind, decl: &SyntaxNode) -> Self {
        let mut parts = Self::default();
        parts.add([child::<ast::NameDef>(decl)], |_| ItemPart::Name);
        if let Some(word) = kind.word() {
            let mut tokens = decl.children_with_tokens();
            if let Some(token) = tokens.find(|it| it.as_token().is_some_and(|it| it.text() == word))
            {
                parts.0.insert(ItemPart::Word, token.text_range());
            }
        }
        if let Some(word) = sharing_word(decl) {
            let range = word.text_range();
            let with_space = iter::successors(word.next_token(), SyntaxToken::next_token)
                .take_while(|it| matches!(it.kind(), SyntaxKind::WHITESPACE | SyntaxKind::NEWLINE))
                .fold(range, |before, space| before.cover(space.text_range()));
            parts.0.insert(ItemPart::Sharing, range);
            parts.0.insert(ItemPart::SharingAndSpace, with_space);
        }
        parts.add(children::<ast::Attribute>(decl).map(Some), ItemPart::Attr);
        parts.add(children::<ast::FieldDecl>(decl).map(Some), ItemPart::Field);
        if let Some(list) = child::<ast::ParamList>(decl) {
            let params = param_places(Some(&list));
            parts.add(
                params.iter().map(|param| param.written().cloned()),
                ItemPart::Param,
            );
        }
        if let Some(list) = child::<ast::TypeParamList>(decl) {
            let names = list.type_params().map(|param| param.name_def());
            parts.add(names, ItemPart::TypeParam);
        }
        if let Some(union) = ast::UnionDecl::cast(decl.clone()) {
            parts.add_members(&union);
        } else if let Some(config) = ast::ConfigDecl::cast(decl.clone()) {
            parts.add_config(&config);
        }
        parts.add_tokens(decl);
        parts
    }

    /// Where `part` is.
    pub(super) fn get(&self, part: ItemPart) -> Option<TextRange> {
        self.0.get(&part).copied()
    }

    /// Adds the nodes of one list, in written order. `part` names the one at a position; one
    /// that's `None` is counted and has no place.
    fn add<N: AstNode>(
        &mut self,
        nodes: impl IntoIterator<Item = Option<N>>,
        part: impl Fn(u32) -> ItemPart,
    ) {
        for (n, node) in (0..).zip(nodes) {
            if let Some(node) = node {
                self.0.insert(part(n), node.syntax().text_range());
            }
        }
    }

    fn add_members(&mut self, union: &ast::UnionDecl) {
        for (member, case) in (0..).zip(union.union_members()) {
            let fields = param_places(case.param_list().as_ref());
            let names = fields.iter().map(|field| field.written()?.name_def());
            let field = |field| ItemPart::MemberField { member, field };
            // All of it first, for one without a name: an attribute in front may have an error all the same. A name
            // takes that place. An error about a member that's a type stands at the type.
            let whole = case.ty().is_none().then(|| case.clone());
            self.add([whole], |_| ItemPart::Member(member));
            self.add([case.name_def()], |_| ItemPart::Member(member));
            self.add(fields.iter().map(|it| it.written().cloned()), field);
            self.add(names, field);
        }
    }

    fn add_config(&mut self, config: &ast::ConfigDecl) {
        let (mut settings, mut entries, mut types) = (Vec::new(), Vec::new(), Vec::new());
        for part in config_parts(config) {
            match part {
                ConfigPart::Setting(setting) => {
                    let mut tokens = setting.syntax().children_with_tokens();
                    if let Some(colon) = tokens.find(|part| part.kind() == SyntaxKind::COLON) {
                        let n = u32::try_from(settings.len()).unwrap_or(u32::MAX);
                        self.0.insert(ItemPart::SettingColon(n), colon.text_range());
                    }
                    settings.push(setting.config_key());
                }
                ConfigPart::Env(entry) => {
                    let block = entry
                        .syntax()
                        .parent()
                        .and_then(|block| block.first_token());
                    if let Some(word) = block {
                        let n = u32::try_from(entries.len()).unwrap_or(u32::MAX);
                        self.0.insert(ItemPart::EnvBlockOf(n), word.text_range());
                    }
                    types.push(entry.ty());
                    entries.push(entry.name_def());
                }
            }
        }
        self.add(settings, ItemPart::Setting);
        self.add(entries, ItemPart::Env);
        self.add(types, ItemPart::EnvType);
    }

    /// The groups of a `tokens` or a `theme`, and the tokens of each.
    fn add_tokens(&mut self, decl: &SyntaxNode) {
        for (group, tokens) in (0..).zip(children::<ast::TokenGroup>(decl)) {
            self.add([tokens.name_def()], |_| ItemPart::TokenGroup(group));
            let names = tokens.token_entries().map(|entry| entry.name_def());
            self.add(names, |token| ItemPart::Token { group, token });
        }
    }
}

/// The first `N` directly in `node`.
fn child<N: AstNode>(node: &SyntaxNode) -> Option<N> {
    children(node).next()
}

/// Every `N` directly in `node`.
fn children<N: AstNode>(node: &SyntaxNode) -> impl Iterator<Item = N> {
    node.children().filter_map(N::cast)
}
