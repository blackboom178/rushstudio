# Known limitations

Read this before shipping RushStudio. Items are ordered by how much they
matter for a public release.

## Release blockers

1. **Little tested on real phones.** The 3D view, Roblox sign-in and publishing
   were seen working on one Android phone (2026-12-24). Everything else ran on
   Linux with a software GPU and on an Android emulator (see TEST_REPORT.md).
2. **GPL-3.0 source obligation.** Every APK or IPA that is handed out must come
   with its source: put the address of this repository, and the tag of that
   version, next to the download.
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
6. **Updates start with a tap.** The app looks once a day for a newer version,
   and downloads and installs it only after someone taps Update. Android asks
   once whether RushStudio may install apps, and may ask to confirm each time.
   Upstream's own updater stays off.
7. **Google's developer verification.** Google is starting to require that apps
   installed outside its store come from a registered developer, country by
   country from 2027. An app that isn't registered then can't be installed or
   updated on certified phones without extra steps, whoever delivers the file.
   The person who publishes RushStudio has to register it.

## Spec items not implemented yet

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

- Projects live in the app's own storage, which Android deletes with the app.
  Copies in Documents/RushStudio stay and can be brought back. They hold what was
  saved last, one copy of each game, on the same phone: a lost phone takes them
  along. Another app that may read all files can see them, and people can delete
  them. Android 9 asks for permission first; that path ran only in the automated
  tests, not on an Android 9 device.
- Whoever switches the copies off should export a copy before uninstalling. The Dec 14 build had another key and has to
  be uninstalled before this one can be installed; Dec 23 and later update in place.
- Up to the last versions listed in Settings → Storage are kept per project.
  They are not a replacement for an exported copy.

## Sound

- The pieces and templates name sounds Roblox has itself, so nothing is uploaded.
  That they play in a published game follows from Roblox's documentation; it
  has **not been tried on Roblox**. The six music tracks were picked by name and
  number from Roblox's library, unheard.
- In the app, RushStudio's own recordings play while Roblox's can't be loaded
  (no internet, or for music no sign-in), so a tune in the app can differ from
  the one in the published game.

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

## Save Progress, screens, characters and the game check

- **None of it has been tried on Roblox itself**, only in RushStudio's Play,
  which copies Roblox's DataStores, screens and prompts closely but not exactly.
- Save Progress works on Roblox once the game is published. Testing it in
  Roblox Studio also needs Game Settings, Security, "Enable Studio Access to API
  Services".
- It keeps scores in `leaderstats` and what the ready-made behaviors give. What
  your own scripts keep elsewhere is not saved.
- When a player's save can't be loaded, that player plays without saving until
  they join again. That is on purpose: their old progress stays safe.
- Screens are laid out for a phone held sideways and scaled for others. Look at
  the Upright preview if your game can be held that way.
- The game check reads a game, it doesn't play it. "Nothing is broken" means
  that none of the mistakes it knows are there.
- Talking characters are built from blocks and stand where you put them.

## Robux pieces and rounds

- **Nothing was bought on Roblox itself.** The pieces ran in Play, where they are
  free, and the receipt code against a stand-in for Roblox's. Try one cheap
  product in the published game before you count on it.
- The game's owner has to make each pass and product on Roblox and paste its
  number. The app can't do that.
- Coins and skipped stages that were paid for only last when the game has Save
  Progress. The game check says so.
- Roblox lets one script answer for all products of a game. If your own script
  sets `MarketplaceService.ProcessReceipt`, don't mix it with Robux Item pieces.
- A VIP door opens on the device of whoever has the pass. That keeps honest
  players out; a cheater can walk through any door on Roblox that is only shut on
  the player's side.
- Rounds move players and count winners. They don't put back what a round used
  up: use pieces that come back by themselves, as the falling arena does. One
  Rounds piece runs the whole game.
- "Last one standing" with one player is won by staying alive until the time is up.

## News

