//! Pieces of markup and of CSS that broke off in the code around them: a closing tag or a
//! `@catch` where code stands, a `style` block or a rule in it with no `}`, a comment never
//! closed, and the `(` of a header never closed. "Error nodes" and "Recovery" (Compiler → 10. The
//! front end → The parser) give each the one error at its real place, with everything around it
//! intact.

mod catch;
mod closing_tags;
mod headers;
mod style_blocks;
