# Test report

Date: 2026-12-23 · RushStudio 0.11.2-rush.3 · Machine: Linux x86_64, 4 vCPU,
16 GB RAM, no GPU (Mesa llvmpipe/lavapipe under Xvfb).

Everything below ran, and the results are copied from the tools' output.
Nothing has run on a physical phone or tablet (see "Not tested").

## 1. Automated tests

| Suite | Result |
|---|---|
| `cargo test -p rustudio --lib` (whole app crate, upstream and RushStudio) | ✅ **1032 passed**, 0 failed, 22 ignored (upstream's ignores) |
| of these, `rush::` (the RushStudio layer) | ✅ **60 passed**, 0 failed |
| `cargo test -p rustudio-core -p rustudio-addons` | ✅ core **398 passed** (12 ignored); addons **34 passed** |

New in this version: springs (settling, momentum projection, rubber-banding),
the project library (names, rename, duplicate, backups, delete and restore),
the 13 templates (each builds, has a spawn, scripts compile as Luau, survives
save and reopen), the 20 ready-made pieces, the editor shell (every icon and
picture exists, every panel can be reached in Pro, plain words in Easy).

## 2. Templates and behaviors, run in the engine

Each template was played by a script that moves the character around and
checks what the game does.

| Template | Checked |
|---|---|
| Tower Obby | stage, coin, summit |
| Tycoon | claiming a plot, ore pays, all 5 purchases |
| Racing | sitting in a kart, driving, one full lap (22.5 s) |
| Survival | tree prompt, sword, campfire sign, slimes come at night and bite |
| Parkour | reaching the helipad wins |
| Showcase | 6 tour points |
| Open World | relic, 5 places, the ground holds |
| Clicker | 120 clicks, buying power |
| Collect | bag fills, selling, bigger backpack |
| Grow | eating grows the character |
| Classic Obby | checkpoint, lava, respawn, win |
| Coin Simulator | coins, upgrade |

All 16 behaviors ran in Play: the nine from the last report, and now also
Teleporter, Speed Boost, Jump Boost, Rotating Object, Door, Button and Spawn
Point.

## 3. The running app

Used with a mouse and keyboard in phone-sized windows (430×900, 360×740 and
900×420), from a first start with an empty home folder:

- welcome pages, choosing Classic Obby, the project being created and saved
- back to Home: the project's own picture, Continue
- rename, duplicate, delete, the Undo message, Recently deleted
- selecting a platform, painting it, adding a coin, its behavior, Save,
  Earlier versions
- dark and light themes, Easy and Pro mode, portrait and landscape
- the wait screen before the first Play, with the download refused

## 4. Android

@ANDROID@

## 5. Not tested

- **A real phone.** Touch feel, speed, heat, battery and the look of the
  blurred bars on a phone's own graphics chip.
- **Play with Roblox's character, camera and joystick.** They are downloaded
  from Roblox on the first start, and this machine isn't allowed to reach
  Roblox. The game logic above ran with the engine's stand-in character.
- For the same reason: material textures, sky, avatars, the online templates,
  signing in and publishing.
- iOS: not built (needs a Mac).

Checklist for a phone:

- [ ] Install, first start, welcome pages, make a game from each template
- [ ] Wait for the download, press Play, walk and jump, Stop
- [ ] Add, move, turn, resize and paint; two fingers, pinch, hold
- [ ] Back button: panel, sheet, Play, Home, background
- [ ] Turn the phone while editing; leave the app and come back
- [ ] Export a copy to Downloads and open it in Roblox Studio
- [ ] Sign in and publish
- [ ] Large text and TalkBack
