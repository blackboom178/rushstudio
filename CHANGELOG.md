# Changelog

## RushStudio 0.11.2-rush.2 (2026-12-14), Rushverse

### Added
- **Landscape editor** (`src/rush/orientation.rs`): on Android and iOS the
  editor turns to landscape (either side) while a place is open, editing or
  playing, and rotates freely again on the home screen, even when the
  phone's auto-rotate is off. It only acts while Menu → Display →
  Orientation is **Auto**. Picking Landscape, Portrait or Rotation Lock
  always wins. Toggle: Menu → RushStudio → Landscape Editor (default on).
  It talks to the native shell directly, so the user's saved choice stays
  "Auto" and never becomes a permanent lock.
- Easy | Pro segmented control on the home screen.
- Template previews: small pseudo-3D scenes (slabs on a perspective grid)
  instead of flat bars.
- Rush Behaviors: category-coloured icon tiles, fixed-height cards, a
  two-column library on wide panels, and the library shown in the empty
  state ("Select a part first" when tapped).

### Changed
- Home hero on landscape phones: brand and mode on one row, shorter action
  tiles, the three template cards on one row, all on the first screen.
- Template cards are laid out at an explicit width (fixes cards overflowing
  their slot in a row).
- The introduction adapts to short screens: icon beside the title, a scrolling
  body, and side-by-side mode cards and start buttons.
- The Academy coach card moves to bottom-centre in landscape (clear of the
  joystick) and under the tools bar in portrait.


RushStudio is a modified version of Rustudio 0.11.2
(<https://github.com/rustudio-org/rustudio>, GPL-3.0-only). Per GPL-3.0 §5(a),
this file records the modifications and their date.

## RushStudio 0.11.2-rush.1 (2026-12-14), Rushverse

### Added
- **RushStudio product layer** (`src/rush/`):
  - Design tokens: spacing, radii, type scale, 48dp/44pt touch targets,
    provisional Rushverse palette, and helpers for buttons and cards.
  - **Easy Mode / Pro Mode** (presentation only; first run starts in Easy).
  - **Rush Behaviors**: 16 configurable gameplay blocks that generate Luau
    Scripts. Settings are stored as Attributes, edits are detected by source
    hash, and regenerating edited code needs confirmation. Includes a
    behaviors panel (mobile drawer and desktop window) with plain-language
    quick changes (Stay in place / Solid / See-through).
  - **Offline templates**: Empty Baseplate, Classic Obby, Coin Simulator.
  - **Home hero** on the start page: Create New Game, Open Project, Import
    .rbxl, Continue Last (or Rush Academy), the mode switch, template cards,
    Academy, YouTube and About links. The mobile "Recent" tab is now "Home".
  - **Onboarding**: four skippable cards, shown once and replayable.
  - **Rush Academy**: 9 lessons. Steps check themselves against editor state
    where possible, and a coach card follows the active lesson.
- **Themes**: `RushStudio Dark` (new default) and `RushStudio Light` addons.
- `MobileAction::DrawerBehaviors` / `MobileDrawer::Behaviors`.
- Menu entries: Rush Academy, Rush Behaviors, Easy / Pro Mode, Replay
  RushStudio Introduction; a RUSHSTUDIO section in the mobile menu.
- `crates/rustudio-core/src/branding.rs`: the single source for product identity.
- Cargo profile `release-android-fast`.
- `tools/rush/rebrand.py` for rebranding strings after upstream merges.
- Docs: README (new), SOURCE_AUDIT, FEATURE_MATRIX, ARCHITECTURE,
  BUILD_ANDROID, BUILD_IOS, DEVELOPMENT, TEST_REPORT, KNOWN_LIMITATIONS,
  THIRD_PARTY_NOTICES, this file. Upstream README moved to
  `docs/UPSTREAM-README.md`.

### Changed
- User-visible product name Rustudio → RushStudio: window title, About
  dialog (now with brand, tagline, disclaimer, attribution and links), menus,
  start page, error dialogs, MCP server title, Android and iOS app labels.
- Android package `io.github.rippelz.rustudio` → `com.rushverse.rushstudio`;
  activity `RustudioActivity` → `RushStudioActivity` (Java sources moved,
  JNI symbols renamed); APK name `rushstudio-<version>-<abi>.apk`; launcher
  icons at the correct densities (48/72/96/144/192 px).
- iOS bundle id `com.rushverse.rushstudio`, product and display name
  RushStudio, document UTI `com.rushverse.rushstudio.model`, launch
  background #0C0E14. macOS bundle id changed the same way.
- App icon replaced by a provisional RushStudio mark (`assets/icons/rushstudio.svg`).
- Default UI theme `rustudio.studio-dark` → `rushverse.rush-dark`.
- Wayland/X11 app id `rustudio` → `rushstudio`.

### Removed or disabled
- **Self-updater disabled.** It polled upstream's releases and could
  replace the app with an upstream build. It now only runs when
  `branding::UPDATE_FEED` / `ANDROID_UPDATE_FEED` names a RushStudio feed
  (or `RUSTUDIO_UPDATE_URL` is set for testing).
- **Raw `.ROBLOSECURITY` cookie paste UI hidden** (`ALLOW_COOKIE_PASTE = false`)
  in the account panel and first-run wizard. Quick Login (approve a code on
  roblox.com) remains.
- Android permission `REQUEST_INSTALL_PACKAGES` removed (only the disabled
  updater used it).

### Unchanged on purpose
- The engine, renderer, physics, Luau runtime, file formats and all upstream
  editor features.
- Internal names: crate names (`rustudio-*`), the `rustudio` binary,
  `RUSTUDIO_*` environment variables, data folders, the `_RustudioComments`
  attribute key and Swift class names. See ARCHITECTURE.md for why.
