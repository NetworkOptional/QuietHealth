# Changelog

All notable changes to QuietHealth live here. Newest first.

## [Unreleased]

## [0.16.0-alpha.4] - 2026-12-27

### Added

- Optional update check in Settings. QuietHealth can tell you when a newer release exists. It asks GitHub for the public release listing and nothing more: it never downloads, never installs and sends nothing about you. Off until you turn it on, with a manual check and a daily or weekly automatic check. A notice in the sidebar appears when a newer release exists.

### Changed

- The in-app help and the network permission descriptions now cover the update check honestly.
- The MSI installer is dropped. The per-user NSIS setup remains the Windows installer.

## [0.16.0-alpha.3] - 2026-12-19

### Changed

- Routine dependency maintenance updated jiff, cc, Tauri, getrandom and base64.
- The random database key generator moved to the current getrandom API.
- The declared Rust version now matches the current Tauri dependency requirement.
- SQLCipher stayed at version 421 because libsqlite3-sys exact-pins the same version.

## [0.16.0-alpha.2] - 2026-12-19

### Added

- Windows NSIS and MSI installers joined the alpha release.

## [0.16.0-alpha.1] - 2026-12-19

### Changed

- The application identity is now `com.networkoptional.quiethealth`. On first start the encrypted database is copied once from the Captain identity folder and the old folder stays in place as a backup.
- The database key is copied inside the operating system keyring to the Network Optional service name. The old keyring entry stays in place as a backup.
- Settings now marks the application as alpha, shows the data folder and includes allowlisted buttons for the GitHub repository and project homepage. The default window is larger so the added release and privacy information fits better.
- Network consent is now enforced by the backend commands as well as the interface, and the help and permissions copy accurately describes food lookups and recipe imports.
- Release metadata, documentation and download instructions now use Network Optional and versioned checksum files.

## [0.15.6] - 2026-12-12

### Fixed

- Adding a food entry wrote it but the list stayed stale until the panel
  remounted. `refresh()` spawned a scoped task from inside another task's
  continuation, so it inherited an owner that died the moment the outer
  task finished and was cancelled before the reload ever ran. It now uses
  the unscoped spawn; every write is already sset-guarded.

### Changed

- SQLCipher's crypto provider moved from vendored OpenSSL to the
  libtomcrypt bundled inside sqlcipher-src. openssl-sys and openssl-src
  left the dependency tree, so builds no longer need perl and the linker
  stopped warning about a PDB it was never going to find.

## [0.15.5] - 2026-12-12

### Fixed

- The window-level drag listeners on the Food panel never got removed. Each
  visit added two more and every one kept firing after the panel died, so
  moving the mouse after leaving Food read a disposed signal and poisoned
  the UI. Handles are now held and removed on cleanup, with try_get as
  backstop.
- The panic hook now records the JS stack trace to localStorage and the
  console, so a future panic names its call site instead of only the line
  inside reactive_graph that threw.

## [0.15.4] - 2026-12-12

- Second pass on the freeze: the same disposed-value panic could
  still fire when a background task outlived the panel that started
  it. Panel tasks now run scoped to their owner - leave a page and
  its in-flight loads are cancelled instead of finishing into dead
  memory. Callbacks invoked after their panel is gone are skipped
  instead of panicking.

## [0.15.3] - 2026-12-11

- Fixed the freezes for real. The panic banner caught it: every
  panel fires off background data loads, and if you switched tabs
  before a call answered, the panel's signals were already gone.
  Writing to a disposed signal panics and poisons the whole
  interface - page painted, every click dead. All signal writes now
  no-op once the owner is gone instead of panicking, so a slow call
  finishing after you leave a page costs nothing.

## [0.15.2] - 2026-12-11

- Fixed the app freezing at random. Recipe import, image fetch and
  the barcode lookup made blocking web requests on the app's main
  event loop with no timeout. A stalled connection froze the whole
  window and the only way out was killing the app. Those commands
  now run off the main loop and every request times out at 20
  seconds instead of hanging forever.
