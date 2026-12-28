# Changelog

RushStudio is a modified version of Rustudio 0.11.2. This file lists what was
changed, and when, as the GPL asks.

## RushStudio 0.11.2-rush.12 (2026-12-28), Rushverse

### Added
- **Three big templates.** Tower Defense (three towers you place, upgrade and
  sell, eight waves and a boss), The Manor (a horror house: a flashlight, three
  keys, and something that hunts you, with wardrobes to hide in) and Battle
  Arena (a lobby, rounds against each other, pickups and jump pads).
- **Animation without code.** Tap a character: Wave, Dance, Sit or Attack. It
  can play all the time, when a player comes near, or when it's tapped, as fast
  as you like. It works on players' bodies of both kinds and on the ready-made
  characters.
- **Share a game by link.** Share by link on a project makes a link for a friend.
  They open it in RushStudio, see what is in the game, and get a copy of their
  own to change. A link works for 90 days or until you take it back.
- **Phone notifications**, off until you switch them on: a new version, news from
  Rushverse, a new video. At most one of each kind at a time, never at night.

### Changed
- **The templates look new.** Every world was rebuilt: real ground with
  hills, paths and water, textured walls, wood, stone and metal, roofs, trees
  and props with shape to them, their own light and sky for each game.
- The ready-made materials have their own textures, drawn for RushStudio, that
  show without internet as well.
- Performance quality draws far textures in a cheaper way, and leaves out grass
  blades.

### Big games
- **Play starts faster in a big map.** Finding which bricks touch compared every
  one with every other; it now looks only at neighbours. A city of 18,252
  objects started in about a third of the time on the computer we measured on.
- **A bar while Play starts**, with what it is doing. If it can't start, a
  message says so. A start of more than five seconds writes its longest steps in
  the Output.
- **Why Play stopped** is in the Output: you, an AI app, the game's own Leave, a
  script that ended the test, or a crash. If RushStudio itself was closed while a
  game ran, the next start says why, as far as the phone knows (memory, a crash,
  swiped away; Android 11 and newer).

### Fixed
- An error inside a module shows the scripts it came through again, and built-in
  functions look built in to a script, as on Roblox. The change of names in rush.8
  had broken both.

### For AI apps (MCP)
- Play goes on starting when RushStudio is in the background. Before, it stood
  still until you came back, and the AI app gave up after two minutes.
- `check_progress` tells how far the slow things are: Play, a place that loads, a
  model that downloads, a script that outlived its call.
- `insert_asset` downloads a big model beside the app, with its megabytes so far.
- `publish` sends the game to a new or an existing experience, after you press
  Publish on the phone, every time. Taps and menu actions sent by an AI app can't
  publish any more.
- `screenshot` says at once that it needs RushStudio on the screen, instead of
  waiting 40 seconds in the background.

### Safety of shared games
- What arrives is checked before it is opened: its kind, its size, how much it
  unpacks to and how many things it holds. HTTP requests are switched off in it.
- Scripts that load code from elsewhere, or that look made to hide something,
  start switched off, and the app says which and why. Game pass and product
  numbers of the sender are taken out.
- Anyone can report a game. Three reports from different people hide it until
  the owner of the service has looked.

## RushStudio 0.11.2-rush.11 (2026-12-27), Rushverse

### Fixed
- **Windows and warnings fit the phone.** Many of them were laid out for a
  computer, so on a phone they ran off both sides: the Team Create warning first
  of all, with its buttons out of reach. A window that is too wide now breaks its
  rows, one that is too tall scrolls, and it keeps clear of the camera, the
  system's bars and the keyboard. This is done in one place, for every window
  (`vendor/egui/src/containers/fit.rs`).
- The Team Create warning, leaving with unsaved changes, a place that someone
  else saved, saving over a copy and a save that failed each have a phone layout:
  the words in full, and buttons under each other.
- The bottom menu on Home no longer covers the lower part of a window.
- Buttons at the end of a row are no longer drawn over the words before them:
  when both don't fit, the buttons go on the next line. It showed in Recover
  Unsaved Work, Auto Saves, Customize Theme and others.
- Open from Roblox, Manage Collaborators, Manage Addons and Experience Settings
  have a layout for a phone held upright. Lists no longer spill out of a window.
- Settings of Studio: the list of pages scrolls when the phone is held sideways.
- Titles, page headings and the labels of the bottom bar get a little smaller
  before they lose words or touch each other.
- What scrolls under the top bar of a page no longer shows through it.
- Text fields and small buttons in windows are tall enough for a finger, badges
  are as tall as their words, and the cards on Projects have one width.
