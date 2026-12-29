# Test report

Date: 2026-12-28 · RushStudio 0.11.2-rush.12 · Machine: Linux x86_64, 4 vCPU,
16 GB RAM, no GPU (Mesa llvmpipe/lavapipe under Xvfb), plus Google's Android
11 and 14 emulators without hardware acceleration.

Everything below ran, and the results are copied from the tools' output.
**Nothing here ran on a physical phone or tablet** (see "Not tested").

rush.12 rebuilds the worlds of the templates, adds three big ones, animations,
notifications, sharing by link, and what AI apps need for big games. The automated
tests and the game runs ran on it. Sections that say an earlier version were not
repeated.

## 1. Automated tests

| Suite | Result |
|---|---|
| `cargo test -p rustudio --lib` (whole app crate, upstream and RushStudio) | ✅ **1107 passed**, 0 failed, 23 ignored |
| `rustudio-engine`, `rustudio-player`, `rustudio-render` | ✅ **956**, **330** and **283** passed, 0 failed (7, 0 and 8 ignored) |
| `rustudio-core`, `rustudio-account` | ✅ **403** and **113** passed, 0 failed (12 and 23 ignored) |
| the service: `tools/rush/service/*.test.mjs` | ✅ 23 passed |
| whole-app tests in `tests/`, last run on rush.7 (autosave, dragging, duplicating while dragging, menus, settings kept after a restart, fonts) | ✅ 12 passed, 0 failed (three of them need a display: use `xvfb-run`) |
| `rustudio-core/examples/bad_files.rs`: 2,250 deliberately damaged place files | ✅ no crash, no runaway memory |

## 2. Templates and behaviors, run in the engine

Each game was played by a script that moves the character around and checks
what the game does, in the new worlds of rush.12. A few checks that watch the clock
failed while the machine was busy and passed when run alone.

| Template | Checked |
|---|---|
| Tower Obby | stage, coin, summit |
| Tycoon | claiming a plot, ore pays, all 5 purchases |
| Racing | sitting in a kart, one full lap (30 s) |
| Survival | tree prompt, sword, campfire sign, slimes come at night and bite |
| Parkour | reaching the helipad wins |
| Showcase | 6 tour points |
| Open World | relic, 5 places, the ground holds |
| Clicker | 120 clicks, buying power |
| Collect | bag fills, selling |
| Grow | eating grows the character |
| Classic Obby | checkpoint, lava, respawn, win |
| Coin Simulator | coins, upgrade |
| Tower Defense | placing, upgrading and selling, waves, a tower shoots, the base loses health |
| The Manor | the three keys, a wardrobe hides you, the gate opens |
| Battle Arena | lobby, a round starts and ends, health pack, jump pad |
| Baseplate | builds, opens, saves (nothing to play) |

All 31 behaviors ran in Play inside these games and in the test places for the
ready-made pieces (teleporter, speed and jump pads, spinner, mover, door,
button, spawn point, vanishing platform).

Wave, Dance, Sit and Attack played on 16 characters: both kinds of players' bodies and
the ready-made ones, all the time, near a player and on a tap.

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

### Rounds and Robux pieces (new in rush.10)

| Checked | Result |
|---|---|
| Rounds: lobby, countdown, sent to a start, timer, back to the lobby, next round | ✅ |
| Who falls is out; nobody left means nobody wins; the reward is paid once | ✅ |
| All four ways to win, with one player | ✅ |
| Rounds with several players | not tried: Play has one |
| All six Robux pieces, pressed in Play: speed, double coins, 500 coins, next stage, tip, VIP door on that player's screen only | ✅ |
| The speed pass still works after respawning; the last stage and a second purchase say so | ✅ |
| Receipts against a stand-in for Roblox: sent twice, sent while a save fails, progress that couldn't load, a player who left, someone else's product | ✅ each purchase given exactly once, or kept for later |
| Without a number nothing is given away in a published game | ✅ |
| **A real pass or product on Roblox** | ❌ not tried |

### Sound

What the engine played was logged and recorded to a file in all 15 runs: every
effect and track that a game asks for starts, and the recording is not silent.
All 18 stand-ins decode and are levelled the same. **Nobody has listened to
them yet, and nothing was tried on Roblox.**

### Updates and problem reports

Against the real service: a report typed in the app arrives word for word and
with nothing else; one that is too long, empty or not a report is refused; the
sixth within ten minutes is refused; no report can be read from outside;
the same build shows "You have the newest version", a newer one shows the card
on Home; with no internet the app says so and keeps the words. The test
reports and the test version were deleted.

### Copies outside the app (new in rush.10)

On Google's Android 14 and 11 emulators, with games named in Hindi and with an
emoji:

