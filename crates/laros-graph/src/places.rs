//! The hosts, and what each can do (API reference → 18.1 Targets, 18.2 Place properties; Deployment → Hosts and their
//! places).
//!
//! A check asks for a property, and never which host it is. The four places themselves are [`laros_hir::Place`].

use std::time::Duration;

/// The host that the config file names as its `target`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Host {
    Node,
    Vercel(VercelPlan),
    Static,
    /// One of your own. The config file says what it can do.
    Custom(PlaceProps),
}

/// The plan at Vercel, which sets the limits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum VercelPlan {
    Hobby,
    Pro,
    Enterprise,
}

/// What a host can do.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PlaceProps {
    /// `None` where the build makes every page, and nothing can run later.
    pub server: Option<ServerProps>,
    /// The CDN in front of the server.
    pub cdn: Option<CdnProps>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ServerProps {
    /// Whether it can send an answer piece by piece.
    pub stream: bool,
    /// The longest that a request may run.
    pub time_limit: Option<Duration>,
    /// The largest body that it accepts, in bytes.
    pub request_body: Option<u64>,
    /// Whether it has the `node:` modules.
    pub node_apis: bool,
    /// What it asks of `@schedule` functions. `None` where it can't run any.
    pub schedules: Option<ScheduleProps>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ScheduleProps {
    /// The shortest time from one run to the next.
    pub shortest: Duration,
    /// How many functions an app may have.
    pub most: Option<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CdnProps {
    /// Whether it drops the copies that have a tag.
    pub purge_by_tag: bool,
    /// How many tags one answer may have.
    pub most_tags: Option<u32>,
    /// Whether it picks between the two copies of a page by whether the visitor has the cookie of a session.
    pub picks_by_presence: bool,
}

impl Host {
    #[must_use]
    pub fn props(self) -> PlaceProps {
        match self {
            Self::Node => PlaceProps {
                server: Some(ServerProps::WITHOUT_LIMITS),
                cdn: None,
            },
            Self::Vercel(plan) => vercel(plan),
            Self::Static => PlaceProps {
                server: None,
                cdn: None,
            },
            Self::Custom(props) => props,
        }
    }
}

impl ServerProps {
    const WITHOUT_LIMITS: Self = Self {
        stream: true,
        time_limit: None,
        request_body: None,
        node_apis: true,
        schedules: Some(ScheduleProps {
            shortest: MINUTE,
            most: None,
        }),
    };
}

const MINUTE: Duration = Duration::from_secs(60);

/// Vercel's limits, from its docs of December 2026.
fn vercel(plan: VercelPlan) -> PlaceProps {
    let (longest_run, shortest, most) = match plan {
        VercelPlan::Hobby => (300, 15 * MINUTE, Some(100)),
        VercelPlan::Pro | VercelPlan::Enterprise => (800, MINUTE, None),
    };
    PlaceProps {
        server: Some(ServerProps {
            time_limit: Some(Duration::from_secs(longest_run)),
            request_body: Some(4_500_000),
            schedules: Some(ScheduleProps { shortest, most }),
            ..ServerProps::WITHOUT_LIMITS
        }),
        cdn: Some(CdnProps {
            purge_by_tag: true,
            most_tags: Some(128),
            picks_by_presence: true,
        }),
    }
}
