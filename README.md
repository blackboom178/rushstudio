<p align="center">
  <img src="assets/icons/rushstudio-256.png" width="112" alt="RushStudio icon">
</p>

<h1 align="center">RushStudio</h1>
<p align="center"><b>by Rushverse</b> · <i>Create Without Limits.</i></p>

RushStudio is a mobile-first game editor for building **Roblox-compatible**
games on Android phones and tablets, iPhone and iPad. Open, build, script, test
and save `.rbxl` / `.rbxlx` places from a touchscreen, with no desktop computer
needed for everyday editing.

RushStudio is built on the open-source **[Rustudio](https://github.com/rustudio-org/rustudio)**
editor (v0.11.2, GPL-3.0). It uses Rustudio's native Rust engine with a
real Luau VM, wgpu renderer and physics, and adds a RushStudio product layer
on top of it. See [What RushStudio adds](#what-rushstudio-adds).

> **Unofficial.** RushStudio is an independent app by Rushverse. It is not
> made, endorsed or supported by Roblox Corporation. "Roblox" and "Roblox
> Studio" are trademarks of Roblox Corporation.

<p align="center">
  <img src="docs/images/rush-home.png" width="230" alt="RushStudio home">
  <img src="docs/images/rush-editor-easy.png" width="230" alt="Editor in Easy Mode with Rush Behaviors">
  <img src="docs/images/rush-obby-play.png" width="330" alt="Classic Obby template in Play">
</p>

## What RushStudio adds

| Area | What you get | Where |
|---|---|---|
| Brand | RushStudio name, provisional Rushverse icon set, About screen with attribution and disclaimer, `com.rushverse.rushstudio` app id | `crates/rustudio-core/src/branding.rs`, `assets/icons/rushstudio*` |
| Design system | RushStudio Dark (default) and Light themes from centralized tokens (spacing, radii, type scale, 48dp touch targets) with contrast tests | `src/rush/tokens.rs`, `crates/rustudio-addons/builtins/rush-*` |
| Home | New home: create, open, import and continue actions; offline template cards; Easy/Pro switch; Academy and YouTube links | `src/rush/home.rs` |
| Templates | **Empty Baseplate, Classic Obby, Coin Simulator.** Real places with parts and working scripts, built offline | `src/rush/templates.rs` |
| Rush Behaviors | 27 no-code gameplay blocks (Save Progress, Talking Character, Pet, Open a Screen, Enemy, Enemy Waves, Weapon, Health Pack, Shop Item, Music, Sound Effect, Damage Block, Checkpoint, Teleporter, Moving / Disappearing Platform, Speed / Jump Boost, Collectible Coin, Rotating Object, Door, Button, Timer, Spawn Point, Score Counter, Win Zone, Upgrade Pad). Each one generates a readable Luau Script with its settings stored as Attributes. RushStudio won't overwrite edited code without asking | `src/rush/behaviors.rs`, `src/rush/behaviors_ui.rs` |
| Screen maker | Menus, shops, health bars, counters and buttons by dragging, for every screen size, no code | `src/rush/screens.rs`, `src/rush/luau/screens_*.luau` |
| Ready-made scripts | 24 scripts to search, read and insert, in Pro mode | `src/rush/script_library.rs`, `src/rush/scripts/` |
| Game check | Finds what is broken before publishing, in plain words | `src/rush/check.rs` |
| Easy / Pro Mode | Easy hides advanced panels and puts Behaviors up front. Pro shows everything. Switching never touches your project or saved layout | `src/rush/mode.rs` |
| Onboarding | Four skippable cards, shown once; ends with a one-tap starter game | `src/rush/onboarding.rs` |
| Rush Academy | 9 lessons. The "first game" lesson ticks its steps from live editor state, and a coach card follows you in the editor | `src/rush/academy.rs` |
| Privacy & safety | No self-installer: a newer version is only announced, and problem reports send only the text on the screen, the daily user count says nothing about who or which phone and has a switch, raw-cookie sign-in hidden, `REQUEST_INSTALL_PACKAGES` permission removed | `src/update.rs`, `src/account_ui.rs`, `tools/android/AndroidManifest.xml` |

Everything upstream Rustudio does still works: Explorer, Properties, the
script editor with autocomplete, terrain, animation, plugins, the AI
Assistant / MCP server, Play with server and client, Team Create and the
profiler. See [docs/UPSTREAM-README.md](docs/UPSTREAM-README.md) and
[FEATURE_MATRIX.md](FEATURE_MATRIX.md).

## Build

You need Rust 1.95+ (tested with 1.97).

```sh
cargo build --release                      # desktop editor (Linux / Windows / macOS)
./target/release/rustudio                  # binary name kept from upstream; see ARCHITECTURE.md
cargo test -p rustudio --lib rush::        # RushStudio's own tests
```

- **Android:** [BUILD_ANDROID.md](BUILD_ANDROID.md)
- **iOS / iPadOS:** [BUILD_IOS.md](BUILD_IOS.md)
- **Developing:** [DEVELOPMENT.md](DEVELOPMENT.md), [ARCHITECTURE.md](ARCHITECTURE.md)

## Status

Read [TEST_REPORT.md](TEST_REPORT.md) and
[KNOWN_LIMITATIONS.md](KNOWN_LIMITATIONS.md) before you ship. In short: the
desktop build, all unit tests (1,002 app + 398 core + 34 addons) and an
arm64 Android APK are verified, and the Obby and Simulator templates were played
in the engine. Nothing has run on a physical device yet, and no iOS IPA has been
built (that needs macOS/Xcode).

## Links

- Rushverse on YouTube: <https://www.youtube.com/channel/UC2CHfG5si-u3ONFhpgBTq6A>
- Upstream project: <https://github.com/rustudio-org/rustudio>

## License

RushStudio is a modified version of Rustudio and is licensed under the
[GNU General Public License v3.0](LICENSE) (`GPL-3.0-only`), like upstream.
Every distributed binary must come with, or offer, its complete corresponding
source. See [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) and
[CHANGELOG.md](CHANGELOG.md) for the list of modifications. Vendored crates
in `vendor/` keep their own licenses.