| Checked | Android 14 | Android 11 |
|---|---|---|
| Updating copies every game to Documents/RushStudio by itself | ✅ | ✅ |
| After an uninstall the copies are there, byte for byte | ✅ | ✅ |
| A fresh install offers to bring them back, opens the right folder, and all games return unchanged with their dates | ✅ | ✅ |
| Renaming renames the copy; deleting keeps it until the game is gone for good | ✅ | not repeated |
| A full phone says so, leaves no half file, and catches up when there is space | ✅ | not repeated |

Android 9 asks for permission first. That path was not run on an Android 9 device
or emulator.

News showed on both emulators, picture included, from a local copy of the service.

### Updates inside the app (new in rush.9)

Two test builds, 25 and 26, with the real signing key and a copy of the service
on the test computer. The checks were made with taps on Android 14 and 11:

| Case | Result |
|---|---|
| Download and install, Android 14 | ✅ Android asked once to allow RushStudio, then installed without another question; a notice says it is updated |
| The same, Android 11 | ✅ Android asks to allow (and closes the app, which Android 11 does), then for one tap on Install |
| Saved games after both | ✅ byte for byte the same |
| The connection breaks in the middle of a part | ✅ that part is fetched again and it goes on |
| The service answers 503 | ✅ "The download isn't answering", after four tries |
| One changed byte | ✅ "The file came in damaged", the file is deleted |
| An older RushStudio offered as a newer one | ✅ refused, nothing installed |
| The right app signed with another key | ✅ refused, nothing installed |
| 111 MB free | ✅ stops before the download is used and says how much it needs |
| Stop, later Update | ✅ goes on from what is there |
| "No" or Back at Android's question | ✅ "Not installed yet", with an Install button |
| A required version | ✅ only "Time to update" is shown; a copy of a game saved from there is byte for byte the same |
| A required version, phone without internet | ✅ the app opens as always |
| A required version, but the download fails | ✅ "Carry on for now" opens the app (desktop build) |

On the real address: a random 9.5 MB file went up in parts and came back the
same, could not be read without the private page, and was deleted. The service's
own tests: 15 passed.

### Saved progress, characters, screens, scripts and the game check (new in rush.7)

Played in RushStudio's own engine, with taps and keys on the screen where a
player would tap. **None of it was tried on Roblox.**

| Check | Result |
|---|---|
| A village: talk, pick answers, take a quest, collect 10 coins, get the reward, the quest closes | ✅ |
| Adopt a dog, it follows and keeps up; swap it for a dragon; only one pet at a time; too few coins buys nothing | ✅ |
| Leave and come back: coins, the finished quest, a bought speed upgrade, the weapon, the pet and the checkpoint are back | ✅ |
| A data store that fails, is locked by another server or holds damaged numbers: the old progress is never written over | ✅ tested with a stand-in store |
| Two unpublished games on one phone keep separate progress; renaming, deleting and bringing back a game takes it along; "Start over in Play" clears it | ✅ |
| While building, a new menu doesn't cover the world (it did on the emulator; fixed) | ✅ |
| Screens: the main menu holds players until Play; the health bar and coin counter follow; the Shop button and a pad open the shop; buying takes the coins on the server; made-up requests do nothing; Close closes; chat and item bar step aside | ✅ |
| The screen maker: pick, drag with snapping, resize, edit, undo, four device previews, portrait and landscape | ✅ |
| All 24 ready-made scripts together in one game, each checked for what it says it does; Sprint and Dash also with their phone buttons | ✅ |
| The game check: every template is clean; a game with a script mistake, a missing target, no spawn point, loose parts and a script in the wrong place lists each one, and the one-tap fixes fix them and can be undone | ✅ |
| 9,000 parts are checked in under 1.5 seconds on this machine | ✅ |

### MCP (new service in rush.8)

Off until switched on. The service in `tools/rush/mcp` runs at
`rushstudio-mcp.pages.dev`.

| Check | Result |
|---|---|
| `tools/rush/mcp/test.mjs`, 13 tests, on a local copy and on the real address: sign-in and approval with the official MCP client, wrong and missing keys, limits, a phone that goes away and comes back, slow answers | ✅ |
| The finished app on the emulator, through the real address: an MCP client asks to connect, the app shows who asks, a tap on Approve lets it in | ✅ |
| It lists 52 tools, none with the old name; it read the game tree, added a part, ran Luau (a slow one too) and took a screenshot | ✅ |
| Guessing keys: refused after 21 tries from one sender in a minute | ✅ |

Not tried: the Claude app itself, or any AI app other than the test client.

### Big games and AI apps (new in rush.12)

