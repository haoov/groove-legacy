//! Where the plugins live, and one listing of the skills they and the config hold.

use std::path::{Path, PathBuf};

use groove_skills::{Dirs, Plugin};
use groove_types::{Error, SharedConfig, Skill};

use crate::shared::{Shared, follow};

/// The app's plugin directories, the skills switched off, the shared plugins and those enabled.
pub fn dirs(
    (data, config): (&Path, &Path),
    off: Vec<String>,
    plugins: Option<Vec<Plugin>>,
    shared: Option<&SharedConfig>,
) -> Dirs {
    let enabled = shared.map(|one| one.enabled.clone()).unwrap_or_default();
    let plain = Dirs::new(data, config).switched(off);
    plain.sharing(plugins.unwrap_or_default(), enabled)
}

/// What one listing found: the shared copy followed, the plugins written, the skills.
pub struct Listing {
    pub followed: Option<Result<Shared, Error>>,
    pub made: Result<(), Error>,
    pub skills: Result<Vec<Skill>, Error>,
}

/// The shared copy followed, every plugin written, then every skill read.
pub async fn listing(dirs: Dirs, data: PathBuf, shared: Option<SharedConfig>) -> Listing {
    let followed = match &shared {
        Some(one) => Some(follow(&data, one).await),
        None => None,
    };
    let dirs = match &followed {
        Some(Ok(copy)) => {
            let enabled = shared
                .as_ref()
                .map(|one| one.enabled.clone())
                .unwrap_or_default();
            dirs.sharing(copy.marketplace.plugins.clone(), enabled)
        }
        _ => dirs,
    };
    Listing {
        made: groove_skills::sync(&dirs).await,
        skills: groove_skills::list(&dirs).await,
        followed,
    }
}

/// The shared repo's `knowledge/`, when its copy at `shared` holds one.
pub async fn knowledge(shared: Option<&Path>) -> Option<PathBuf> {
    let dir = shared?.join("knowledge");
    let found = tokio::fs::metadata(&dir)
        .await
        .is_ok_and(|one| one.is_dir());
    found.then_some(dir)
}
