# Contributing

QuietHealth is personal software that happens to be open source. If you are
building something, you are welcome - contributors over critics.

## The rules that matter

- The app works fully offline. Network calls are limited to user-started food
  lookups and recipe imports behind the network consent setting.
- No telemetry, no analytics, no phone-home. This is not negotiable.
- Personal data is encrypted at rest. Do not add a write path that skips it.
- Nothing is locked behind a paywall. That is the entire reason the app exists.
- Permissions get asked for when they are needed, and only then.

## Working on it

Code lives in `app/` as a Cargo workspace: `qh-core` holds the models (pure
Rust - the UI compiles it to wasm, so no native deps ever), `qh-store` holds
the encrypted SQLCipher store, `qh-ui` is the Leptos frontend, `quiethealth` is
the Tauri shell. Logic goes in `qh-core` or `qh-store` so it can be tested
without a UI.

Run `cargo test --workspace --exclude qh-ui` from `app/` before pushing.
