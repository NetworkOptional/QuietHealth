//! One-way copy from the Captain application identity. The old folder is
//! never changed, so it remains a backup if the owner needs to compare or
//! recover something by hand.

use std::path::{Path, PathBuf};

pub const CAPTAIN_ID: &str = "com.thecaptaindumbass.quiethealth";
pub const DB_FILE: &str = "quiethealth.db";
const DB_WAL_FILE: &str = "quiethealth.db-wal";
const DB_SHM_FILE: &str = "quiethealth.db-shm";

fn copy_old_data(old: &Path, dir: &Path) -> Result<bool, String> {
    if dir.join(DB_FILE).exists() || !old.join(DB_FILE).is_file() {
        return Ok(false);
    }
    let files = [DB_FILE, DB_WAL_FILE];
    let found: Vec<&str> = files.into_iter().filter(|f| old.join(f).is_file()).collect();
    let copying = |f: &str| dir.join(format!("{f}.copying"));
    std::fs::create_dir_all(dir).map_err(|e| format!("Could not create {}: {e}", dir.display()))?;
    for f in &found {
        let from = old.join(f);
        std::fs::copy(&from, copying(f)).map_err(|e| format!("Could not copy {}: {e}", from.display()))?;
    }
    for f in files.into_iter().chain([DB_SHM_FILE]) {
        let path = dir.join(f);
        if found.contains(&f) {
            std::fs::rename(copying(f), &path).map_err(|e| format!("Could not save {}: {e}", path.display()))?;
        } else if path.exists() {
            std::fs::remove_file(&path).map_err(|e| format!("Could not remove {}: {e}", path.display()))?;
        }
    }
    Ok(true)
}

/// Picks the data folder and whether the legacy keyring entry should win.
/// If copying fails, the old folder is returned so no data goes missing.
pub fn choose_data_dir(new_dir: &Path, legacy_dir: &Path) -> (PathBuf, Option<String>, bool) {
    if new_dir.join(DB_FILE).exists() {
        return (new_dir.to_path_buf(), None, false);
    }
    if !legacy_dir.join(DB_FILE).is_file() {
        return (new_dir.to_path_buf(), None, false);
    }
    match copy_old_data(legacy_dir, new_dir) {
        Ok(_) => (new_dir.to_path_buf(), None, true),
        Err(e) => (legacy_dir.to_path_buf(), Some(e), true),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("qh-migration-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn legacy_database_copies_and_stays_in_place() {
        let root = temp("copy");
        let old = root.join("old");
        let new = root.join("new");
        std::fs::create_dir_all(&old).unwrap();
        std::fs::write(old.join(DB_FILE), b"db").unwrap();
        std::fs::write(old.join(DB_WAL_FILE), b"wal").unwrap();
        std::fs::write(old.join(DB_SHM_FILE), b"shm").unwrap();

        let (dir, error, legacy_key) = choose_data_dir(&new, &old);

        assert_eq!(dir, new);
        assert_eq!(error, None);
        assert!(legacy_key);
        assert_eq!(std::fs::read(new.join(DB_FILE)).unwrap(), b"db");
        assert_eq!(std::fs::read(new.join(DB_WAL_FILE)).unwrap(), b"wal");
        assert!(!new.join(DB_SHM_FILE).exists());
        assert_eq!(std::fs::read(old.join(DB_FILE)).unwrap(), b"db");
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn an_existing_new_database_wins() {
        let root = temp("existing");
        let old = root.join("old");
        let new = root.join("new");
        std::fs::create_dir_all(&old).unwrap();
        std::fs::create_dir_all(&new).unwrap();
        std::fs::write(old.join(DB_FILE), b"old").unwrap();
        std::fs::write(new.join(DB_FILE), b"new").unwrap();

        let (dir, error, legacy_key) = choose_data_dir(&new, &old);

        assert_eq!(dir, new);
        assert_eq!(error, None);
        assert!(!legacy_key);
        assert_eq!(std::fs::read(new.join(DB_FILE)).unwrap(), b"new");
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn copy_failure_uses_the_old_folder() {
        let root = temp("failure");
        let old = root.join("old");
        let blocked_new = root.join("new");
        std::fs::create_dir_all(&old).unwrap();
        std::fs::write(old.join(DB_FILE), b"db").unwrap();
        std::fs::write(&blocked_new, b"not a directory").unwrap();

        let (dir, error, legacy_key) = choose_data_dir(&blocked_new, &old);

        assert_eq!(dir, old);
        assert!(error.is_some());
        assert!(legacy_key);
        let _ = std::fs::remove_dir_all(root);
    }
}
