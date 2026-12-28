//! Update awareness: informs the user when a newer QuietHealth release exists and nothing more.
//! It never downloads and never installs. The download, checksum verification and install
//! stay manual and deliberate because an update mechanism that fetches code is an attack
//! surface, as supply chain incidents in other projects have shown.

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

pub const RELEASES_API: &str = "https://api.github.com/repos/NetworkOptional/QuietHealth/releases?per_page=20";

/// Off, daily or weekly. Manual checks always work regardless.
pub const INTERVALS: [u32; 3] = [0, 1440, 10080];

#[derive(Clone, Serialize, Deserialize)]
pub struct UpdateState {
    pub current: String,
    pub latest: Option<String>,
    pub url: Option<String>,
    pub checked_at: i64,
    pub newer: bool,
    pub error: Option<String>,
}

/// Everything about update checks persisted in update.json beside the other data files.
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct UpdateFile {
    #[serde(default)]
    pub consent: Option<bool>,
    #[serde(default)]
    pub interval_minutes: u32,
    #[serde(default)]
    pub checked_at: i64,
    #[serde(default)]
    pub latest: Option<String>,
    #[serde(default)]
    pub url: Option<String>,
    #[serde(default)]
    pub error: Option<String>,
    #[serde(default)]
    pub newer: bool,
}

pub fn now_ts() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0)
}

fn path(dir: &Path) -> PathBuf {
    dir.join("update.json")
}

pub fn load(dir: &Path) -> UpdateFile {
    std::fs::read_to_string(path(dir))
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default()
}

/// Writes update.json atomically: a temporary file renamed over the target,
/// so a crash mid-write can never leave half a file behind.
pub fn save(dir: &Path, f: &UpdateFile) -> Result<(), String> {
    let target = path(dir);
    let tmp = target.with_extension("json.tmp");
    let text = serde_json::to_string_pretty(f).map_err(|e| e.to_string())?;
    std::fs::write(&tmp, text).map_err(|e| format!("Could not write {}: {e}", tmp.display()))?;
    std::fs::rename(&tmp, &target).map_err(|e| format!("Could not replace {}: {e}", target.display()))
}

pub fn state_from(f: &UpdateFile) -> UpdateState {
    let current = env!("CARGO_PKG_VERSION").to_string();
    UpdateState {
        newer: f.newer && f.latest.as_ref().map(|l| *l != current).unwrap_or(false),
        current,
        latest: f.latest.clone(),
        url: f.url.clone(),
        checked_at: f.checked_at,
        error: f.error.clone().filter(|e| !e.is_empty()),
    }
}

fn parse_tag(tag: &str) -> Option<semver::Version> {
    semver::Version::parse(tag.trim_start_matches('v')).ok()
}

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    html_url: String,
    #[serde(default)]
    draft: bool,
}

/// Queries the GitHub release listing and returns the most recently published version,
/// its page and whether it differs from the running build. The only information leaving
/// the machine is the HTTPS request itself: no identifiers, no counters, nothing about
/// the user.
///
/// The newest published release wins rather than the highest semver number, on purpose:
/// the release the project published most recently is always the one users should run.
/// Prereleases count, because every alpha release is one.
pub fn check_now() -> Result<(String, String, bool), String> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(std::time::Duration::from_secs(15)))
        .user_agent(concat!("quiethealth/", env!("CARGO_PKG_VERSION")))
        .http_status_as_error(false)
        .max_redirects(0)
        .https_only(true)
        .build()
        .into();
    let mut reply = agent
        .get(RELEASES_API)
        .header("Accept", "application/vnd.github+json")
        .call()
        .map_err(|e| format!("the update check could not reach GitHub: {e}"))?;
    if !reply.status().is_success() {
        return Err(format!("GitHub answered HTTP {}", reply.status().as_u16()));
    }
    let body = reply.body_mut().read_to_string().map_err(|e| e.to_string())?;
    let releases: Vec<Release> = serde_json::from_str(&body)
        .map_err(|_| "GitHub returned an unexpected answer".to_string())?;
    // The listing comes back newest published first. The newest entry is what users
    // should run, and positions in it are the definition of what is newer: a release
    // deeper in the listing is older than the ones before it. This position comparison
    // is what bare inequality cannot express: after an upgrade the running version is
    // ahead of a stale cached answer, and that is not an update.
    let usable: Vec<Release> = releases
        .into_iter()
        .filter(|r| !r.draft && parse_tag(&r.tag_name).is_some())
        .collect();
    let release = usable.first().ok_or_else(|| "no published releases found".to_string())?;
    let tags: Vec<String> = usable.iter().map(|r| r.tag_name.trim_start_matches('v').to_string()).collect();
    let newer = is_newer(&tags, env!("CARGO_PKG_VERSION"));
    Ok((release.tag_name.trim_start_matches('v').to_string(), release.html_url.clone(), newer))
}