- If a panic still ever takes the interface down, a red banner now
  names the error instead of going silent, and the detail is kept
  for the next launch so it can be reported.
- Devtools are enabled in the window (F12) for troubleshooting.
- Adding a medication no longer crashes on a start date that fails
  to parse; it falls back to today.

## [0.15.1] - 2026-12-11

- Fixed "Log serving" on saved recipes failing with an argument error.
- Fixed recipe images never being stored: the image bytes and mime
  type were sent under argument names Tauri ignored, so they were
  silently dropped on save. Saved recipes show their image now.
- Fixed the same class of bug in recipe editing: "Remove photo" and
  image replacement were dropped the same way. Recipes saved before
  this fix can get their image back with Edit > Attach photo.

## [0.15.0] - 2026-12-11

- Medications gets its own page under Log, separate from the GLP-1
  Doses page. Add a med with name, strength, form, schedule, an
  optional prescriber, and the day it started. Stop marks the date it
  ended; Restart brings it back. The list answers "what am I on and
  what got added or dropped" for a doctor visit.
- A "Worth asking about" card flags when two meds on the list hit a
  known-risk pair (NSAIDs with blood thinners, opioids with
  benzodiazepines, GLP-1s with insulin, and so on). It is a short
  fixed list of pairs, works fully offline, and the card says it is
  not a real interaction check - it is a prompt for a conversation,
  not a verdict.
- Medication export is part of the Reports page when it lands.

## [0.14.2] - 2026-12-11

- Log food by weight. When a serving label contains grams (100 g,
  1 cup (240 g), 1 steak (372 g)) the log row gets a unit picker -
  servings, grams, or ounces - so a whole package logs as one amount
  instead of a decimal serving count.
- Store scale barcodes (UPC-A starting with 2, printed at the deli or
  butcher) skip the Open Food Facts call entirely - nothing to find
  there. The toast says what the barcode is and opens manual entry.

## [0.14.1] - 2026-12-11

- Recipe image fetches now send browser headers and the page URL as
  Referer. Protected sites that refuse a bot-looking UA still block,
  but the attach-your-own-photo button covers them.
- Steps import handles more layouts: directions on a separate HowTo
  block, steps/step keys, and single strings with embedded newlines
  split into lines.
- Saved recipes list updates in place after save, edit, or delete.
  Before, it needed a page reload to show the change.
- "My version" on a saved recipe opens a copy in the editor - fix it
  to match what you actually cooked and save it as a new recipe,
  leaving the import untouched.
- The paste-source box clears and collapses after a successful parse
  so the raw HTML blob does not linger.

## [0.14.0] - 2026-12-11

- Weight goal support. Settings gets a goal weight and a weekly pace
  (maintain to 2 lb/week). The calorie target becomes maintenance
  minus the deficit - 1 lb of fat is about 3500 kcal, so 1 lb/week is
  a 500 kcal/day deficit - and the dashboard ring follows it.
- Targets clamp at a safety floor (1200 kcal female, 1500 male) and a
  note says when the clamp engaged.
- The Weight page has a Goal card: current to goal, the planned pace
  date, the date from your actual recent trend (28-day slope), and a
  realized deficit from days you actually logged food. Under-eating
  gets flagged, which matters for GLP-1 users who can under-eat
  without noticing.
- Lose and maintain only. Gaining is not modeled yet.

## [0.13.1] - 2026-12-11

- Big recipe sites (thekitchn, allrecipes) refuse automated fetches -
  bot detection, not something headers fix. Import now sends real
  browser headers anyway, and a refused fetch tells you why and opens
  the fallback: "Paste page source instead" takes the HTML you copy from
  your own browser's view-source and parses it locally. Works on every
  site; the only request it makes is fetching the recipe's image.