- Held sideways, windows give their content more of the little height there is.
- In Pro, the tools no longer lie over the top of an open panel.
- A very long word in a wrapping row no longer lands outside the window
  (`vendor/epaint`, line breaking).

### Added
- A check that opens every window, screen, sheet and panel on six screen sizes
  and looks for anything outside the screen, cut off or drawn over something else
  (`src/rush/fit_tests.rs`). `RUSH_DIALOG=team-create` opens one on a computer.

## RushStudio 0.11.2-rush.10 (2026-12-26), Rushverse

### Added
- **Copies outside the app.** Every game is copied to Documents/RushStudio on the
  phone after each save, so it survives an uninstall. A renamed game renames its
  copy, a game that is deleted for good takes its copy with it. After a fresh
  install, Home offers to bring the games back. A switch is in Settings, Storage.
- **Earning Robux without code.** A Robux tab in Add with six pieces: a speed
  pass, double coins, a VIP door, a coin pack, skip a stage and a tip jar, on two
  new behaviors, Game Pass and Robux Item. The sign shows the price that Roblox
  gives. In Play everything is free to try. Each purchase is given exactly once,
  also when Roblox sends it twice or a save fails in between. A screen's button
  can sell them too, and the game check says what can't be bought yet.
- **Rounds without code.** A lobby, a falling arena, a start and a goal, on a new
  Rounds behavior: a break, a timer, a winner, and again. Four ways to win: last
  one standing, stay alive, most points, first to the goal.
- **News from Rushverse** on Home, with a switch in Settings. The owner posts it
  on the private page of the service; a YouTube link is enough. Pictures come
  from the service, so looking at Home tells YouTube nothing.

### Changed
- Save Progress saves one player at a time and can save at once when a purchase
  asks for it. Games made earlier keep their own copy of the script and are
  offered the new one in Behaviors.
- Only scripts whose code really changed are now offered "Update to the newest
  version".
- Android asks for storage on Android 9 only (`WRITE_EXTERNAL_STORAGE`, up to
  API 28), and only when copies are wanted there.

## RushStudio 0.11.2-rush.9 (2026-12-25), Rushverse

### Added
- **Updates inside the app.** Home and Settings have an Update button. The new
  version comes from RushStudio's own site, with progress, goes on where it
  stopped after a lost connection, is checked (size, SHA-256, package, version,
  signing key) and then installed by Android. Games stay.
- **Required versions.** Rushverse can say which version is the oldest that may
  still be used. An older one shows "Time to update" when it opens or returns to
  Home, with a way to save copies of the games. It never shows without an answer
  from the service, never over an open game, and lets people carry on when the
  update can't be had. Versions before this one don't have it.
- The service (`tools/rush/service`) keeps the app file and has a page for its
  owner to publish one.

### Changed
- "Look for new versions" in Settings is now "Tell me about new versions". The
  daily look always happens; the switch hides the notices.

## RushStudio 0.11.2-rush.8 (2026-12-25), Rushverse

### Added
- **Its own address for MCP.** Claude and other AI apps on other devices now reach
  the app through `rushstudio-mcp.pages.dev` (`tools/rush/mcp`), a rewrite of
  upstream's relay for Cloudflare. An app that asks to come in is shown with the
  address it returns to. Links copied from an older version stop working: copy
  the new one from MCP, Connect.
- **Licences**, a page at the bottom of Settings, About, with every notice,
  the full licence texts of all 402 libraries, and the contributors.
- The source is open: README, contributing guide, issue forms.

### Changed
- The app says RushStudio everywhere: messages, file names of exports and
  screenshots, the MCP server and its tools (`rushstudio_windows`,
  `rushstudio_use_window`), plugin windows, the script environment's messages and
  the log. Older saved games, layouts, comments and settings still open. Add-ons
  can use `rushstudio` or, as before, `rustudio`.
- Project settings are written to `rushstudio.toml`; `rustudio.toml` is still read.

### Removed
- The debug report no longer has a button that sends it to upstream's server. It
  can be copied, saved or shared.
- Upstream's own web hosting files.

## RushStudio 0.11.2-rush.7 (2026-12-24), Rushverse

### Added
- **Save Progress** (behavior and piece). Coins and other scores, bought
  upgrades, weapons, quests, pets and the last checkpoint are still there when a
  player comes back. A save that couldn't be loaded is never written over, and
  two servers can't overwrite each other. Until a game is published its progress
  stays on the phone, separately for every game; "Start over in Play" clears it.
