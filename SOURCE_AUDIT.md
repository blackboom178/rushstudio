# Source audit: Rustudio 0.11.2 → RushStudio

Audit of the supplied archive `rustudio-0_11_2.zip` (upstream
<https://github.com/rustudio-org/rustudio>, version 0.11.2), done on
2026-12-14 before changing anything. Every finding below comes from reading
the source tree.

## Size and shape

- About **825,000 lines of Rust**: the `rustudio` app crate is 325k lines in
  `src/`, the 12 workspace crates hold the rest, and `vendor/` holds patched
  third-party crates.
- Cargo workspace with `resolver = "2"`, edition 2021, `GPL-3.0-only`.
  `Cargo.lock` pins 663 packages. Rust 1.95+ is required (verified with 1.97.0).
- Custom profiles: `release-android` (thin LTO, 1 codegen unit, stripped),
  `release-web`, `web-fast` and `profiling`.

## Workspace crates

| Crate | Role |
|---|---|
| `.` (`rustudio`) | The editor app: `app::Editor`, panels, viewport, mobile UI, start page, script editor, plugin host, toolbox, assistant/MCP, self-test harness. Binary entry `src/main.rs` → `lib::run` |
| `rustudio-core` | Document (`doc.rs`: DOM, undo/redo, journal, file I/O), math, assets, settings (`rustudio_settings.rs`), mobile layout schema (`mobile_layout.rs`), Android/iOS FFI |
| `rustudio-engine` | Luau runtime (real Luau VM through `mlua`), Roblox API domains, replication, GUI, audio, rigs, **UI theme tokens** (`theme.rs`) |
| `rustudio-render` | wgpu renderer: scene, lighting, materials, terrain |
| `rustudio-physics` | Rapier3D-based solver following Studio's mechanics |
| `rustudio-player` | Play/Run/Stop, characters, device simulator view, touch controls in Play |
| `rustudio-account` | Roblox session (cookie in the OS keyring), downloads, publishing, Team Create endpoints |
| `rustudio-net` | Team Create / network play protocol |
| `rustudio-addons` | Built-in and user addons: UI themes, script themes, icon packs, keymaps, snippets |
| `rustudio-profiler-ui` | MicroProfiler window |
| `rustudio-android` | `cdylib` NativeActivity entry point (`android_main`) plus JNI callbacks |
| `rustudio-ios` | `staticlib` entry point linked by an XcodeGen project |
| `rustudio-web` | WASM entry (WebGPU/WebGL2) |

## UI architecture

- **Framework:** egui 0.36 / eframe with the wgpu backend. Immediate mode, no
  retained widget tree, no WebView. `egui_dock` handles desktop docking.
- **Theme:** `rustudio_engine::theme` stores palette tokens in lock-free
  atomics. Built-in theme *addons* (TOML in
  `crates/rustudio-addons/builtins/*`) feed it. Changing the theme is
  data-only, which is where RushStudio's palette plugs in.
- **Two front ends in one binary:** the desktop "Studio" UI (ribbon, menus,
  docked panels) and an opt-in **Mobile UI** (`src/mobile_ui.rs`, 13.8k
  lines). The Mobile UI is a floating HUD driven by `MobileLayoutConfig`
  (`rustudio-core/src/mobile_layout.rs`) with per-orientation placements,
  a HUD customizer, drawers (Explorer, Properties, Scripts…), long-press
  context popovers, haptics, a dynamic fly joystick and box select. It is on
  by default on Android/iOS phones (`rustudio_settings::default_mobile_ui`).
- **Start page:** `src/start_page.rs` (desktop) and `src/start_page/mobile.rs`
  (phones, narrow screens and tablets). Templates come from Roblox's
  `v1/gametemplates` when online. Baseplate, Classic Baseplate and Flat
  Terrain are built offline from `start_page/builtin.rs`.
- **First-run wizard:** `src/setup_screen.rs` (theme, layout, sign-in).
  It runs on mobile only.

## Mobile shells

- **Android:** `tools/android/build-apk.sh` builds without Gradle (SDK 35,
  NDK 27, JDK 17): `cargo build -p rustudio-android`, then `javac` → `d8` →
  `aapt2` → `zipalign` → `apksigner`. The Java host is a `NativeActivity`
  subclass (2.6k lines) handling insets, IME bridge, SAF file I/O, haptics,
  pointer capture, clipboard, the in-app APK updater and a keep-alive
  foreground service. JNI callbacks are named after the Java class
  (`Java_<pkg>_<Class>_native*`). The Rust side gets the class via
  `GetObjectClass`, so it hard-codes no class names.
- **iOS:** `tools/ios/bundle.sh` (macOS + Xcode + XcodeGen) or
  `bundle-linux.sh` / `package-linux.py` (unsigned IPA from Linux with an iOS
  SDK). The Swift `IosBridge` hosts the Rust static lib, safe areas,
  keyboard, haptics, Files/Share Sheet import and background keepalive.
  Deployment target is iOS 15 in `project.yml` and 16+ in the README.

## Engine capabilities relevant to RushStudio

- Real Luau VM with most of the API games use (`docs/ENGINE-GAPS.md` lists
  what's missing). Confirmed present: `Instance:GetAttribute/SetAttribute`,
  `BasePart.Touched`, `Humanoid`, `ClickDetector`, `leaderstats`,
  `task.*` and `RunService.Heartbeat`, which are the APIs Rush Behaviors use.
- Edit-time API: `Document::insert(parent, InstanceBuilder)` and
  `Document::set_props(label, edits, merge_key)` each record one undo step.
  `Document::remove` keeps refs in a limbo DOM for undo.
- File formats: `.rbxl`/`.rbxlx` places, `.rbxm`/`.rbxmx` models
  (rbx-dom), FBX/OBJ import, Rojo-style project folders.
- Auto-recovery (`src/autosave.rs`), settings saved with atomic
  write-and-rename (`rustudio_settings::flush`).
- Self-test and screenshot harness (`--screenshot`, `--self-test`,
  `--play --shots`, `--luau`), which this work uses for verification.

## Authentication and publishing (as found)

- **Cookie-only session** (`docs/AUTH.md`): a `.ROBLOSECURITY` cookie held in
  the OS keyring, obtained either from Roblox's **Quick Login** (the user
  approves a 6-digit code on roblox.com) or by **pasting the raw cookie**.
  Upstream removed OAuth on 2026-11-01.
- Publishing and saving to Roblox use that session against Roblox web APIs.
- **RushStudio change:** the raw-cookie paste UI is turned off
  (`branding::ALLOW_COOKIE_PASTE = false`), per the "never collect raw
  session cookies" rule. Quick Login stays. Moving to registered Open Cloud
  OAuth is listed in `KNOWN_LIMITATIONS.md`.

## AI Assistant and MCP

- `src/assistant/` covers the Roblox Studio Assistant and BYOK providers.
  Nothing works without user configuration.
- `src/mcp/`: an MCP server (`rustudio mcp`, local HTTP with token auth, or
  stdio). It is off unless the user starts it. Left unchanged.

## Network behaviour found

- **Self-updater** (`src/update.rs`) polls upstream's GitHub releases and
  `web.rustudio.org/android/latest.json` and can install APKs
  (`REQUEST_INSTALL_PACKAGES`). For a fork this would offer to "update" the app
  into upstream Rustudio. **Disabled in RushStudio** until Rushverse runs its
  own feed (`branding::UPDATE_FEED`).
- **Studio content:** on first launch the app downloads Roblox Studio's
  built-in content (default characters, player scripts, fonts, textures;
  about 60 MB) from Roblox's CDN onto the device. Nothing from Roblox Studio
  is in the repository (`CREDITS.md`).

## Licensing

- `LICENSE` is GPL-3.0. Upstream README requires forks to keep GPL-3.0,
  keep the notices and state their changes. Vendored crates keep their own
  licences. Fonts and icons: Tabler Icons (MIT), font notices in
  `rustudio_engine::fallback::FONT_NOTICES`.

## Baseline build

- Linux x86_64, rustc 1.97.0, 2 CPU cores, no GPU (Mesa lavapipe/llvmpipe
  under Xvfb for screenshots). It needed `libasound2-dev` and `libudev-dev`.
- `cargo build --bin rustudio` (dev profile) succeeds. The first build took
  about 30 minutes on this machine; an incremental rebuild of the app crate takes 5–7 minutes. Upstream emits warnings (unused imports
  and variables) that this work does not touch.
- Not possible here: Android (no SDK/NDK; `dl.google.com` is outside this
  environment's network allowlist) and iOS (needs macOS/Xcode or an iOS SDK).

## Existing limitations noted

- Engine API gaps are measured in `docs/ENGINE-GAPS.md`.
- iOS signing is ad-hoc (sideload only) and has no JIT.
- Windows has no video playback.
- Cookie-based authentication (see above).
- The README's iOS minimum (16) and `project.yml` (15.0) disagree.
