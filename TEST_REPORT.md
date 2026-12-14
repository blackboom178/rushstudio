# Test report

Date: 2026-12-14 · Commit: see `git log` (RushStudio commits on top of
"Upstream Rustudio 0.11.2 baseline") · Machine: Linux x86_64, 2 vCPU, 8 GB
RAM, no GPU (Mesa llvmpipe/lavapipe under Xvfb) · rustc 1.97.0.

Everything below actually ran. The results are copied from the tool
output. Nothing ran on a physical phone or tablet (see "Not tested").

## 1. Builds

| Build | Command | Result |
|---|---|---|
| Desktop (Linux) dev | `cargo build --bin rustudio` | ✅ Finished; binary starts and renders |
| Android arm64 APK | `tools/android/build-apk.sh --arm64 --profile release-android-fast` (SDK 35, build-tools 35.0.0, NDK r27c, JDK 21) | ✅ `target/android/rushstudio-0.11.2-arm64-v8a.apk` (rush.2), 39,615,615 bytes, SHA-256 `9d0a418d1c7463a83630f2c81079ec9285f9aa21d888664ed2bd8b39abd3138a`, `apksigner verify` OK (debug key) |
| iOS IPA | — | ⛔ Not attempted: needs macOS/Xcode or an iOS SDK (BUILD_IOS.md) |

APK checks (`aapt2 dump badging`, `apksigner`, `llvm-nm`):

- `package: name='com.rushverse.rushstudio' versionName='0.11.2'`, `targetSdkVersion:'35'`
- `application-label:'RushStudio'`, launchable activity
  `com.rushverse.rushstudio.RushStudioActivity`, native code `arm64-v8a`
- Permissions: INTERNET, ACCESS_NETWORK_STATE, VIBRATE, FOREGROUND_SERVICE,
  FOREGROUND_SERVICE_SPECIAL_USE, POST_NOTIFICATIONS (no
  REQUEST_INSTALL_PACKAGES)
- Signer: `CN=RushStudio Debug, O=Rushverse, C=IN` (debug keystore, not for release)
- `librustudio_android.so` exports `ANativeActivity_onCreate`,
  `android_main` and 10 `Java_com_rushverse_rushstudio_RushStudioActivity_native*`
  symbols. The set **matches exactly** the `native` methods declared in the Java
  sources (diffed).
- Launcher icons present at mdpi/hdpi/xhdpi/xxhdpi/xxxhdpi.

## 2. Automated tests

