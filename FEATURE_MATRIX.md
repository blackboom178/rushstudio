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
| 5 | Splash screen | Partial | iOS launch background recolored; Android shows the window background then the app. No separate animated splash, and the spec says not to add artificial delays |
| 6 | Design system, tokens | New ✓ | `src/rush/tokens.rs` plus the RushStudio Dark/Light themes; contrast and touch-target tests |
| 6 | Light theme | New ✓ | `RushStudio Light` (pick in Settings → Theme or in the setup wizard) |
| 7 | Responsive phone/tablet, orientation, safe areas, keyboard | Upstream ✓ + New ✓ | Upstream handles insets, IME and rotation. RushStudio adds the **landscape editor** (editor goes landscape even with auto-rotate off; home rotates freely; user choice wins) and landscape layouts for home, intro and coach (screenshots at 900×420) |
| 8 | Onboarding | New ✓ | 4 cards, skip, shown once, replay from menus and Academy |
| 8 | Interactive tutorial | New ✓ | Academy "Create your first game": 8 steps checked live (project open, select, insert, Move, Scale, Properties, Play, Save) with a coach card |
| 9 | Home: header, create/open/import/continue | New ✓ | Home hero on the mobile start page |
| 9 | Recent projects with thumbnails and actions | Upstream ✓ / Partial | Upstream recent places and files grids with previews. Rename, duplicate and delete come from the OS file picker, not in-app |
| 9 | Bottom navigation Home/Projects/Templates/Learn/Settings | Partial | Upstream top tabs (Home, Templates, Mine, Shared, Files) plus a settings button. Learn is reached via the Rush Academy tile and chip, not a tab |
| 10 | Templates: Baseplate, Obby, Simulator | New ✓ | Real places with scripts; round-trip tested |
| 10 | Tower Obby, Tycoon, Racing, Survival, Parkour, Showcase, Open World, Clicker, Collect & Upgrade, Grow a Character | Not done | Upstream's Roblox templates (Racing, Platformer, Laser Tag…) are available online |
| 11 | Editor toolbar / tool palette / bottom nav / contextual actions | Upstream ✓ | Upstream mobile HUD: top bar (menu, undo, redo), tools bar, play pill, panels dock, selection quick bar, long-press popover |
| 11 | Collapsible, repositionable palette | Upstream ✓ | Upstream "Customize UI" lets you drag, scale and hide every HUD widget |
| 12 | Gestures: tap, double-tap focus, long-press, orbit, pan, pinch, joystick | Upstream ✓ | |
| 12 | Snapping, local/global space, numeric input, haptics | Upstream ✓ | |
| 12 | Sensitivity settings | Upstream ✓ | Camera sensitivity in settings |
| 13 | Easy Mode / Pro Mode | New ✓ | Presentation-only filter; never mutates layout or project (tested) |
| 13 | Easy plain-language property actions | New ✓ | Stay in place / Solid / See-through in the Behaviors panel |
| 14 | Rush Behaviors (all 16 listed) | New ✓ / Partial | All 16 compile with the real Luau compiler. 9 verified running in Play (Score Counter, Timer, Checkpoint and respawn, Coin, Moving and Disappearing Platform, Damage Block, Win Zone, Upgrade Pad). 7 not yet exercised in Play (TEST_REPORT.md §3) |
| 14 | Generated code visible and editable in Pro; no silent overwrite | New ✓ | Source hash and confirm-to-replace |
| 15 | Explorer (touch) | Upstream ✓ | Search, multi-select, drag reparent, context menus |
| 16 | Property inspector | Upstream ✓ | Upstream Properties panel with typed editors and undo |
| 16 | Category grouping in plain words | Partial | Upstream groups by Studio categories. The Easy plain-word subset lives in the Behaviors panel |
| 17 | Asset browser / Creator Store / import | Upstream ✓ | Toolbox, Asset Manager, FBX/OBJ import |
| 18 | Luau editor (highlighting, autocomplete, find/replace, diagnostics…) | Upstream ✓ | Upstream script editor with a mobile symbol bar |
| 19 | Playtest (play/stop, touch controls, output, FPS) | Upstream ✓ | Edit state restored on Stop |
| 20 | Autosave, recovery, atomic writes | Upstream ✓ | `src/autosave.rs`, settings use write-and-rename |
| 20 | In-app project library (rename/duplicate/delete) | Not done | Uses OS file pickers and SAF/Files |
| 21 | Publishing | Upstream ✓ / Partial | Works with a Quick Login session. Raw cookie paste hidden. Not OAuth (see KNOWN_LIMITATIONS) |
| 22 | Rush Academy | New ✓ | 9 lessons covering every topic in the spec; progress saved |
| 23 | Rushverse community section | Partial | YouTube link in Home, Academy and About. No news or feedback screens. No invented Discord or other links |
| 24 | AI Assistant / MCP | Upstream ✓ | Optional; MCP off unless started |
| 25 | Graphics quality presets, FPS limits, idle throttling | Upstream ✓ | Upstream Performance settings |
| 25 | Profiling on budget phones | Not done | No device available |
| 26 | Settings | Upstream ✓ / Partial | Upstream settings dialog. RushStudio options (mode, Academy, intro) are in the menus, not a new settings page |
| 27 | Android build configuration and APK | New ✓ | arm64 APK built and inspected (package, label, activity, JNI exports, signature). Debug-signed; not yet run on a device |
| 28 | iOS build configuration | Partial | Sources rebranded; no IPA built (no macOS/Xcode) |
| 30 | Tests | New ✓ | See TEST_REPORT.md |
| 31 | Licensing | New ✓ | GPL notices kept, CHANGELOG modification log, THIRD_PARTY_NOTICES |
| 33 | Required docs | New ✓ | All 11 files present |
