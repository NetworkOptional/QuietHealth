//! Compiles the SQLCipher crypto provider (sqlcipher_provider.c) plus the
//! libtomcrypt sources shipped inside the sqlcipher-src crate into a static
//! library linked into the final binary.
//!
//! libsqlite3-sys is built with
//!   LIBSQLITE3_FLAGS="-DSQLCIPHER_CRYPTO_CUSTOM=qh_sqlcipher_setup"
//! (see app/.cargo/config.toml), so it links no crypto library of its own.
//! This is what it calls instead - and it is why openssl-sys, openssl-src
//! and the perl they need at build time are all out of the tree.

fn main() {
    let dir = sqlcipher_src::source_dir();

    let mut b = cc::Build::new();
    b.file("sqlcipher_provider.c")
        .include(dir.join(sqlcipher_src::LIBTOMCRYPT_INCLUDE_DIR))
        .include(dir) // sqlite3.h ships at the source root
        .warnings(false)
        .define("LTC_SOURCE", None) // building libtomcrypt itself, not consuming it
        .define("_CRT_SECURE_NO_WARNINGS", None);
    for f in sqlcipher_src::LIBTOMCRYPT_SOURCES {
        b.file(dir.join(f));
    }
    b.compile("qh_sqlcipher_crypto");

    // rng_get_bytes.c pulls CryptAcquireContext/CryptGenRandom on Windows.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        println!("cargo:rustc-link-lib=advapi32");
    }
}