| Suite | Result |
|---|---|
| `cargo test -p rustudio --lib rush::` (RushStudio layer) | ✅ **25 passed**, 0 failed (rush.2, incl. 4 orientation tests) |
| `cargo test -p rustudio --lib` (whole app crate, upstream and RushStudio) | ✅ **1002 passed**, 0 failed, 22 ignored (upstream's ignores) |
| `cargo test -p rustudio-core -p rustudio-addons` | ✅ core **398 passed** (12 ignored); addons **34 passed** |

RushStudio tests (`src/rush/**`):

- behaviors: 16 unique behaviors; **every template compiles with the real
  Luau compiler** (mlua/Luau); attributes round-trip and sanitize
  (out-of-range numbers, wrong types, unknown choices); user edits are
  detected (line-ending-insensitive); the script builder carries source and
  markers; markers read back from `BinaryString` attributes (what `.rbxl`
  files return)
- templates: every template builds a place with a spawn; Obby and Simulator
  contain the expected behavior scripts; **all templates survive save →
  reopen through `.rbxl` with scripts and behavior settings intact**;
  template scripts are unmodified generations
- mode: Easy trims the dock and adds Behaviors second; Pro keeps everything
  and appends Behaviors; **switching never mutates the saved layout**;
  separators are cleaned up; Easy is the default
- tokens: theme file matches the tokens; WCAG AA for body and dim text on
  all surfaces; touch targets ≥ 48dp / 44pt
- academy: lesson coverage of the spec topics; the first-game lesson is fully
  auto-checked
- core `branding`: identity constants and the updater feed is `None`; addons
  `rush_themes_register_cleanly`

### Bugs found by testing and fixed

1. **Behavior settings lost after saving and reopening a project.** `rbx_types`
   decodes string attributes from files as `BinaryString`, and RushStudio only
   read `String`, so a reopened project "forgot" its behaviors. Fixed
   (`behaviors::attr_string`) with a regression test.
2. Upstream tests asserted the old window-title text ("- Rustudio").
   Updated to "RushStudio".

## 3. Running the templates in the engine (Play mode)

Each template was exported to `.rbxl` and played headlessly with
`rustudio <file> --play --luau server <probe>.luau@3`. The probe teleports
the character around and prints state. Output (abridged, verbatim values):

**Classic Obby**

```
RUSH_PROBE start coins 0                       ← Score Counter made the Coins stat
RUSH_PROBE timer started true                  ← Timer (start line)
RUSH_PROBE checkpoint 2 stage stat 2           ← Checkpoint
RUSH_PROBE coins after coin1 1                 ← Collectible Coin
RUSH_PROBE moving platform moved true          ← Moving Platform
RUSH_PROBE vanish t+1.5 cancollide=true  transp=0.0 health=100
RUSH_PROBE vanish t+2.0 cancollide=false transp=0.8 health=0   ← Disappearing Platform → fell into Lava (Damage Block, instant)
RUSH_PROBE respawned at t 21.1
RUSH_PROBE after respawn wait: health 100 root pos 0, 4, 0
RUSH_PROBE wins 1 checkpoint 0 health 100      ← Win Zone: +1 win, checkpoint reset, sent to start
RUSH_PROBE checkpoint 2
RUSH_PROBE respawned near stage2 true 0, 7, 52 ← died in lava → respawned on Stage 2
```

**Coin Simulator**

```
RUSH_PROBE coins at start 0
RUSH_PROBE coins after 12 pickups 12
RUSH_PROBE after multiplier upgrade: coins 2 multiplier attr 2   ← Upgrade Pad (cost 10)
RUSH_PROBE walkspeed 16 -> 16 coins 2                            ← speed pad (cost 25) correctly refused
```

Runtime-verified behaviors: Score Counter, Timer, Checkpoint (including
respawn), Collectible Coin, Moving Platform, Disappearing Platform, Damage
Block, Win Zone and Upgrade Pad (multiplier).
**Compile-verified only (not yet exercised in Play):** Teleporter, Speed
Boost, Jump Boost, Rotating Object, Door, Button, Spawn Point.

## 4. Screens (Linux, software rendering, 430×900 "phone" window)

- Home: brand header, four action tiles, Easy/Pro switch, template cards
  with mechanics chips (`docs/images/rush-home.png`)
- First-run introduction (`docs/images/rush-intro.png`)
- Editor in Easy Mode: dock = Explorer, **Behaviors**, Props, Toolbox,
  Scripts, Assets, AI (Terrain, Output, Plugins, Rigs and Profiler hidden),
  with the Rush Behaviors panel open (`docs/images/rush-editor-easy.png`)
- Obby in Play: leaderboard with Stage and Coins, lava, platforms
  (`docs/images/rush-obby-play.png`)

A scripted `--click` in the touch UI did not select a part, so there is no
screenshot of the panel with a part selected. The panel's part logic is
exercised through the same document APIs as the tests.

## 4b. Landscape (900×420 phone-landscape window)

Home (brand and mode on one row, three template cards visible), introduction
(scrolls within the screen), editor with the Behaviors panel as a right-hand
sheet, and Academy were captured and checked. The landscape-editor policy is
unit-tested (`rush::orientation`: editor landscape, home free, fixed user
choice wins, turning it off restores the user choice, no repeated native
calls). The actual rotation needs a device; it's on the checklist below.

## 5. Not tested (needs hardware or tools not available here)

Run this checklist on at least one budget Android phone, one recent Android
phone, an Android tablet, an iPhone and an iPad:

- [ ] Install and launch; first-run setup wizard, then the RushStudio introduction
- [ ] Create from each template; insert, move, rotate and scale a part
- [ ] Add each of the 16 behaviors from the panel; edit settings; Pro → Code;
      edit the code, then confirm "Update code" asks before replacing
- [ ] Easy ↔ Pro switching; HUD Customize still edits the full layout
- [ ] Undo/redo after behavior add, settings save and remove
- [ ] Play/Stop on device; touch joystick; the 7 behaviors that are not yet runtime-verified
- [ ] Save, close, reopen (behaviors still listed); Android SAF save/open; iOS Files
- [ ] With auto-rotate **off**: open a place, and the editor turns landscape; go Home, and it returns to the phone's orientation. Menu → Display → Portrait keeps it portrait; Menu → RushStudio → Landscape Editor off restores free rotation
- [ ] Rotate the device mid-edit; background and resume; low-memory kill and recovery
- [ ] Soft keyboard in the Text fields of behavior settings
- [ ] Browser sign-in (Quick Login) and publish
- [ ] Frame rate and thermals on a budget device (Low / Balanced graphics)
- [ ] TalkBack / VoiceOver basics; large font settings
