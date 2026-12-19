# Building QuietHealth on Debian-based Linux

QuietHealth is developed for Debian-based Linux first. Windows is deferred. Tested on Pop!_OS 26.04. Debian 13 and Ubuntu 24.04 or newer should use the same package names.

## System packages

```sh
sudo apt update
sudo apt install \
  git build-essential pkg-config curl wget file perl \
  libwebkit2gtk-4.1-dev libgtk-3-dev libsoup-3.0-dev \
  libayatana-appindicator3-dev librsvg2-dev
```

OpenSSL development files are not required. SQLCipher uses its bundled libtomcrypt provider.

## Rust and cargo tools

Install Rust stable through rustup, then add the WebAssembly target:

```sh
rustup default stable
rustup target add wasm32-unknown-unknown
```

Install the cargo tools at the versions used by the Linux build:

```sh
cargo install trunk --version 0.22.2 --locked
cargo install tauri-cli --version 2.13.0 --locked
cargo install cargo-deny --locked
cargo install cargo-audit --locked
```

## Verify and build

From the repository root:

```sh
cd app
cargo test --workspace --exclude qh-ui
cargo clippy --workspace --exclude qh-ui -- -D warnings
cargo deny check
cargo audit
cargo check -p qh-ui --target wasm32-unknown-unknown
```

Run the app:

```sh
cd app/crates/quiethealth
cargo tauri dev
```

Build the Debian package:

```sh
cd app/crates/quiethealth
cargo tauri build
```

The package is written under `app/target/release/bundle/deb/`.

## Dependency rule

Do not run plain `cargo update`. It re-resolves everything and can silently bump build dependencies. Update packages by name:

```sh
cargo update -p <crate>
```