- Saved recipes are editable now - Edit puts the card back in the
  draft editor, and you can attach, replace or remove the photo from
  a local file (useful for "By hand" recipes and sites whose images
  refuse to fetch).
- The image column tolerates a missing mime type (defaults to jpeg)
  and image display failures surface as toasts instead of failing
  silently.
- The consent popup and the page copy now say all of this up front so a
  refusal is not a surprise.

## [0.13.0] - 2026-12-11

- Meals is a real page now. Paste a recipe link, hit Import, and the
  page's schema.org recipe data comes back as a draft: name, ingredient
  lines, steps, yield, and whatever nutrition the site published.
  Nothing saves until you review it - edit ingredients, fix the
  numbers, swap what you actually cooked, then Save. "By hand" opens the
  same editor blank for sites that do not publish recipe data.
- The recipe's image is fetched once at import and stored in the
  encrypted database. The webview never pulls it again.
- Saved recipes get a card with image, per-serving nutrients, a
  collapsible ingredient/step view, and a Log row: servings + meal +
  Log serving writes it to the day's food diary through the same food
  log everything else uses, so totals, gauges, and charts just work.
- Nutrients carry an honest flag: numbers from the site are labeled as
  site estimates on the card and in the editor. Per-ingredient
  estimation from the local USDA data is the next step.
- Appearance gets a System option that follows the OS light/dark
  setting live.
- Importing needs the same one-time network consent the barcode lookup
  uses.

## [0.12.1] - 2026-12-11

- Toasts float again. They were plain flex children of the shell, so a
  toast rendered as a thin strip squeezed between the rail and the
  content instead of a popup. Now fixed bottom-right with a shadow; the
  6 second auto-dismiss and the x are unchanged.
- The welcome form prefills from the stored profile and name instead of
  opening blank, so saving it does not look like it ignored what was
  already there.

## [0.12.0] - 2026-12-11

- First-run welcome screen. Until it is dismissed the app shows an
  opaque overlay with a short "Why I built this" note and a basic
  profile form: name, age, sex, height, activity. Every field is
  optional and "Skip for now" dismisses it just the same. Saving writes
  the same profile Settings already uses, so the targets light up right
  away. It shows once; the flag is `meta.onboarded`.
- Settings > Profile gained a Name field (stored as `meta.name`).
  Welcome and Settings write to the same place either way.

## [0.11.0] - 2026-12-11

- Light theme is now the default, with a Dark option under Settings >
  Appearance. The switch applies instantly and persists. Every color,
  shadow, and gauge element runs off theme variables; nothing is
  hardcoded per theme.
- Dashboard reworked around a "Today" card: a big arc for calories with
  the number inside the ring, and a column of thin progress rows for
  water, protein, fiber, sodium, caffeine, blood pressure, and SpO2.
  Rows keep the zone colors (amber under halfway, accent approaching,
  brighter when met, red over a ceiling) and click through to their
  panels. Vitals rows show band labels (normal, elevated, high) instead
  of percentages.
- The old tile grid of eight small gauges is gone. Gauges survive in a
  bigger role: the calorie ring and the same zone-color logic now drive
  the progress rows.
- Quote of the day at the foot of the Today card. A local list of about
  fifty lines rotates once per day, deterministic by date - no network
  feed, no slot machine on every render. Some are original, some from
  the GLP-1 list in docs, a few attributed to real people.

## [0.10.1] - 2026-12-11

- Glucose entries now have a type: daily average (date only, parked at
  noon so it sorts into its day) or timed reading (date + clock time).
  The form defaults to daily average since that is what a CGM reports;
  Timed reading is still there for fingersticks and spot checks.
- Daily-average rows show the date plus an "avg" tag in the Recent list
  and "(daily avg)" in the dashboard feed.
- Migration is additive: a `kind` column is added to existing databases
  and every current row becomes a timed reading. No data is touched.

## [0.10.0] - 2026-12-11

