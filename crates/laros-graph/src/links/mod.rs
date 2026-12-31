//! The links that a body writes, and where each one leads (API reference → 1.15 `Link`).

mod checks;
mod config;
mod sites;

pub use checks::link_errors;
pub use config::{links_of_config, target_of_redirect};
pub use sites::{LinkPlace, LinkSegment, LinkSite, link_sites};
