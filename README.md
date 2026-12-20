# QuietHealth

Private, local-first health tracking for the desktop. It tracks weight, GLP-1 doses, medications, food and macros, water, glucose readings and vital measurements. All data stays on the machine, encrypted. No account, no cloud, no phone-home or paywall.

Built with Rust, Tauri 2 and Leptos. Debian-based Linux and Windows 11 are active alpha targets.

## Alpha status

QuietHealth 0.16.0-alpha.3 is an alpha release. It is usable enough to test, but features and the data format may change before a stable release. Keep your own backups. QuietHealth is provided as is, without warranty, under the GPL.

QuietHealth is not medical advice, diagnosis or treatment. It is a personal record and does not replace a clinician.

## Features

- Dashboard with daily calorie, macro and water targets, weight trend and recent entries
- Weight goal tracking with planned pace, actual pace and a realized deficit estimate
- GLP-1 dose logging with standard titration steps, injection sites and custom medications
- Medication list with start and stop dates, prescribers and curated interaction prompts
- Food logging by servings, grams or ounces, with manual entry and barcode lookup
- Recipe import from a URL or pasted page source, with editing, cloning and photos
- Water tracking, glucose readings and blood pressure, pulse and SpO2 checks
- Charts for trends and daily totals
- Imperial or metric display units, system, light and dark themes
- Made up demo data that can be loaded and cleared from Settings

Still planned or in progress: food database seeding, per-ingredient recipe nutrition estimates, exercise tracking, deeper interaction checks and reports/exports.

## Screenshots

Every measurement, medication, dose, meal and vital sign in these captures is invented demo data.

![Dashboard with daily targets, current entries and trends](docs/screenshots/01-dashboard.png)

![Food log with meals and nutrition totals](docs/screenshots/02-food.png)

![Charts for weight, water, calories and macro history](docs/screenshots/03-charts.png)

![Dose log with GLP-1 entries and injection sites](docs/screenshots/04-doses.png)

![Settings in dark mode with alpha status, data location and project links](docs/screenshots/05-settings-dark.png)

![Dashboard in dark mode](docs/screenshots/06-dashboard-dark.png)

## Security model

- QuietHealth opens no listening port and has no account, cloud service, analytics or telemetry.
- The database is SQLCipher-encrypted SQLite from the first byte.
- The database key is generated randomly on first run and stored in the operating system keyring, not beside the database.
- Network calls happen only for user-initiated lookups and imports, behind the consent setting. Nothing runs in the background.
- A barcode lookup sends only the barcode digits. A recipe import fetches only the page or image you asked for. Log entries never leave the machine.
- Everything except a fresh food lookup or recipe import works offline. Foods already in the local cache work fully offline.

## Install

Download the installer and `quiethealth_0.16.0-alpha.3_SHA256SUMS.txt` from the [0.16.0-alpha.3 release](https://github.com/NetworkOptional/QuietHealth/releases/tag/v0.16.0-alpha.3). Verify the download before installing it.

### Debian, Ubuntu and Pop!_OS

```sh
sha256sum -c quiethealth_0.16.0-alpha.3_SHA256SUMS.txt --ignore-missing
sudo apt install ./quiethealth_0.16.0-alpha.3_amd64.deb
```

`sha256sum -c` must print `quiethealth_0.16.0-alpha.3_amd64.deb: OK`. Removing the package leaves your data in place.

On COSMIC, opening the `.deb` in COSMIC Store currently shows only an uninstall button because of an upstream COSMIC Store bug. Do not uninstall first. Use the `sudo apt install` command above, which upgrades in place.

### Windows 11

`QuietHealth_0.16.0-alpha.3_x64-setup.exe` is the recommended per-user installer. `QuietHealth_0.16.0-alpha.3_x64_en-US.msi` is the alternative installer for managed or all-user installations. Check the hash before running either one:

```powershell
Get-FileHash .\QuietHealth_0.16.0-alpha.3_x64-setup.exe -Algorithm SHA256
```

The installers are not code signed yet, so SmartScreen may warn. Check the hash first, then choose **More info** and **Run anyway** only if it matches the release checksum. Removing either installer leaves your data in place.

## Data and migration

The encrypted database lives at:

```text
~/.local/share/com.networkoptional.quiethealth/quiethealth.db
```

On Windows it lives at:

```text
%APPDATA%\com.networkoptional.quiethealth\quiethealth.db
```

When you upgrade from 0.15.6 or earlier, first start copies the database from `~/.local/share/com.thecaptaindumbass.quiethealth/` once. It also copies the QuietHealth database key inside the operating system keyring to the Network Optional™ service name. The old folder and old keyring entry stay in place as backups.

The package never touches either data folder when it is removed. Delete the data folders and keyring entries yourself to remove all QuietHealth data.

## Build

Set up a Debian-based machine with [docs/build-linux.md](docs/build-linux.md), then:

```sh
cd app
cargo test --workspace --exclude qh-ui
cd crates/quiethealth
cargo tauri build
```

The package is written to `app/target/release/bundle/deb/`.

## Layout

| Folder or crate | Purpose |
|---|---|
| `app/crates/qh-core` | Shared models, targets, units and interaction rules |
| `app/crates/qh-store` | SQLCipher storage and migrations |
| `app/crates/qh-ui` | Rust/WebAssembly user interface (Leptos) |
| `app/crates/quiethealth` | Tauri 2 desktop shell, commands, recipes and food lookups |
| `docs/` | Linux build guide and demo screenshots |

## License

Copyright (C) 2026 Dennis Ayotte

QuietHealth is free software: you can redistribute it and/or modify it under the terms of the GNU General Public License as published by the Free Software Foundation, either version 3 of the License or (at your option) any later version. See [LICENSE](LICENSE).

Network Optional™ is a trademark of Dennis Ayotte. U.S. Trademark Application Serial No. 50280315 is pending.