- New shell: the top nav bar is now a left rail with grouped sections
  (Log, Review, App) and Home on its own at the top. The rail shows the
  logo, version, and the "private by design" line at the bottom.
- Full page map is in place. Three pages land as coming-soon stubs with
  a description of what they will do: Meals (one-tap saved food groups),
  Exercise (walking in steps, running in miles or km), and Reports
  (printable summaries and CSV exports).
- Look pass across the app: deeper dark palette with a faint accent
  glow, rounded panels with light shadows, pill-style nav with an
  accent active state, keyboard focus outlines, and a wider content
  area so the dashboard has room to breathe.
- Three new icons: meals (stacked plates), exercise (walking figure),
  reports (a page).

## [0.9.5] - 2026-12-09

- Food diary is now one table per section (Today, History) with a real
  header row, so day and meal headers are rows on the same grid instead
  of separate tables that each sized themselves.
- Columns resize spreadsheet-style: drag the edge between header cells.
  Widths are shared, so resizing once aligns every table in the panel.
- Today rows show clock time only ("8:26 AM") instead of repeating the
  date under a Today heading, which was truncating in the narrow column.

## [0.9.4] - 2026-12-08

- Food diary tables (Today and the paged History) now use fixed column
  widths, so times, names, servings, and calories line up across every
  meal group and day instead of sizing to each table's contents. Long
  food names truncate with an ellipsis. The Today section also gained
  the delete button for consistency.

## [0.9.3] - 2026-12-08

- Every entry row now has a delete button: dashboard activity feed, all
  Recent lists (weight, water, doses, glucose, vitals), and each day in
  the Food history. Deleting refreshes the whole app, so totals, cards,
  gauges, and charts recalculate immediately. Table names are whitelisted
  server-side in the new delete_entry command.
- Swept a stray en dash out of the glucose hint text.

## [0.9.2] - 2026-12-08

- Toast messages auto-dismiss after 6 seconds and gained a visible x
  button (clicking the toast still dismisses it too).
- Food panel: the flat Recent food log became a paged History section.
  Week view shows the current Monday-Sunday week grouped by day then
  meal; Month view shows the calendar month. Earlier/Later controls
  page back through periods.

## [0.9.1] - 2026-12-08

- Split the crammed Last vitals stat card into three cards that fill
  the row: Blood pressure (115/83 mmHg), Pulse (bpm), and SpO2 (%),
  each with its own icon (medical cross, ECG line, air) and its own
  latest-reading lookup so a partial entry still shows.

## [0.9.0] - 2026-12-08

- Charts panel gained a 7 days / 5 weeks range toggle. The water and
  calorie bars switch from daily totals to trailing 7-day weekly rollups,
  and the nutrient table switches from daily rows to weekly rows labeled
  by week-of date with a 7x target row.
- Settings gained a Demo data section: Load demo data seeds about five
  weeks of plausible entries (weight trending down, water, three meals a
  day, weekly Zepbound doses, fasting and post-meal glucose, BP/pulse/
  SpO2 readings); Clear demo data removes exactly those rows and leaves
  real entries untouched.
- Fixed reseeding after a clear (an empty demo_ids marker counted as
  loaded).

## [0.8.1] - 2026-12-08

- Dashboard gauge wall gained two band-scaled tiles: blood pressure
  (green under 120, amber to 129, orange to 139, red at 140+) and SpO2
  (green at 95+, amber 90-94, red below 90), each showing the latest
  reading and clicking through to Vitals.

## [0.8.0] - 2026-12-08

- Vitals panel: blood pressure (systolic/diastolic mmHg), pulse (bpm),
  and SpO2 (%) in one spot-check entry; any subset saves. vitals table,
  add_vital/list_vitals commands, Recent list, activity-feed rows, and
  a Last vitals dashboard card.
- Gauges moved to the top of the dashboard and gained zone colors:
  amber under halfway, accent approaching, brighter when the target is
  met, red past a ceiling.

## [0.7.0] - 2026-12-08