- **Screens** (More, "Screens"): a screen maker for main menus, shops, health
  bars, coin counters, buttons, text and pictures. Things are dragged and
  resized on a picture of a phone, a phone held upright, a tablet or a computer,
  and keep to their edge on every size. Buttons open, close, start the game, buy
  something, move the player or say something without code; the server decides
  about prices. The new behavior Open a Screen shows one when a part is touched.
- **Characters and pets**: Talking Character (answers to pick from, and a quest:
  collect, defeat, reach a place or talk to someone) and Pet (follows its owner,
  one at a time, free or for coins). A People tab in the Add sheet has Villager,
  Quest giver, Dog, Cat, Dragon and Robot pet.
- **Ready-made scripts** in Pro mode (Add, Objects): 24 scripts to search, read
  and put in, from a leaderboard to double jump.
- **Game check** (More, "Check your game", and before publishing): mistakes in
  scripts with their line, targets that don't exist, no spawn point, loose
  parts, loops that freeze the game, scripts where they can't run, code loaded
  from strangers, and heavy games. Each with a way to fix it, some with one tap.
  It never stops you from publishing.

### Changed
- A tap on a detail of a ready-made piece now leads to the piece's settings.
- Weapons, the shop and upgrade pads remember what a player owns, so Save
  Progress can bring it back.

## RushStudio 0.11.2-rush.6 (2026-12-24), Rushverse

### Added
- **User count.** Once a day a phone says "one person used RushStudio", and
  whether it was the first time (`src/rush/count.rs`). No name, account, game,
  device number or app version is sent, and two days of one phone can't be
  linked. People are told before the first count, at the end of the
  introduction or on Home after an update, and can switch it off in Settings,
  "Updates and problems". The numbers are on a private page of the same service.
- A download page on the service (`/get`). Where its button goes can be changed
  in the database, without a new app.

### Fixed
- A look for a newer version that got no answer (no internet) used up the day.
  It now tries again after ten minutes, and an app left open for days looks
  again too.

## RushStudio 0.11.2-rush.5 (2026-12-24), Rushverse

### Added
- **Fighting games without code.** Seven behaviors: Enemy (slime, zombie, robot,
  ghost), Enemy Waves (with a boss at the end), Weapon (sword, hammer, blaster),
  Health Pack, Shop Item, Music and Sound Effect. Twelve ready-made pieces use
  them: Slimes, Zombies, Robots, Ghosts, Boss, Enemy waves, Sword, Hammer,
  Blaster, Health pack, Shop and Music, in a new Fight tab of the Add sheet.
  The scripts are readable Luau; health, damage and prices are decided on the
  server, so a player can't cheat them.
- **Sound.** Coins, checkpoints, pads, doors, buttons, hits, weapons, purchases
  and wins make a sound, and the template games have music (on the start pad).
  The scripts name sounds Roblox has itself, so they need no upload. In the app,
  our own recordings play until Roblox's are there
  (`crates/rustudio-core/src/stand_in_sounds.rs`, `tools/rush/make_sounds.py`).
- **Updates and problems** (Settings): a daily look for a newer version, which
  opens a web page and never installs anything, and "Report a problem", which
  sends only the text on the screen. Both talk to one small service
  (`tools/rush/service`) that keeps the text and the time of a report and
  nothing about who sent it. An empty address in
  `crates/rustudio-core/src/branding.rs` takes a button out of the app.
- A Contributors section in About.

### Changed
- Android builds can be signed with the permanent key
  (`ANDROID_RELEASE_KEYS`, see docs/BUILD_ANDROID.md). The key carries the old test
  key's signed word that it follows it, so it installs over earlier builds and
  keeps their projects.

### Fixed
- The ring of a "hold to use" prompt raised a script error when it went away.

## RushStudio 0.11.2-rush.4 (2026-12-23), Rushverse

### Added
- **Lighter graphics** (Settings, Graphics): Automatic, On or Off. Automatic
  draws the 3D view with fewer pixels when a phone is too slow even at the
  lowest quality, and with more when it has power to spare.
- **Support Rushverse**: YouTube and Instagram, in Settings and as a small card
  at the end of Home. The addresses are in `crates/rustudio-core/src/branding.rs`.
- Glints on coins and gems, embers, fireflies, kart streaks and light columns in
  the template games. They use Roblox's own effect classes, and the engine draws
  fewer of them at low quality. Until Roblox's particle pictures are downloaded,
  a plain glint stands in for them.

