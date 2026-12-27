# Building QuietHealth on Linux

These steps build the Debian package on a Debian-based machine (Debian, Ubuntu, Pop!_OS).

## 1. System dependencies

Install the compiler toolchain, the Tauri 2 webview and cryptography dependencies and the packaging tools:

```sh
sudo apt update
sudo apt install -y build-essential curl wget file libssl-dev libgtk-3-dev \
  libayatana-appindicator3-dev librsvg2-dev libsoup-3.0-dev libwebkit2gtk-4.1-dev \
  libjavascriptcoregtk-4.1-dev pkg-config
```

Install Rust through rustup (the distribution package is too old for the workspace):

```sh
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
source "$HOME/.cargo/env"
rustup target add wasm32-unknown-unknown
```

Install the two cargo helpers the build needs:

```sh
cargo install trunk
cargo install tauri-cli --version '^2'
```

## 2. Build

```sh
cd app
cargo test --workspace --exclude qh-ui
cd crates/quiethealth
cargo tauri build
```

`cargo tauri build` runs the trunk build of the WebAssembly front end itself. The Debian package lands in `app/target/release/bundle/deb/`.

## 3. Verify before packaging a release

```sh
cargo clippy --workspace --all-targets -- -D warnings
cargo deny check
```

`cargo deny` must be all green before a release is tagged. The one documented exception is the zbus advisory in `app/deny.toml`, which is blocked upstream on the Tauri plugins and is a local-only denial of service with no data exposure.

## 4. Install

```sh
sudo apt install ./app/target/release/bundle/deb/quiethealth_*_amd64.deb
```

Installing a newer package the same way upgrades in place and keeps the user data.
