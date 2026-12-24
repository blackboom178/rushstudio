# Test report

Date: 2026-12-24 · RushStudio 0.11.2-rush.5 · Machine: Linux x86_64, 4 vCPU,
16 GB RAM, no GPU (Mesa llvmpipe/lavapipe under Xvfb), plus Google's Android
11 emulator without hardware acceleration.

Everything below ran, and the results are copied from the tools' output.
**Nothing here ran on a physical phone or tablet** (see "Not tested").

## 1. Automated tests

| Suite | Result |
|---|---|
| `cargo test -p rustudio --lib` (whole app crate, upstream and RushStudio) | ✅ **1038 passed**, 0 failed, 22 ignored (upstream's ignores) |
| of these, `rush::` (the RushStudio layer) | ✅ **66 passed**, 0 failed |
| `cargo test -p rustudio-core -p rustudio-addons -p rustudio-account` | ✅ core **401** (12 ignored), addons **34**, account **112** (23 ignored), 0 failed |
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

All 23 behaviors ran in Play inside these games and in two test places for the
ready-made pieces (teleporter, speed and jump pads, spinner, mover, door,
button, spawn point, vanishing platform).

### A fighting game made only of pieces

One place holds the shop, music, health pack, three weapons, four kinds of
enemies, a boss and the waves pad, dropped in as they come from the Add sheet:

| Checked | Result |
|---|---|
| Every nest spawns its enemies; the model figure is gone in Play | ✅ |
| Enemies chase, hit, and pay coins when defeated | ✅ |
| Eight enemies round one player don't climb on each other | ✅ |
| Sword and blaster are handed over, and defeat enemies | ✅ |
| Two waves with a boss can be won; the win is counted | ✅ |
| Health pack heals; the shop takes 40 coins and gives the shield | ✅ |
| 20 enemies from the waves pad at once | no fewer frames than with none |

### Sound

What the engine played was logged and recorded to a file in all 15 runs: every
effect and track that a game asks for starts, and the recording is not silent.
All 18 stand-ins decode and are levelled the same. **Nobody has listened to
them yet, and nothing was tried on Roblox.**

### Updates and problem reports

Against the real service: a report typed in the app arrives word for word and
with nothing else; one that is too long, empty or not a report is refused; the
sixth within ten minutes is refused; nothing can be read from outside (404);
the same build shows "You have the newest version", a newer one shows the card
on Home; with no internet the app says so and keeps the words. The test
reports and the test version were deleted. `tools/rush/service/test.mjs` has 5
tests, all pass.

## 3. Speed (rush.4 compared with the Dec 23 app, rush.3)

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

The x86_64 build on the emulator (Android 11):

| Check | Result |
|---|---|
| The app with the permanent key installs over the Dec 24 app (test key); the saved game is byte for byte the same | ✅ |
| Afterwards, an app with the old test key | refused by Android (`INSTALL_FAILED_UPDATE_INCOMPATIBLE`) |
| The final app over that one | installs in place; `Racing.rbxl` still byte for byte the same; it opens and plays |
| Settings, "Updates and problems" | asked the real service and said "You have the newest version"; without internet it says it couldn't look |
| Report a problem | typed on the phone's keyboard, sent, and arrived word for word; the test report was deleted |
| A new Tower Obby in Play | runs; Android shows one open sound output with music going through it (not silent) |
| Crashes in the system log | none |
| The 3D picture | purple on this emulator, as in rush.4 (see KNOWN_LIMITATIONS.md) |

Injecting 29 letters in the same instant (`adb shell input text`) lost the last
12. Typing on the on-screen keyboard and words sent one at a time lost nothing.

The arm64 file for phones: 43,106,823 bytes, versionCode 1102021, needs Android 9
or newer, signed with the permanent key (signature scheme v3, with the old test
key in its history), the same six permissions as rush.4. No key, password or
test switch is inside. It has not been started on anything here.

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
- **Any sound on Roblox**, and by ear in the app (see 2).
- **Play with Roblox's character, camera and joystick.** They are downloaded
  from Roblox on the first start, and this machine isn't allowed to reach
  Roblox. The game logic above ran with the engine's stand-in character.
- For the same reason: material textures, sky, avatars, the online templates
  and Toolbox, signing in and publishing.
- Drawing with Vulkan on Android (the emulator can't).
- iOS: not built (needs a Mac).

Checklist for a phone:

- [ ] Install over the Dec 24 app; the games are still there and open
- [ ] Add, Fight: drop in Slimes and a Sword, press Play, fight; listen to the sounds and the music
- [ ] Settings, Updates and problems: send a report
- [ ] Wait for the download, press Play, walk and jump, Stop
- [ ] Settings, Graphics: Lighter graphics On, then Off, then Automatic
- [ ] Add, move, turn, resize and paint; two fingers, pinch, hold
- [ ] Pro mode: More, scroll, open each panel, portrait and landscape
- [ ] Back button: panel, sheet, Play, Home, background
- [ ] Leave the app and come back; let the screen go dark while editing
- [ ] Export a copy to Downloads and open it in Roblox Studio
- [ ] Sign in, close the app, open it again (still signed in), publish
- [ ] Large text and TalkBack