### Changed
- **Every Pro panel is redrawn for a finger**: Properties (with its own colour
  sheet), Scripts, Output, Toolbox, Assets, Rigs, Plugins, Terrain, Animation,
  Clips, AI helper, Controller, Profiler and Behaviors, and the account window.
  Colour gradients and number curves have their own sheets
  (`src/rush/gradient.rs`, `src/rush/curve.rs`). "Every other option", the
  long-press menu, three-dot menus and all of Rustudio's windows have the same
  look and finger-sized rows.
- **Nothing is drawn while nothing changes.** The hidden welcome pages asked for
  a new frame on every frame, an unused light grid counted as out of date for
  ever, and the resting desktop tools ticked ten times a second. Moving grass
  and sparkles hold still in the editor once nobody has touched the phone for
  20 seconds, and start again with the next touch.
- The screen stays lit only while a game plays or loads. Before, it never slept.
- The template games have a warmer sun, cooler shade and richer colour.
- Home pages settle into place when you change tabs.

### Fixed
- Sheets (More, Add, colours, choices) did not scroll under a finger, so on a
  phone held sideways most of the More sheet was out of reach.
- "Game settings" in the More sheet did nothing.
- Searching the properties for "position" or "orientation" found nothing.

### Security
- The saved Roblox sign-in and AI keys are sealed with a key from the phone's
  Keystore (`crates/rustudio-account/src/sealed.rs`) and left out of backups.
  A sign-in saved by an earlier version is sealed the first time it is read.
- Other apps can no longer hand the main screen an intent to start, or run its
  test mode. The code that could install packages is gone.
- Files from other apps: copies are capped at 1 GB, names are cleaned, and an
  existing file is never replaced. `file://` links are refused.
- Links open web pages only, never another app's private address.
- Damaged place files are refused instead of crashing the app or asking for
  gigabytes of memory, and so are files with more than 256 things nested inside
  one another. `crates/rustudio-core/examples/bad_files.rs` is the test.
- serde_json, url, zstd and cookie are updated to versions with fixes.

## RushStudio 0.11.2-rush.3 (2026-12-23), Rushverse

### Added
- **Ten game templates** (`src/rush/worlds.rs`, `src/rush/luau/`): Tower Obby,
  Tycoon, Racing, Survival, Parkour, Showcase, Open World, Clicker, Collect
  and Grow. Each is a finished, playable game with its own scripts, not an
  empty map.
- **Project manager** (`src/rush/library.rs`): a Projects tab for the games on
  this phone, with pictures, search, sorting, rename, duplicate, export,
  delete with undo, and backups to go back to.
- **Bottom menu**: Home, Projects, Templates, Learn and Settings. On wide
  screens it becomes a side rail.
- **Settings page** (`src/rush/settings.rs`): General, Appearance, Editor,
  Touch and controls, Graphics, Account, Storage and About, with search. It
  opens over the editor too.
- **Easy mode editor** (`src/rush/shell.rs`): seven large controls named in
  plain words, a sheet of 20 ready-made pieces, and a Paint panel.
- **Pro mode editor**: a tool palette, a panel bar, quick actions for the
  selection, and one More sheet for everything else.
- **Motion** (`src/rush/motion.rs`) and a **design kit** (`src/rush/kit.rs`):
  springs that can be caught mid-way, sheets that follow the finger, momentum
  projection, rubber-banding, press feedback on touch-down, translucent bars,
  and support for the phone's reduced-motion setting.
- Android's back button closes the nearest open thing, stops Play, goes Home,
  then puts the app in the background.

### Changed
- **New logo**: a three-dimensional R with a play triangle, on graphite. The
  Android icon is adaptive and has a monochrome layer for themed icons.
- The welcome pages, lesson card, Behaviors panel, panel headers, Stop button
  and messages are redrawn in the new design.
- Classic Obby and Coin Simulator are dressed with scenery.
- Signs are painted on boards, and floating labels have a size in the world,
  so they no longer pile up when seen from far away.
- Terrain shows its own colour while its texture pack is missing.
- On phones the first start goes straight to the welcome pages. The longer
  setup is still in Settings, under General.

- **Nothing is sent to Rustudio's server any more unless you turn it on.**
  Upstream's phone builds upload device details, logs and crash reports to
  web.rustudio.org by default; in RushStudio that default is now off
  (`android_auto_telemetry` in `rustudio_settings.rs`).
- Bars are solid instead of blurred on phones that draw with OpenGL rather
  than Vulkan.

### Removed
- The first home screen (`src/rush/home.rs`), replaced by
  `src/start_page/rush_home.rs`.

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
- Docs: README (new), a source audit, a feature matrix, ARCHITECTURE,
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
  attribute key and Swift class names. See docs/ARCHITECTURE.md for why.
