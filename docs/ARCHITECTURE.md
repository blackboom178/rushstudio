# RushStudio architecture

RushStudio = **upstream Rustudio engine and editor** + **a RushStudio product
layer**. The product layer drives the editor through its public APIs and never
forks the engine. That keeps upstream merges cheap (see DEVELOPMENT.md).

```
┌──────────────────────────────────────────────────────────────────────┐
│  Platform shells                                                     │
│  tools/android (NativeActivity, Java)    tools/ios (Swift + XcodeGen)│
│  crates/rustudio-android (cdylib)        crates/rustudio-ios (static)│
└──────────────┬───────────────────────────────────────────────────────┘
               │ android_main / rustudio_ios_main → rustudio::run
┌──────────────▼───────────────────────────────────────────────────────┐
│  App crate  (src/)                                                    │
│  ┌──────────────── RushStudio layer (src/rush/) ──────────────────┐  │
│  │ tokens · motion · kit · mode · behaviors (+ui) · templates ·    │  │
│  │ worlds · library · settings · shell · onboarding · academy      │  │
│  └───────▲───────────────▲──────────────────▲──────────────────────┘  │
│          │ Editor methods │ start page hooks │ mobile HUD hooks        │
│  app.rs (Editor) · mobile_ui.rs · start_page/ · studio_actions.rs ·   │
│  explorer · properties · script_editor · plugin_host · assistant/mcp  │
└──────────────┬───────────────────────────────────────────────────────┘
               │
┌──────────────▼───────────────────────────────────────────────────────┐
│ rustudio-core: Document (DOM, undo, files), settings, branding,      │
│                mobile_layout                                         │
│ rustudio-engine: Luau runtime, API domains, GUI, theme tokens        │
│ rustudio-render (wgpu) · rustudio-physics · rustudio-player          │
│ rustudio-account (Roblox session, publish) · rustudio-net            │
│ rustudio-addons (themes incl. rushverse.rush-dark / rush-light)      │
└──────────────────────────────────────────────────────────────────────┘
```

## Where RushStudio hooks in

| Hook | File | What |
|---|---|---|
| Identity | `crates/rustudio-core/src/branding.rs` | Name, brand, tagline, app id, links, disclaimer, attribution, update feeds, `ALLOW_COOKIE_PASTE`. The only place to rebrand |
| Theme | `crates/rustudio-addons/builtins/rush-{dark,light}`, `rustudio_settings::DEFAULT_UI_THEME`, `src/addons/mod.rs` | RushStudio Dark is the default theme; tokens are mirrored in `src/rush/tokens.rs` and a test keeps them in sync |
| Editor state | `src/app.rs` (`Editor::rush: RushState`) | Mode, onboarding, Academy and Behaviors panel state |
| Orientation | `src/rush/orientation.rs`, called from `rush_overlays` | Landscape editor policy. Calls `android_ffi` / `ios_ffi::set_orientation` directly so the saved user choice stays Auto |
| Overlays | `src/app.rs` (`ed.rush_overlays(&ctx)` next to `about_ui`, all three UI paths) | Onboarding, Academy, tutorial coach, desktop Behaviors window |
| First run | `src/app.rs` (after `show_start_page`) | Opens onboarding on plain runs. On phones the upstream setup wizard no longer opens by itself (Settings → General) |
| Start page | `src/start_page/rush_home.rs` | Home, Projects, Templates, Learn and Settings with the bottom menu (a side rail when wide) |
| Editor controls | `src/rush/shell.rs`, called from `mobile_ui.rs` | Easy dock, Pro palette and panel bar, selection actions, Add / Paint / More sheets. A layout the user customised still uses upstream's HUD |
| Back button | `rush_back_key` in `src/rush/mod.rs` | Closes the nearest open thing first |
| Mobile HUD | `src/mobile_ui.rs` | `MobileDrawer::Behaviors`; the per-frame Easy/Pro presentation of the saved layout (`rush::mode::present`); the RUSHSTUDIO section in the menu |
| Layout schema | `crates/rustudio-core/src/mobile_layout.rs` | `MobileAction::DrawerBehaviors` |
| Menus (desktop) | `src/studio_ui.rs`, `src/studio_actions.rs` | Rush Academy, Rush Behaviors, Easy/Pro, replay introduction |
| Android identity | `tools/android/*` | `com.rushverse.rushstudio`, `RushStudioActivity`; JNI symbols renamed in `crates/rustudio-android/src/lib.rs` |
| iOS identity | `tools/ios/*` | Bundle id, product name, display name, UTI, icon |

## Key design decisions

1. **Easy/Pro is presentation only.** `mode::present()` filters a per-frame
   copy of the HUD layout. The saved layout and the document are never
   written. HUD customize mode always edits the real layout.
2. **Rush Behaviors are ordinary Scripts.** Settings live in the script's
   Attributes and are read at run time, so a settings change never
   regenerates code. A source hash (`RushSourceHash`) detects hand edits.
   Regenerating edited code needs explicit confirmation.
3. **Templates are built, not downloaded.** Each Rush template starts from
   upstream's offline Baseplate DOM and adds parts with behavior scripts. Unit
   tests round-trip every template through `.rbxl`.
4. **Internal names stay upstream** (`rustudio-*` crates, `RUSTUDIO_*` env
   vars, `rustudio` binary and data folders, Swift `Rustudio*` classes).
   Users don't see them. Renaming them would make every upstream merge
   conflict and would orphan saved data. Only user-visible strings and
   platform identifiers were rebranded.
5. **Upstream's updater is off**: a fork must not offer upstream builds.
   RushStudio has its own (`src/rush/update.rs`). It takes a file only from its
   own site, in parts, and gives it to Android only when the size and SHA-256
   are the announced ones and the package, version and signing key are right.
6. **A version can be required, but a mistake can't lock anyone out.** The lock
   shows only after the service answered in this run, never over an open game,
   and gives way ("Carry on for now") as soon as the update itself can't be had.
   The service refuses to require a version whose file isn't complete.
7. **No raw-cookie sign-in UI.** Quick Login (approve a code on roblox.com)
   is the only sign-in offered.

## Design layer

- `motion.rs`: springs by damping and response, always started from the value
  on screen, with velocity hand-off, momentum projection and rubber-banding.
  Reads Android's animation setting and stays still when motion is reduced.
- `kit.rs`: type scale with tracking and leading by size, translucent bars
  (a real blur of what is behind, solid when transparency is reduced), press
  feedback, buttons, switches, sliders, grouped lists and draggable sheets.
- `library.rs`: project files, backups and undo of a delete, separate from the
  screens so it can be tested without them.
- `worlds.rs` and `luau/`: the games behind the templates and the ready-made
  pieces. The pictures in `assets/rush/` are renders of these places.

## Data stored on device by the RushStudio layer

All in the existing settings file (`rustudio_settings`, atomic writes):
`rush_editor_mode`, `rush_onboarding_done`, `rush_academy` (completed step
indices per lesson).

## What goes over the network

- Roblox: its own content, assets, sign-in and publishing, as upstream does.
- `rushstudio-app.pages.dev` (`tools/rush/service`): is there a newer version,
  its file when someone taps Update, a problem report when someone sends one, the news on Home (`src/rush/news.rs`),
  and the daily user count for those who left it on. It says nothing about who or which phone.
- `rushstudio-mcp.pages.dev` (`tools/rush/mcp`): only while MCP is switched on,
  so that AI apps on other devices can reach the app.