- NOC tiles now use real semicircular gauges (arc fill + needle) instead
  of progress bars; the needle pegs and the arc goes red when a
  ceiling metric passes 100%.
- Network consent gate: the first food lookup shows a consent card
  explaining exactly what is sent (barcode digits only) before any
  request goes out. A new Food database lookups switch in Settings
  can revoke it, which makes the app ask again next time.

## [0.6.0] - 2026-12-08

- User profile in Settings (age, sex, height, activity) stored in the
  encrypted DB, driving evidence-based daily targets: Mifflin-St Jeor
  calorie estimate, protein RDA 0.8 g/kg, fiber and water adequate
  intakes by age and sex, and ceilings for sodium (2300 mg), added sugar
  (10% of calories), and caffeine (400 mg).
- Dashboard gained a NOC-style Today vs targets tile grid: six progress
  meters (water, calories, protein, fiber, sodium, caffeine), each
  clickable through to its panel.
- Charts nutrient table gained a target row.
- icon.ico added to the bundle icon list so Windows embeds the real mark
  (title bar, taskbar, installer) instead of a blank resource.

## [0.5.2] - 2026-12-08

- Food panel gained a Today section: entries grouped by meal with
  per-meal calorie subtotals and a day total.
- Charts panel gained a Macro split stacked bar (protein/carbs/fat,
  today) and a last-7-days nutrient table covering calories, protein,
  carbs, fat, fiber, sugar, sodium, and caffeine.

## [0.5.1] - 2026-12-08

- Fixed unstyled SVG icons rendering at container width (icon rules
  were appended to a stray styles.css instead of styles/app.css).

## [0.5.0] - 2026-12-08

- Inline SVG icon set across the nav and dashboard stat cards (plate,
  glass, scale, injector, droplet, charts, help, settings) plus the
  QuietHealth mark in the header.
- New Charts panel: weight and glucose trend lines plus 7-day daily-total
  bar charts for water and calories. All hand-rolled SVG, no chart
  library, CSP unchanged.

## [0.4.0] - 2026-12-08

- Glucose logging panel (mg/dL, when, note), a Last glucose stat card,
  glucose rows in the activity feed, and a Trends section with pure-SVG
  weight/glucose trend lines (no chart library; weight honors the units
  setting).

## [0.3.3] - 2026-12-08

- Help panel: what leaves the machine on a food lookup (the barcode,
  nothing else), where data lives, offline behavior, permissions.
- Fix: food log submit failed - Tauri wants the command arg camelCase
  (`foodId`). Fix: OFF serving labels no longer double-wrap
  ("1 serving (1 serving (33 g))").

## [0.3.2] - 2026-12-08

- Units preference (Imperial / Metric) in Settings: weight and water
  convert at input and display; storage stays lb/oz.

## [0.3.1] - 2026-12-08

- USDA FDC fallback: barcode lookups missing in Open Food Facts try FDC
  when a key is saved in Settings (masked field, stored in the encrypted
  DB). OFF 404s now fall through cleanly instead of erroring.
- Doses panel: dose select with the real titration steps per compound plus
  custom; injection-site select with common SQ sites plus custom. New app
  icon (SVG).

## [0.3.0] - 2026-12-08

- Food logging: barcode lookup against Open Food Facts (the app's only
  network call, and only when you press Look up), a local food cache,
  text search, manual food entry, servings/meal logging, and a Food
  today card on the dashboard.

## [0.2.0] - 2026-12-08

- Weight, dose and water logging with a first dashboard: entry forms, recent
  lists, merged activity feed, today's water total, GLP-1 dose tracking with
  site and notes. Storage grew a `water` table.

## [0.1.0] - 2026-12-08

- Scaffold: Cargo workspace (`qh-core`, `qh-ui`, `qh-store`, `quiethealth`),
  SQLCipher storage with the key in the OS keyring, Tauri 2 + Leptos shell,
  CI for Windows and Debian packages.
