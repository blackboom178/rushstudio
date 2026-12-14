# Known limitations

Read this before shipping RushStudio. Items are ordered by how much they
matter for a public release.

## Release blockers

1. **Not yet tested on a physical phone or tablet.** All verification so far
   ran on Linux desktop with a software GPU (see TEST_REPORT.md). Touch
   feel, performance on budget devices, IME behaviour and the Android/iOS
   lifecycle with the RushStudio changes still need a device pass (use the
   checklist in TEST_REPORT.md).
2. **GPL-3.0 source obligation.** Every distributed APK or IPA must come
   with its corresponding source. Publish the RushStudio repository and set
   `branding::SOURCE_REPO` before release.
3. **Sign-in is Roblox's Quick Login web session, not OAuth.** Upstream
   Rustudio removed OAuth and keeps a `.ROBLOSECURITY` session in the OS
   keyring. RushStudio hides the raw-cookie paste UI
   (`branding::ALLOW_COOKIE_PASTE = false`) but still uses the session that
   Quick Login creates (the user approves a code on roblox.com and types no
   password into the app). For store distribution, register a Roblox
   **Open Cloud OAuth 2.0** app for Rushverse and move `rustudio-account`
   publishing to Open Cloud APIs. That is a significant piece of work that
   upstream deliberately removed.
4. **App Store and GPL** (iOS): see BUILD_IOS.md. Get legal advice first.
5. **Provisional brand.** The icon, palette and splash are placeholders made
   for this build. No official Rushverse assets were supplied. Replace
   `assets/icons/rushstudio.svg` (and re-render the PNGs), the colors in
   `src/rush/tokens.rs`, and `crates/rustudio-addons/builtins/rush-*`.
6. **No update channel.** The self-updater is off. Users get updates only
   through a store or by reinstalling, until Rushverse hosts a release feed
   and sets `branding::UPDATE_FEED` / `ANDROID_UPDATE_FEED` (and re-adds
   `REQUEST_INSTALL_PACKAGES` for in-app APK installs).

## Spec items not implemented yet

- Templates beyond Baseplate, Obby and Simulator (Tower Obby, Tycoon,
  Racing, Survival, Parkour, Showcase, Open World, Clicker, Collect &
  Upgrade, Grow a Character). Upstream's online Roblox templates still cover
  Racing, Platformer and others.
- In-app project library with rename, duplicate, delete, backup restore and
  thumbnails for local files. Upstream uses OS pickers. Auto-recovery exists
  upstream.
- A dedicated bottom navigation bar on the home screen (upstream tabs are used),
  and a RushStudio page inside the Settings dialog (mode, Academy and intro
  are in the menus).
- Rushverse news, release notes, feedback and bug-report screens. Upstream's
  debug report exists. No official community links beyond YouTube were
  provided, and none were invented.
- An animated splash screen. Upstream starts straight into the app; adding
  a delay would go against the spec.
- Easy-Mode wording across the whole Properties panel. Plain-language
  controls currently exist for Anchored, CanCollide and Transparency in the
  Behaviors panel.

## Rush Behaviors: runtime caveats

- **Moving Platform** sets `CFrame` every Heartbeat and sets
  `AssemblyLinearVelocity` so characters ride along. On Roblox this is the
  usual approach. How well Rustudio's physics carries a character on it is
  not verified yet.
- **Teleporter / Button** find their target by name anywhere in Workspace.
  Duplicate names pick the first match.
- **Checkpoint / Spawn Point** move the character on respawn instead of
  using `SpawnLocation`, so multiple checkpoints work without extra setup.
- Behaviors are server Scripts under the part. They run in Play and on
  Roblox. Their settings live in the script's Attributes, which Roblox
  Studio also shows.

## Engine (inherited from Rustudio)

- Not full Roblox parity. See `docs/ENGINE-GAPS.md` for measured gaps.
  RushStudio never claims a game will behave identically on Roblox.
- First launch downloads about 60 MB of Studio content from Roblox's CDN.
  Without it, default characters and some textures are missing (warnings
  in Output).
- Windows desktop: no video playback.

## Naming leftovers (deliberate)

The binary is still called `rustudio`, environment variables are
`RUSTUDIO_*`, desktop data folders are `rustudio/`, and the native library
is `librustudio_android.so` / `librustudio_ios.a`. Users never see these.
Renaming them would break upstream merges and existing data. On Android and
iOS the data location follows the new app id anyway.