- The app looks about every three hours while Home is open. Versions before
  rush.10 don't show news.

## Notifications

- They are off until someone switches them on, and Android 13 and newer asks once
  more. The phone looks about every six hours, when it has internet, and Android
  may put that off to save battery: a notification can come hours late.
- Nothing comes between 10 at night and 8 in the morning. What was new then comes
  the next day.
- Some phones stop apps in the background (often Xiaomi, Oppo, Vivo, Realme). There
  the app has to be allowed to start by itself, in the phone's own settings.
- They were tried on a computer and against a stand-in for the service, not on
  every kind of phone.

## Games shared by link

- A link goes to whoever has it, so whoever gets it can pass it on, and everyone who
  opens it gets a full copy, scripts included. Don't share what you want to keep to
  yourself. Taking a link back stops it, but doesn't take back copies.
- A game may have 4 MB. Pictures, meshes and sounds from Roblox stay on Roblox, and
  only show for people who may see them there.
- Checking the scripts of a shared game catches the usual tricks, not every one.
  Scripts run inside the app's own engine: they can't read your files, your Roblox
  sign-in or the internet.
- The service holds about 600 MB of games and takes 400 a day. When it is full,
  the app says so.
- Android opens a link in the app by itself only once it has checked the app's
  signature with the service. Until then the link opens a page with a button.

## Animations

- They move the joints of a character by script, the same way in the app and on
  Roblox, and need no uploaded animation. **Not tried on Roblox itself.** A
  character with an Animate script of its own can fight with them.

## Engine (inherited from Rustudio)

- Not full Roblox parity. See `docs/ENGINE-GAPS.md` for measured gaps.
  RushStudio never claims a game will behave identically on Roblox.
- First launch downloads about 60 MB of Studio content from Roblox's CDN.
  Without it, default characters and some textures are missing (warnings
  in Output).
- Windows desktop: no video playback.

## Naming leftovers (deliberate)

The binary is still called `rustudio`, environment variables are
`RUSTUDIO_*`, data folders inside the app's storage are `rustudio/`, and the
native library is `librustudio_android.so` / `librustudio_ios.a`. Built-in
plugins and add-ons keep ids that start with `rustudio`. Nobody sees these in
the app. Renaming them would break upstream merges, saved settings and saved
games. Games and layouts saved under the old names still open.

In the app the old name stands only in Settings, About, Licences: the notice
that this is a modified version (GPL-3.0, section 5), the copyright notices, and
the credit to its original developer.

## MCP from other devices

- Claude and other AI apps reach the phone through a small service
  (`tools/rush/mcp`). On Cloudflare's free plan it serves a limited number of
  requests a day; past that it answers with errors until the next day.
- While MCP is on, RushStudio keeps working in the background, but some phones
  still close it to save battery. On the screen is the safe way.

## MCP while RushStudio is in the background

- There are no pictures: Android gives an app that isn't on the screen nothing to
  draw on. `screenshot` and `inspect_pixel` say so at once.
- Play starts and runs, but a phone that saves battery may slow it down or close
  the app. The next start says so if the phone knows why.
- `publish` waits up to ten minutes for a press on the phone, which needs
  RushStudio on the screen.
- `insert_asset` shows megabytes only where Roblox says how big the model is.
  LoadAsset in `run_luau` still holds the app up while it downloads.

## Why Play stopped

- Android 10 and older don't say why an app was closed, so it reads "the phone
  doesn't say why". Some phones report a lack of memory only as "killed".

## Security: known and left as they are

- The address that takes problem reports is in the app, so anyone can find it
  and send text to it. It takes at most 5 reports from one sender in ten
  minutes, 150 a day and 2,600 letters each, and can't be read from outside.
- The address that counts users is public in the same way, so counts can be
  made up. One sender gets 40 in ten minutes and a day takes 15,000. The numbers
  are close, not exact: phones that are offline or switched it off are missing,
  and installing the app again counts as a new person.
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
