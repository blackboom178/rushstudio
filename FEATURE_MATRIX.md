# Feature matrix

Legend:
**Upstream ✓**: already in Rustudio 0.11.2 and kept working ·
**New ✓**: added for RushStudio and verified (tests or screenshots, see TEST_REPORT.md) ·
**Partial**: works but incomplete, details in the notes column ·
**Not done**: not implemented yet (see KNOWN_LIMITATIONS.md).

"Verified" here means: compiles, has unit tests and/or a screenshot on Linux
desktop (software GPU). **Nothing has been run on a physical phone yet.**

| # | Spec area | Status | Notes |
|---|---|---|---|
| 4 | Source audit, baseline build | New ✓ | SOURCE_AUDIT.md; desktop debug build OK |
| 5 | Rebranding | New ✓ | Name, icons, About, window title, Android package and labels, iOS bundle and labels, macOS bundle, updater off. Internal crate names kept (see ARCHITECTURE.md) |
| 5 | Splash screen | New ✓ | Android shows the logo on graphite while the app loads (the system's own launch screen on Android 12 and newer). No added delay. iOS launch background recoloured |
| 6 | Design system, tokens | New ✓ | `tokens.rs`, `motion.rs` and `kit.rs`: type scale, springs, glass, buttons, switches, sliders, sheets; contrast, touch-target and spring tests |
| 6 | Light theme | New ✓ | Settings → Appearance |
| 7 | Responsive phone/tablet, orientation, safe areas, keyboard | Upstream ✓ + New ✓ | Upstream handles insets, IME and rotation. RushStudio adds the **landscape editor** (editor goes landscape even with auto-rotate off; home rotates freely; user choice wins) and landscape layouts for home, intro and coach (screenshots at 900×420) |
| 8 | Onboarding | New ✓ | 4 full-screen pages you can swipe, skip, shown once, replay from Settings and Learn |
| 8 | Interactive tutorial | New ✓ | Academy "Create your first game": 8 steps checked live (project open, select, insert, Move, Scale, Properties, Play, Save) with a coach card |
| 9 | Home: header, create/open/import/continue | New ✓ | `src/start_page/rush_home.rs` |
| 9 | Recent projects with thumbnails and actions | New ✓ | Projects tab: open, rename, duplicate, export, delete with undo, earlier versions |
| 9 | Bottom navigation Home/Projects/Templates/Learn/Settings | New ✓ | A floating bar; a side rail on wide screens |
| 10 | Templates: Baseplate, Obby, Simulator | New ✓ | Real places with scripts; round-trip tested |
| 10 | Tower Obby, Tycoon, Racing, Survival, Parkour, Showcase, Open World, Clicker, Collect & Upgrade, Grow a Character | New ✓ | `src/rush/worlds.rs` and `src/rush/luau/`; each one was played in the engine by a script (TEST_REPORT.md) |
| 11 | Editor toolbar / tool palette / bottom nav / contextual actions | New ✓ | `src/rush/shell.rs`: Easy dock, Pro palette and panel bar, selection actions, Add / Paint / More sheets |
| 11 | Collapsible, repositionable palette | Upstream ✓ | "Move the controls" brings back upstream's movable layout; resetting it returns to the new one |
| 12 | Gestures: tap, double-tap focus, long-press, orbit, pan, pinch, joystick | Upstream ✓ | |
| 12 | Snapping, local/global space, numeric input, haptics | Upstream ✓ | |
| 12 | Sensitivity settings | Upstream ✓ | Camera sensitivity in settings |
| 13 | Easy Mode / Pro Mode | New ✓ | Two different editors over the same project; switching never changes the project (tested) |
| 13 | Easy plain-language property actions | New ✓ | Stay in place / Solid / See-through in the Behaviors panel |
| 14 | Rush Behaviors (the 16 listed, and 7 for fighting games and sound) | New ✓ | All 23 compile with the real Luau compiler and were run in Play (TEST_REPORT.md) |
| 14 | Generated code visible and editable in Pro; no silent overwrite | New ✓ | Source hash and confirm-to-replace |
| 15 | Explorer (touch) | Upstream ✓ | Search, multi-select, drag reparent, context menus |
| 16 | Property inspector | Upstream ✓ | Upstream Properties panel with typed editors and undo |
| 16 | Category grouping in plain words | Partial | Upstream groups by Studio categories. The Easy plain-word subset lives in the Behaviors panel |
| 17 | Asset browser / Creator Store / import | Upstream ✓ | Toolbox, Asset Manager, FBX/OBJ import |
| 18 | Luau editor (highlighting, autocomplete, find/replace, diagnostics…) | Upstream ✓ | Upstream script editor with a mobile symbol bar |
| 19 | Playtest (play/stop, touch controls, output, FPS) | Upstream ✓ | Edit state restored on Stop |
| 20 | Autosave, recovery, atomic writes | Upstream ✓ | `src/autosave.rs`, settings use write-and-rename |
| 20 | In-app project library (rename/duplicate/delete) | New ✓ | `src/rush/library.rs`, with backups and undo; unit tested |
| 21 | Publishing | Upstream ✓ / Partial | Works with a Quick Login session. Raw cookie paste hidden. Not OAuth (see KNOWN_LIMITATIONS) |
| 22 | Rush Academy | New ✓ | 9 lessons covering every topic in the spec; progress saved |
| 23 | Rushverse community section | Partial | YouTube link in Home, Academy and About. No news or feedback screens. No invented Discord or other links |
| 24 | AI Assistant / MCP | Upstream ✓ | Optional; MCP off unless started |
| 25 | Graphics quality presets, FPS limits, idle throttling | Upstream ✓ | Upstream Performance settings |
| 25 | Profiling on budget phones | Not done | No device available |
| 26 | Settings | New ✓ | 8 categories with search, saved at once |
| 27 | Android build configuration and APK | New ✓ | arm64 APK built and inspected (package, label, activity, JNI exports, signature). Debug-signed; not yet run on a device |
| 28 | iOS build configuration | Partial | Sources rebranded; no IPA built (no macOS/Xcode) |
| 30 | Tests | New ✓ | See TEST_REPORT.md |
| 31 | Licensing | New ✓ | GPL notices kept, CHANGELOG modification log, THIRD_PARTY_NOTICES |
| 33 | Required docs | New ✓ | All 11 files present |
