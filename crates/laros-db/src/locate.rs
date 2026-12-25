//! The one place a diagnostic's anchors meet the current text: [`DbLocate`], the query
//! database's [`Locate`] (Compiler → 12. Diagnostics → Anchors: where a diagnostic points).
//!
//! It reads the source maps the front end keeps beside its position-free answers: the item
//! source map for a declaration or an import, the body source map of the right body for a node
//! of one. Nothing else in the compiler turns an anchor into a range.

use laros_base::{FilePath, ImportKey, ItemKey, TextRange};
use laros_diagnostics::{
    Anchor, BodyNode, BodyPart, BodyRef, ImportPart, ItemPart, LineMap, Locate, MessageLine,
    ShownCode, Source, line_number, place_text,
};
use laros_syntax::{SyntaxNode, TextSource};

use crate::Db;
use crate::inputs::{FilePathId, ItemId, SourceFile};
use crate::laros_file::{LarosFile, file_item_source_map, parse, token_list};
use crate::queries::{body_source_map, file_at, line_map, signature_body_source_map};

/// Places anchors against the database's current text.
#[derive(Clone, Copy)]
pub struct DbLocate<'db> {
    db: &'db dyn Db,
}

impl std::fmt::Debug for DbLocate<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DbLocate").finish_non_exhaustive()
    }
}

impl<'db> DbLocate<'db> {
    /// Places anchors against the files of the project `db` holds.
    #[must_use]
    pub fn new(db: &'db dyn Db) -> Self {
        Self { db }
    }

    fn source(&self, path: &FilePath) -> Option<SourceFile> {
        file_at(self.db, FilePathId::new(self.db, path.clone()))
    }

    /// The file at `path` as Laros source: only Laros files have trees to place anchors in.
    fn laros(&self, path: &FilePath) -> Option<LarosFile> {
        self.source(path)?.laros(self.db)
    }

    fn root(&self, path: &FilePath) -> Option<SyntaxNode> {
        Some(parse(self.db, self.laros(path)?).syntax())
    }
}

/// Quotes through the syntax crate's printers, so a quote reads the same with the database as
/// with a parse alone: a text anchor as its text is written ([`TextSource`]), and any other
/// that has a range as its file's [`TokenList`](laros_syntax::TokenList) prints it.
impl Source for DbLocate<'_> {
    fn quote(&self, anchor: &Anchor, line: MessageLine) -> Option<ShownCode> {
        let file = anchor.file()?;
        match anchor {
            Anchor::Text { .. } => {
                TextSource::new(file, &self.source(file)?.text(self.db)).quote(anchor, line)
            }
            Anchor::Syntax { .. }
            | Anchor::Item { .. }
            | Anchor::Import { .. }
            | Anchor::Body { .. } => {
                token_list(self.db, self.laros(file)?).quote(self.range(anchor)?, line)
            }
            Anchor::File(_) | Anchor::Project => None,
        }
    }

    fn place(&self, anchor: &Anchor) -> Option<String> {
        place_text(self, anchor)
    }

    fn line(&self, anchor: &Anchor) -> Option<u32> {
        line_number(self, anchor)
    }
}

impl Locate for DbLocate<'_> {
    fn item_range(&self, item: &ItemKey, part: ItemPart) -> Option<TextRange> {
        let source = self.laros(&item.file)?;
        file_item_source_map(self.db, source).item_range(item, part)
    }

    fn import_range(&self, import: &ImportKey, part: ImportPart) -> Option<TextRange> {
        let source = self.laros(&import.file)?;
        file_item_source_map(self.db, source).import_range(import, part)
    }

    fn body_range(&self, body: &BodyRef, node: BodyNode) -> Option<TextRange> {
        let item = ItemId::new(self.db, body.item.clone());
        let map = match body.part {
            BodyPart::Block => body_source_map(self.db, item),
            BodyPart::Signature => signature_body_source_map(self.db, item),
        };
        map.node_range(&self.root(&body.item.file)?, node)
    }

    fn line_map(&self, file: &FilePath) -> Option<LineMap> {
        Some(line_map(self.db, self.source(file)?))
    }
}
