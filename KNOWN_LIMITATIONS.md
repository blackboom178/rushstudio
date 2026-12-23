# Known limitations

Read this before shipping RushStudio. Items are ordered by how much they
matter for a public release.

## Release blockers

1. **Not yet tested on a physical phone or tablet.** All verification so far
   ran on Linux with a software GPU and on a slow Android emulator (see
   TEST_REPORT.md). Touch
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
5. **Brand.** The logo, icon and palette were designed for this app and are
   not registered marks. `tools/rush/logo.py` draws the logo.
6. **No update channel.** The self-updater is off. Users get updates only
   through a store or by reinstalling, until Rushverse hosts a release feed
   and sets `branding::UPDATE_FEED` / `ANDROID_UPDATE_FEED` (and re-adds
   `REQUEST_INSTALL_PACKAGES` for in-app APK installs).

## Spec items not implemented yet

- Rushverse news, feedback and bug-report screens. The only official links
  are YouTube and Instagram, both under Support Rushverse.
- Plain-language wording across the whole Properties panel. Easy mode's own
  controls (Paint, Behaviors, the selection bar) use plain words; Pro's
  Properties panel keeps Roblox's property names.

## Phones without Vulkan

- RushStudio draws with Vulkan and switches to OpenGL ES when Vulkan fails.
  On Google's Android emulator, whose software OpenGL ES driver is old, two
  things went wrong: blurred bars left the screen black, and the editor's 3D
  view came out purple. Blur is therefore off on OpenGL. The purple view has
  not been fixed: the same scene draws correctly with Mesa's OpenGL ES 3.0
  driver, which points at the emulator's driver, but a phone that has no
  working Vulkan should be tried before release.

## Projects

- Projects live in the app's own storage. **Uninstalling the app deletes
  them.** Export a copy first. An app signed with a different key (such as the
  Dec 14 build) has to be uninstalled before this one can be installed.
- Up to the last versions listed in Settings → Storage are kept per project.
  They are not a replacement for an exported copy.

## Rush Behaviors: runtime caveats

- **Moving Platform** sets `CFrame` every Heartbeat and sets
  `AssemblyLinearVelocity` so characters ride along. On Roblox this is the
  usual approach.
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

## Security: known and left as they are

- Signed with a debug key. Fine for passing the app around by hand; a store
  release needs its own release key, and changing the key later means
  uninstalling (which deletes the projects on the phone).
- A game's own scripts can reach the internet, and the phone's own network,
  once the game switches on HttpEnabled. Roblox Studio works the same way.
  Only play games from people you trust.
- Four published advisories remain in libraries, none reachable from this app
  as far as the source shows: `rsa` (timing of private-key use; the app only
  checks signatures), `curve25519-dalek` (AVX-512 processors only, no phone has
  one), `crypto-bigint` (timing) and `heapless` (types that are not used).
  `chrono` and `paste` parts are no longer maintained upstream.
- This was a check of the source, the libraries and the app file, not a
  penetration test by an outside company. It cannot show that no holes remain.