/// Decides whether the newest published release is newer than the running version.
/// `tags` is the release listing newest published first, so positions are the ordering:
/// anything after the first entry is older than it. Inequality alone cannot say that,
/// which is how a stale cache claimed an older release was an update after an upgrade.
fn is_newer(tags: &[String], current: &str) -> bool {
    if tags.is_empty() || tags.first().map(|t| t.as_str()) == Some(current) || current.contains("-dev") {
        return false;
    }
    match tags.iter().position(|t| t == current) {
        Some(idx) => idx > 0,
        // Not on the page means either ahead of the newest published release, an
        // unreleased build, or too old to be listed any more. Semver separates them
        // inside the one version line: anything ahead of the newest published release
        // is not an update.
        None => match (semver::Version::parse(current), semver::Version::parse(&tags[0])) {
            (Ok(c), Ok(l)) => c < l,
            _ => true,
        },
    }
}

/// Records one check result into update.json, reloading first so a manual check
/// and the timer never clobber each other's consent or interval.
pub fn record(dir: &Path, result: Result<(String, String, bool), String>) {
    let mut f = load(dir);
    f.checked_at = now_ts();
    match result {
        Ok((latest, url, newer)) => {
            f.latest = Some(latest);
            f.url = Some(url);
            f.error = None;
            f.newer = newer;
        }
        Err(e) => {
            f.error = Some(e);
        }
    }
    let _ = save(dir, &f);
}

/// The automatic check timer. Runs only when the user gave network approval and picked
/// an interval; off means off and no traffic ever happens without both.
pub fn start_timer(dir: PathBuf) {
    tauri::async_runtime::spawn(async move {
        loop {
            tokio::time::sleep(std::time::Duration::from_secs(60)).await;
            let f = load(&dir);
            if f.consent != Some(true) || f.interval_minutes == 0 {
                continue;
            }
            let due = f.checked_at + (f.interval_minutes as i64) * 60 <= now_ts();
            if !due {
                continue;
            }
            let d = dir.clone();
            let result = tauri::async_runtime::spawn_blocking(check_now).await;
            match result {
                Ok(r) => record(&d, r),
                Err(e) => record(&d, Err(e.to_string())),
            }
        }
    });
}

#[cfg(test)]
mod tests {
    #[test]
    #[ignore = "hits the real GitHub API; run explicitly to verify the check end to end"]
    fn live_github_check() {
        let (latest, url, _differs) = super::check_now().expect("check should succeed");
        assert!(!latest.is_empty());
        assert!(url.starts_with("https://github.com/NetworkOptional/QuietHealth/releases"));
        println!("latest: {latest} at {url}");
    }

    #[test]
    fn newer_logic() {
        let tags = vec!["0.16.0-alpha.4".to_string(), "0.16.0-alpha.3".to_string(), "0.15.0".to_string()];
        assert!(!super::is_newer(&tags, "0.16.0-alpha.4"));
        assert!(super::is_newer(&tags, "0.16.0-alpha.3"));
        assert!(!super::is_newer(&tags, "0.17.0-dev.202612271200"));
        assert!(super::is_newer(&tags, "0.1.0"));
        assert!(!super::is_newer(&tags, "0.16.0-alpha.5"));
        assert!(!super::is_newer(&[], "0.16.0-alpha.4"));
    }

    #[test]
    fn stale_cache_after_upgrade_is_not_an_update() {
        let f = super::UpdateFile { latest: Some("0.16.0-alpha.3".into()), ..Default::default() };
        assert!(!f.newer);
        let f = super::UpdateFile { latest: Some(env!("CARGO_PKG_VERSION").into()), newer: true, ..Default::default() };
        assert!(!super::state_from(&f).newer);
        let f = super::UpdateFile { latest: Some("0.16.0-alpha.3".into()), newer: true, ..Default::default() };
        assert!(super::state_from(&f).newer);
    }

    #[test]
    fn parses_tags() {
        assert!(super::parse_tag("v0.1.0").is_some());
        assert!(super::parse_tag("1.2.2").is_some());
        assert!(super::parse_tag("junk").is_none());
        let a = super::parse_tag("v0.1.0").unwrap();
        let b = super::parse_tag("v0.1.1").unwrap();
        assert!(b > a);
    }
}
