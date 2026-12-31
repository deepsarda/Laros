//! Where a package can run, by the builds that it has (API reference → 7.4 Where a package can run).

use laros_base::Name;
use laros_hir::{Body, Expr, Stmt};
use serde::Deserialize;

/// Whether a package has a build for each of the three places. `None` where nobody has looked.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct PackagePlaces {
    pub server: Option<PackageBuild>,
    /// A page.
    pub browser: Option<PackageBuild>,
    pub worker: Option<PackageBuild>,
}

/// The build of a package for one place.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct PackageBuild {
    /// Whether it works there.
    pub loads: bool,
    /// What it needs that not every place has, like `node:net`.
    pub needs: Vec<String>,
}

impl PackagePlaces {
    /// Reads the text of a package's saved file.
    #[must_use]
    pub fn read(text: &str) -> Self {
        #[derive(Default, Deserialize)]
        #[serde(default)]
        struct Saved {
            places: PackagePlaces,
        }
        let saved: Saved = serde_json::from_str(text).unwrap_or_default();
        saved.places
    }

    /// Those that the `packagePlaces` of the config whose block is `config` says `package` has.
    #[must_use]
    pub fn in_config(config: &Body, package: &str) -> Option<Self> {
        let setting = config.setting(&["packagePlaces", package])?;
        let Stmt::Setting {
            value: Some(value), ..
        } = config.stmts[setting]
        else {
            return None;
        };
        let Expr::List(names) = &config.exprs[value] else {
            return None;
        };
        let is_named = |place: &str| {
            let mut names = names.iter().map(|&name| &config.exprs[name]);
            names.any(|it| matches!(it, Expr::Path(path) if path.segments == [Name::new(place)]))
        };
        let build = |place| {
            Some(PackageBuild {
                loads: is_named(place),
                needs: Vec::new(),
            })
        };
        Some(Self {
            server: build("Server"),
            browser: build("Browser"),
            worker: build("Worker"),
        })
    }

    /// Whether it's known to work on a server alone.
    #[must_use]
    pub fn is_server_only(&self) -> bool {
        let fails = |build: &Option<PackageBuild>| build.as_ref().is_some_and(|it| !it.loads);
        fails(&self.browser) && fails(&self.worker)
    }
}
