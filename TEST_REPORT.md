# Test report

Date: 2026-12-24 · RushStudio 0.11.2-rush.4 · Machine: Linux x86_64, 4 vCPU,
16 GB RAM, no GPU (Mesa llvmpipe/lavapipe under Xvfb), plus Google's Android
11 emulator without hardware acceleration.

Everything below ran, and the results are copied from the tools' output.
**Nothing here ran on a physical phone or tablet** (see "Not tested").

## 1. Automated tests

| Suite | Result |
|---|---|
| `cargo test -p rustudio --lib` (whole app crate, upstream and RushStudio) | ✅ **1033 passed**, 0 failed, 22 ignored (upstream's ignores) |
| of these, `rush::` (the RushStudio layer) | ✅ **61 passed**, 0 failed |
| `cargo test -p rustudio-core -p rustudio-addons -p rustudio-account` | ✅ core **400** (12 ignored), addons **34**, account **112** (23 ignored), 0 failed |
| whole-app tests in `tests/` (autosave, dragging, duplicating while dragging, menus, settings kept after a restart, fonts) | ✅ 12 passed, 0 failed (three of them need a display: use `xvfb-run`) |
| `rustudio-core/examples/bad_files.rs`: 2,250 deliberately damaged place files | ✅ no crash, no runaway memory |

## 2. Templates and behaviors, run in the engine

Each game was played by a script that moves the character around and checks
what the game does, with the final code.

| Template | Checked |
|---|---|
| Tower Obby | stage, coin, summit |
| Tycoon | claiming a plot, ore pays, all 5 purchases |
| Racing | sitting in a kart, one full lap (20.6 s) |
| Survival | tree prompt, sword, campfire sign, slimes come at night and bite |
| Parkour | reaching the helipad wins |
| Showcase | 6 tour points |
| Open World | relic, 5 places, the ground holds |
| Clicker | 120 clicks, buying power |
| Collect | bag fills, selling |
| Grow | eating grows the character |
| Classic Obby | checkpoint, lava, respawn, win |
| Coin Simulator | coins, upgrade |
| Baseplate | builds, opens, saves (nothing to play) |

All 16 behaviors ran in Play inside these games and in a test place for the
ready-made pieces (teleporter, speed and jump pads, spinner, mover, door,
button, spawn point, vanishing platform).

## 3. Speed, compared with the Dec 23 app (rush.3)

Measured the same way on the same machine. It draws with the processor, so a
phone's numbers will differ; the ratios are what matter.

| | rush.3 | rush.4 |
|---|---|---|
| Home, untouched: processor use (100% = one core) | 212% | 3% |
| Editor, untouched: processor use | 259% | 14% |
| Android emulator, Home and editor untouched | not measured | about 0% |
| A game, lighter graphics on | 70.8 ms a frame (14 fps) | 37.6 ms (27 fps) |
| A game at the same quality, script and physics work | 1 to 1.7 ms a frame | the same |
| New effects in the template games | | about 3% at quality 5, nothing at 1 |
| Memory | | the same; 150 MB on Home and 186 MB in the editor on the emulator |

"Automatic" switched to lighter graphics by itself in a deliberately slow run.

## 4. The running app

Used in phone-sized windows, portrait and landscape, dark and light, with the
mouse fed in as a finger (touch events, drags that scroll, long presses):

- every Pro panel: Properties, Scripts, Output, Toolbox (its sign-in page),
  Assets, Rigs, Plugins, Terrain, Animation, Clips, AI helper, Controller,
  Profiler, Behaviors; the colour, gradient and curve sheets; Explorer with
  its three-dot menu; "Every other option"; the long-press menu; Game
  Settings, Studio Settings, Plugin Management, Asset Configuration
- an animation: rig added, animation created, joints and a keyframe added,
  looped and played
- projects: rename, duplicate, delete and undo, checked on disk

## 5. Android

The x86_64 build of this version on the emulator:

| Check | Result |
|---|---|
| Installs over the Dec 23 version, and the game saved there is still there and opens | ✅ |
| Installing an older version over a newer one | refused by Android (`INSTALL_FAILED_VERSION_DOWNGRADE`) |
| Home, Settings, Support Rushverse; both links open | ✅ |
| Editor in landscape; the More sheet scrolls; panels open | ✅ |
| An AI key saved as plain text by an older version is sealed when first read, and still works | ✅ |
| The editor's 3D view on the emulator (OpenGL) | ❌ still purple, as in rush.3 (see KNOWN_LIMITATIONS.md) |

The final code, built with the same optimised settings as the app for phones,
then ran on the emulator once more: it updates in place, starts, opens the
saved game, and "Export a copy" saves through Android's own file screen (the
file in Downloads is byte for byte the project). The big play buttons of the
animation timeline were tested on Linux only.

The arm64 app file for phones: 41.7 MB, aligned, signed with the same key as
the Dec 23 app, version code 1102020 (Dec 23: 1102016), same permissions, no
keys, passwords or test switches inside. It needs a 64-bit phone with Android 9
or newer.

## 6. Security check

Source and the built app file were looked through by hand and with the RustSec
advisory list. What was fixed is in CHANGELOG.md, what is left in
KNOWN_LIMITATIONS.md. This is a check, not a proof that nothing is left.
Not checked: Roblox's own servers, the graphics driver on a phone, and an
outside penetration test.

## 7. Not tested

- **A real phone.** Touch feel, speed, heat, battery and the look of the
  blurred bars on a phone's own graphics chip. The arm64 app cannot run on
  this machine.
- **Play with Roblox's character, camera and joystick.** They are downloaded
  from Roblox on the first start, and this machine isn't allowed to reach
  Roblox. The game logic above ran with the engine's stand-in character.
- For the same reason: material textures, sky, avatars, the online templates
  and Toolbox, signing in and publishing.
- Drawing with Vulkan on Android (the emulator can't).
- iOS: not built (needs a Mac).

Checklist for a phone:

- [ ] Install over the Dec 23 app; the games are still there and open
- [ ] Wait for the download, press Play, walk and jump, Stop
- [ ] Settings, Graphics: Lighter graphics On, then Off, then Automatic
- [ ] Add, move, turn, resize and paint; two fingers, pinch, hold
- [ ] Pro mode: More, scroll, open each panel, portrait and landscape
- [ ] Back button: panel, sheet, Play, Home, background
- [ ] Leave the app and come back; let the screen go dark while editing
- [ ] Export a copy to Downloads and open it in Roblox Studio
- [ ] Sign in, close the app, open it again (still signed in), publish
- [ ] Large text and TalkBack