| Check | Result |
|---|---|
| Play in a made-up city of 18,252 objects (a map with HD Admin's size of scripts), from the press to scripts running | rush.11: 1.69 and 1.55 s; rush.12: 0.59 and 0.52 s |
| of that, making the player's copy, which grew with the square of the map | 1.30 and 1.15 s; now 0.09 s |
| Play asked for over MCP while the window isn't drawn | ✅ starts and runs scripts |
| A script that outlives its call: `check_progress` gives its output and what it returned | ✅ |
| `publish`: nothing is sent before Publish is pressed, even with every other question off; Not now, another game opened, a new and an existing experience | ✅ against a made-up Roblox |
| Taps and menu actions from an AI app can't publish | ✅ |
| A model that finishes downloading goes in where it was asked for; if that place is gone, nowhere | ✅ with a model from this machine, not from Roblox |
| `screenshot` in the background answers at once | ✅ |
| Why Play stopped: you, an AI app, a crash of the game's own thread, another project | ✅ |
| The app killed during Play: the next start says so | ✅ on this machine, where nothing says why |

Not tried: a real publish and a real download (Roblox can't be reached from here), what
Android says after a memory kill, and how long the city takes on a phone.

### Sharing a game by link and notifications (new in rush.12)

| Check | Result |
|---|---|
| A game goes to a local copy of the service and comes back the same, two games | ✅ |
| Scripts that load other code, or hide it, start switched off; pass numbers are gone; HTTP is off | ✅ |
| The service: limits, taking a link back, reports, the owner's look, links that end | ✅ `tools/rush/service/games.test.mjs`, 8 tests |

Not tried: opening a link from another app on a phone, and a notification arriving.

### User count and the private page (rush.6)

| Check | Result |
|---|---|
| Nothing is sent before the person has read what is counted and answered | ✅ desktop build against a local copy of the service |
| OK: one count, marked as new. A second start on the same day: nothing. The next day: one count, not new | ✅ |
| "Don't count me", or the switch in Settings: nothing is ever sent | ✅ |
| No internet: no message, no wait; the same count is sent on the next start and counted once | ✅ |
| The finished app on the emulator, updated from dec24b: asks on Home, one count arrives at the real service, no second one after a restart | ✅ |
| The service: a repeated count counts once, junk is refused, one sender and one day have a limit, a used link opens nothing, other browsers see only "This page is private" | ✅ `tools/rush/service/test.mjs`, 8 tests, and by hand on the real one |
| dec24b phones: `/version` and `/problem` answer as before | ✅ |
| The numbers page with 30 days of made-up numbers, dark and light | ✅ looked at; the made-up numbers never went into the real database except for one check, and were deleted |

Not checked: how close the count is with many real phones, and the limit per
sender against real phone networks (it is tested, but not from many places).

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

rush.7, same way: the editor untouched uses as much as rush.5 (22% and 23% on this
busy machine, and the same memory), the screen maker 3%.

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

### Everything fits the phone

`src/rush/fit_tests.rs` opens all 65 windows and warnings, and every screen, sheet
and panel, on six sizes: 360x780, 320x568, 412x892, 780x360 (sideways), 800x1200,
and 277x600, which is what a phone has left with very large text. It fails when
anything lies outside the screen, words are cut off, or words are drawn over
others. The windows that need a Roblox sign-in, Team Create, a failed save or a
failed download are filled with made-up answers with long names. All pass. Most
were also looked at in pictures, upright, sideways and on the smallest phone.

On 277x600 a few old windows are drawn up to a fifth smaller to fit. Not seen:
the same windows with real answers from Roblox, and on a real phone.

## 5. Android

rush.12: the arm64 file for phones is 45,122,461 bytes, versionCode 1102028, signed
with the same key. It asks for one permission more than rush.11, to look for news
again after a restart of the phone, if notifications are switched on. **It was not
started on Android by us**, for the reason below.

rush.11: the arm64 file for phones is 43,651,591 bytes, versionCode 1102027, signed
with the same key as rush.10, with the same permissions. **It was not started on
Android.** Both emulators failed while starting up (Android's own system process
crashed in a loop, before the app was involved), so the update over rush.10 is
untested too. The code for windows and screens is the same on a computer, where
all of the above ran.

rush.10: see "Copies outside the app" above, on Android 14 and 11. After that the
signed x86_64 release build was installed over rush.8 on Android 14: it started, a
game made before the update was still there, and it was copied to Documents by
itself. The arm64 file for phones: 43,557,383 bytes, versionCode 1102026, signed
with the same key as rush.9. It has not been started on anything here.

rush.9: see "Updates inside the app" above, on Android 14 and 11. The arm64 file for
phones: 43,401,735 bytes, versionCode 1102025, signed with the same key as rush.8,
and two more permissions (`REQUEST_INSTALL_PACKAGES`,
`UPDATE_PACKAGES_WITHOUT_USER_ACTION`). It has not been started on anything here.
After those checks one sentence on the screen was changed.

rush.8, x86_64 build on the emulator (Android 11): installs over dec24d (rush.7),
the version people have; a saved Tycoon is byte for byte the same, opens, and
runs in Play; no crash in the system log. The arm64 file for phones: 43,373,063
bytes, versionCode 1102024, signed with the same key as rush.7. It has not been
started on anything here.

rush.7, x86_64 build on the emulator (Android 11):

| Check | Result |
|---|---|
| Installs over dec24c (rush.6); both saved games are byte for byte the same and on Home; Tower Obby opened | ✅ |
| By finger: More, "Check your game", "Screens", a main menu added, its button dragged, seen in Play, pressed, and gone | ✅ |
| MCP Server: off at first, the switch turns it on, no key is refused, off again | ✅ |
| Installs over dec24b (rush.5), the version people have; a Tycoon made in it is byte for byte the same and on Home, and the question about the user count comes up | ✅ |

Taps and drags were sent to the touch screen by a tool. The emulator draws about
one frame a second, and Android itself restarted several times while it started up.
After these checks one line was changed (a menu no longer covers the world while
building). That was checked on the desktop build and is in the arm64 file.

rush.6 and before, the same way:

| Check | Result |
|---|---|
| rush.6 installs over dec24b, the version people have; both saved games are byte for byte the same | ✅ |
| It starts, asks about the count on Home, and opens Tower Obby and plays it | ✅ |
| Settings, "Updates and problems" | "You have the newest version", with the new "Count me" switch |
| Earlier today, with rush.5: over the Dec 24 app (test key) | installs, games kept; afterwards Android refuses an app with the old test key |
| Report a problem | typed on the phone's keyboard, sent, and arrived word for word; the test report was deleted |
| A new Tower Obby in Play | runs; Android shows one open sound output with music going through it (not silent) |
| Crashes in the system log | none. Once, while a game opened, one frame took over five seconds and Android closed the app as "not responding"; the emulator draws everything with the processor, at about 1 frame a second, and its own system apps did the same. It opened the same game on the next try |
| The 3D picture | purple on this emulator, as in rush.4 (see KNOWN_LIMITATIONS.md) |

Injecting 29 letters in the same instant (`adb shell input text`) lost the last
12. Typing on the on-screen keyboard and words sent one at a time lost nothing.

The arm64 file of rush.7: 43,336,199 bytes, versionCode 1102023, needs Android 9
or newer, signed with the permanent key (signature scheme v3, with the old test
key in its history), the same six permissions as rush.6. No key, password or
test switch is inside. It has not been started on anything here.

## 6. Security check

Source and the built app file were looked through by hand and with the RustSec
advisory list. What was fixed is in CHANGELOG.md, what is left in
KNOWN_LIMITATIONS.md. This is a check, not a proof that nothing is left.
Not checked: Roblox's own servers, the graphics driver on a phone, and an
outside penetration test.

## 7. Not tested

- **This version on a real phone.** The arm64 app cannot run on this machine.
  rush.11 does run on real phones: its owner tried it before it went out.
- **Any sound on Roblox**, and by ear in the app (see 2).
- **Play with Roblox's character, camera and joystick.** They are downloaded
  from Roblox on the first start, and this machine isn't allowed to reach
  Roblox. The game logic above ran with the engine's stand-in character.
- For the same reason: material textures, sky, avatars, the online templates
  and Toolbox.
- Drawing with Vulkan on Android (the emulator can't).
- iOS: not built (needs a Mac).

Checklist for a phone:

- [ ] Install over the app you have; the games are still there and open
- [ ] "Counting users" comes up once; then look at your numbers page
- [ ] Add, Fight: drop in Slimes and a Sword, press Play, fight; listen to the sounds and the music
- [ ] Settings, Updates and problems: send a report
- [ ] Share a small game by link, open the link on another phone
- [ ] Settings: switch notifications on; Android asks once
- [ ] A character: Wave, Dance, Sit, Attack
- [ ] Open the biggest game you have and press Play: the bar moves, and the Output says how long it took
- [ ] With MCP on, ask the AI app to publish: the question comes up on the phone
- [ ] Wait for the download, press Play, walk and jump, Stop
- [ ] Settings, Graphics: Lighter graphics On, then Off, then Automatic
- [ ] Add, move, turn, resize and paint; two fingers, pinch, hold
- [ ] Pro mode: More, scroll, open each panel, portrait and landscape
- [ ] Back button: panel, sheet, Play, Home, background
- [ ] Leave the app and come back; let the screen go dark while editing
- [ ] Export a copy to Downloads and open it in Roblox Studio
- [ ] Sign in, close the app, open it again (still signed in), publish
- [ ] Large text and TalkBack
