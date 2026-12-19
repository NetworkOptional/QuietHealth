//! Where the database key lives: the OS keyring. Windows Credential Manager on
//! Windows, Secret Service on Linux. Generated once, reused after. When the
//! passphrase lock ships it will wrap this key, not re-encrypt the database.

const SERVICE: &str = "com.networkoptional.quiethealth";
const LEGACY_SERVICE: &str = "com.thecaptaindumbass.quiethealth";
const NAME: &str = "data-key";

fn generated_key() -> Result<String, String> {
    let mut bytes = [0u8; 32];
    getrandom::getrandom(&mut bytes).map_err(|e| e.to_string())?;
    Ok(bytes.iter().map(|b| format!("{b:02x}")).collect())
}

/// Returns the SQLCipher key, copying the Captain identity's key when the
/// legacy database is being carried forward. The legacy entry is left in
/// place as a backup. No key material is ever written to an error or log.
pub fn data_key(prefer_legacy: bool) -> Result<String, String> {
    let entry = keyring::Entry::new(SERVICE, NAME).map_err(|e| e.to_string())?;
    if prefer_legacy {
        let legacy = keyring::Entry::new(LEGACY_SERVICE, NAME).map_err(|e| e.to_string())?;
        match legacy.get_password() {
            Ok(key) => {
                entry.set_password(&key).map_err(|e| e.to_string())?;
                return Ok(key);
            }
            Err(keyring::Error::NoEntry) => {}
            Err(e) => return Err(e.to_string()),
        }
    }
    match entry.get_password() {
        Ok(key) => Ok(key),
        Err(keyring::Error::NoEntry) => {
            let key = generated_key()?;
            entry.set_password(&key).map_err(|e| e.to_string())?;
            Ok(key)
        }
        Err(e) => Err(e.to_string()),
    }
}
