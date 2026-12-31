//! Where the code of a declaration runs, by which the clock, the zone and a random number become an input
//! (Compiler → 13. The fact engine → Key, "resolved where the place is known").

use laros_base::ItemKey;
use laros_hir::{Ambient, FileKind, classify_file_kind};
use laros_types::DeclDb;

use crate::body_graph::{ItemGraph, Region};
use crate::contexts::Context;

use super::seeds::is_exposed;
use super::written::is_of_db;
use super::{BrowserInput, Elem, ElemSet, Input};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Site {
    /// A component, a page, a layout or a store.
    Page,
    /// A function that the browser may call, or one of `db/`. The time that it reads is a part of its answer.
    Read,
    /// Another function of a server, which may be a piece of a read. So it leaves the time to its caller.
    Server,
    /// A client file, which only the browser runs.
    Client,
    Worker,
    /// Wherever its caller runs.
    Caller,
}

impl Site {
    #[must_use]
    pub fn of(db: &dyn DeclDb, item: &ItemKey, graph: &ItemGraph) -> Self {
        if item.kind.has_component_body() {
            return Self::Page;
        }
        if classify_file_kind(&item.file).kind == FileKind::Client {
            return Self::Client;
        }
        match graph.bodies.first().and_then(|block| block.own_context) {
            Some(Context::Server) if is_exposed(db, item) || is_of_db(item) => Self::Read,
            Some(Context::Server | Context::Test) => Self::Server,
            Some(Context::Worker) => Self::Worker,
            Some(
                Context::Pure
                | Context::Initializer
                | Context::Handler
                | Context::Effect
                | Context::Foreign
                | Context::Task,
            )
            | None => Self::Caller,
        }
    }

    /// Whether a server alone runs it.
    pub(super) const fn is_server(self) -> bool {
        matches!(self, Self::Read | Self::Server)
    }

    /// The `key` of what a function reads, for a call of it in `region`.
    #[must_use]
    pub fn settle(self, key: &ElemSet<Input>, region: Region) -> ElemSet<Input> {
        let settled = key.iter().filter_map(|(elem, bit)| {
            let elem = match elem {
                Elem::Own(Input::Ambient(ambient)) => Elem::Own(self.input(*ambient, region)?),
                // A function that gives what the browser has made gives what a server has made when one calls it.
                Elem::Own(Input::Browser(BrowserInput::Answer)) if self.is_server() => return None,
                Elem::Own(_) | Elem::Slot(_) => elem.clone(),
            };
            Some((elem, bit))
        });
        settled.collect()
    }

    /// The input that `ambient` is for code in `region`. `None` where it adds nothing.
    pub(super) fn input(self, ambient: Ambient, region: Region) -> Option<Input> {
        let of_the_browser = Input::Browser(BrowserInput::Ambient(ambient));
        match (self, ambient) {
            (Self::Page, _) => Some(match region {
                Region::Callers => Input::Ambient(ambient),
                // A server may make this code too, and it knows the visitor's zone.
                Region::Fixed(Context::Pure | Context::Initializer) if ambient == Ambient::Zone => {
                    Input::Zone
                }
                Region::Fixed(_) => of_the_browser,
            }),
            (Self::Read | Self::Server, Ambient::Zone) => Some(Input::Zone),
            (Self::Read, Ambient::Clock | Ambient::Random) => None,
            (Self::Client | Self::Worker, _) => Some(of_the_browser),
            (Self::Server | Self::Caller, _) => Some(Input::Ambient(ambient)),
        }
    }
}
