# Developing RushStudio

## Setup

```sh
# Linux (Debian/Ubuntu)
sudo apt install pkg-config libasound2-dev libudev-dev
rustup toolchain install stable          # 1.95+ required
cargo build --bin rustudio               # dev build (~30 min cold on 2 cores; 5–7 min incremental)
```

Windows and macOS work as in upstream; see `docs/UPSTREAM-README.md`.
Android and iOS: [BUILD_ANDROID.md](BUILD_ANDROID.md), [BUILD_IOS.md](BUILD_IOS.md).

## Where things are

- RushStudio product layer: `src/rush/` (see ARCHITECTURE.md)
- Identity, links and feature switches: `crates/rustudio-core/src/branding.rs`
- Themes: `crates/rustudio-addons/builtins/rush-dark`, `rush-light`
- Icons: `assets/icons/rushstudio.svg` (source) → `rushstudio-<size>.png`, `rushstudio.ico`
- Upstream docs (still accurate for the engine): `docs/`, `docs/DEVELOPING.md`

## Tests

```sh
cargo test -p rustudio --lib rush::                      # RushStudio layer
cargo test -p rustudio-core branding                     # identity constants
cargo test -p rustudio-addons rush_themes                # theme registration
cargo test --workspace                                   # everything (slow)
```

What the RushStudio tests cover: every Rush Behavior compiles as Luau,
attribute round-trips and sanitizing, user-edit detection, templates build
and survive an `.rbxl` save and reopen, Easy/Pro never mutates the saved
layout, design tokens match the theme file, WCAG contrast, touch-target
minimums, Academy lesson coverage.

## Seeing it

The upstream harness drives the real app headlessly (Xvfb + Mesa works with
no GPU):

```sh
# Mobile home at phone size (settings file turns the touch UI on)
echo '{"mobile_ui": true}' > /tmp/s.json
RUSTUDIO_SETTINGS_FILE=/tmp/s.json RUSTUDIO_START_PAGE=1 \
  xvfb-run -a -s "-screen 0 1280x1000x24" ./target/debug/rustudio --window 430x900 --screenshot home.png

# Force the first-run introduction
RUSTUDIO_RUSH_ONBOARDING=1 RUSTUDIO_SETTINGS_FILE=/tmp/s.json RUSTUDIO_START_PAGE=1 \
  xvfb-run -a ./target/debug/rustudio --window 430x900 --screenshot intro.png

# Play a saved template and screenshot it
./target/debug/rustudio obby.rbxl --play --shots 3,8 --screenshot obby.png
```

Useful environment switches: `RUSTUDIO_RUSH_ONBOARDING=0|1`,
`RUSTUDIO_SETTINGS_FILE`, `RUSTUDIO_START_PAGE=1`, `RUSTUDIO_NO_START_PAGE=1`.

## Adding a Rush Behavior

1. Add a `Behavior { … }` entry to `ALL` in `src/rush/behaviors.rs`: id,
   name, plain-language summary, Tabler icon, category, params and part
   tweaks, plus the Luau `body`. Read every setting with
   `setting("Key", default)`, never with literals.
2. If you change an existing template's code, bump `TEMPLATE_VERSION`.
   Existing scripts then show **Update code**, which asks first when the
   user edited the code.
3. Run `cargo test -p rustudio --lib rush::behaviors`. The test compiles every
   template with the real Luau compiler.
4. Use only engine APIs that exist (check `docs/ENGINE-GAPS.md` and
   `api-dump.json`).

## Adding a template

Add a variant to `RushTemplate` in `src/rush/templates.rs` and build it with
`block` / `coin` / `with_behavior` / `label`. The round-trip test covers it
automatically. Keep templates playable offline. Don't add an entry whose
place is empty.

## Staying in sync with upstream Rustudio

```sh
git remote add upstream https://github.com/rustudio-org/rustudio.git
git fetch upstream
git merge upstream/main         # or a release tag
```

Expect conflicts only where RushStudio edits upstream files. They're listed
in ARCHITECTURE.md ("Where RushStudio hooks in") and CHANGELOG.md. Those edits
are kept small on purpose. After a merge:

1. Upstream's new texts say "Rustudio". `python3 tools/rush/names.py .` lists
   every text in the Rust code that holds the name. Change what a person can
   see; leave ids, file names, environment variables and data keys.
2. If upstream renamed the Android activity or added JNI callbacks, rename the new
   `Java_io_github_rippelz_rustudio_RustudioActivity_*` symbols to
   `Java_com_rushverse_rushstudio_RushStudioActivity_*`.
3. Check that `update.rs` still reads its feed from `branding` and that
   `ALLOW_COOKIE_PASTE` still gates both cookie UIs.
4. `cargo test -p rustudio --lib rush::`.

## Style

Follow upstream's `AGENTS.md`: keep changes focused, match the surrounding
style, and state the basis of any tuning value. RushStudio UI code takes
colors, sizes and type from `rush::tokens` and never hard-codes them.
