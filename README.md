<p align="center">
  <img src="assets/icons/rushstudio-256.png" width="112" alt="">
</p>

<h1 align="center">RushStudio</h1>

<p align="center">
  <b>Make Roblox games on your phone.</b><br>
  Build, script, playtest and publish, with no computer.
</p>

<p align="center">
  <a href="https://rushstudio-app.pages.dev/get">Download for Android</a> ·
  <a href="#build-it-yourself">Build it</a> ·
  <a href="CHANGELOG.md">What's new</a> ·
  <a href="CONTRIBUTING.md">Contribute</a>
</p>

<p align="center">
  <img src="docs/images/hero.jpg" alt="RushStudio on a phone: Home, a game in Easy mode, and the same editor in Pro mode">
</p>

RushStudio is a game editor for Android phones and tablets. It opens and saves
real Roblox places (`.rbxl`, `.rbxlx`), runs their Luau scripts and physics on
the phone, and publishes to Roblox when you sign in. It is made by Rushverse,
free, and open source.

> RushStudio is an independent app. It is not made, endorsed or supported by
> Roblox Corporation. "Roblox" and "Roblox Studio" are its trademarks.

## What you can do

**Start from a game that already plays.** Sixteen templates, built offline:
tower defense, a horror house, a battle arena, obbies, a tycoon, racing, survival
with enemies at night, an open world and more.

**Easy mode: no code.** Drop in ready-made pieces and change what they do with
sliders and switches: coins, checkpoints, doors, teleporters, enemies and
bosses, weapons, a shop, music, characters that talk and give quests, pets that
follow you, and progress that is saved. Each one is a readable Luau script you
can open and learn from.

**Rounds and Robux, also without code.** A lobby, a timer, a winner, and again.
Game passes, coin packs and a VIP door that sell for Robux once you give them
their number from Roblox.

**Characters that move.** Wave, dance, sit and attack, picked from a list.

**Share a game by link.** Your friend opens it in RushStudio and makes their own
version of it.

**Pro mode: everything.** Explorer, Properties, a Luau editor with autocomplete,
terrain, animation, plugins, a profiler, and 24 ready-made scripts to put in.

**A screen maker.** Menus, shops, health bars and buttons, placed by dragging,
that fit every phone.

**A game check.** Before you publish it finds what is broken, says it in plain
words, and fixes it with a tap where it can.

**Your games are safe.** After every save the phone keeps a copy in Documents,
and after a fresh install RushStudio brings them back.

**Your AI helper, if you want one.** Switch on MCP and Claude, or another AI app,
can look at the open game and change it. It is off until you turn it on, and
nothing gets in without your yes. It can ask to publish, and you press the button.

<p align="center">
  <img src="docs/images/features.jpg" alt="A character with a quest, a wave of zombies, the pieces to add, the screen maker, ready-made scripts and the game check">
</p>

## Get the app

[rushstudio-app.pages.dev/get](https://rushstudio-app.pages.dev/get) has the
newest version for phones with Android 9 or newer, with its size and checksum.
Android asks once whether your browser may install apps.

The exact source of each version that was handed out:

| App file | Version | Source | SHA-256 of the file |
|---|---|---|---|
| RushStudio-dec28.apk | 0.11.2-rush.12 | [`9c5da06`](../../tree/9c5da06e8327d2af0a2625e2b0de145fe121f8af) | `940cf165…6b3088` |
| RushStudio-dec27.apk | 0.11.2-rush.11 | [`3f4aa29`](../../tree/3f4aa29822fcd60d3a1539f16a6642e3dfd745a5) | `b9d6df70…21aff278` |
| RushStudio-dec26.apk | 0.11.2-rush.10 | [`b4f9dd5`](../../tree/b4f9dd5210894e11bdbe09edf445474ac42400f6) | `ec536e33…b0c73f4` |
| RushStudio-dec25b.apk | 0.11.2-rush.9 | [`15acfbf`](../../tree/15acfbf40acf1e82fbd06ff4d5f03cf3a083f8fa) | `e5187508…c608a4d` |
| RushStudio-dec25.apk | 0.11.2-rush.8 | [`8ae30fa`](../../tree/8ae30fa0db41cb2590f93ddbb718bbdf04206758) | `d90a99bc…47b4541` |
| RushStudio-dec24d.apk | 0.11.2-rush.7 | [`0906e49`](../../tree/0906e49a11e004b3eefa9d30b4c9b3a20bdcf73c) | `3024d454…ec9a74f` |
| RushStudio-dec24b.apk | 0.11.2-rush.5 | [`a27bb08`](../../tree/a27bb085fd9c834ae3ccfdb1c01cf3000a11f1a0) | `f34fc188…fe80d6e` |

What each one brought is in the [changelog](CHANGELOG.md).

## Build it yourself

You need Rust 1.95 or newer. On Debian or Ubuntu:

```sh
sudo apt install pkg-config libasound2-dev libudev-dev
cargo run --release              # the editor in a window, the quickest way to try a change
cargo test -p rustudio --lib rush::
```

The program and the crates keep the name of the project they come from
(`rustudio`), so that its updates still merge.

| Guide | |
|---|---|
| [Build for Android](docs/BUILD_ANDROID.md) | the SDK, one script, signing |
| [Developing](docs/DEVELOPMENT.md) | tests, screenshots of a phone-sized window, adding behaviors and templates |
| [Architecture](docs/ARCHITECTURE.md) | what is where, and what goes over the network |
| [Test report](docs/TEST_REPORT.md) and [known limits](docs/KNOWN_LIMITATIONS.md) | what was tried, and what wasn't |
| [iPhone and iPad](docs/BUILD_IOS.md) | sources only; nobody has built it yet |

## Privacy

There is no account with us and no advertising. The app talks to Roblox, and to
two small services whose code is here:

- [`tools/rush/service`](tools/rush/service): is there a newer version, the
  app file itself for an update you tapped, the
  problem reports you choose to send, the news on Home, the games you choose to
  share by link (kept for 90 days, without a word about who shared them), and a
  count of how many people used the app today. The count says nothing about you
  or your phone, the app asks first, and Settings has a switch for it.
- [`tools/rush/mcp`](tools/rush/mcp): the way in for AI apps, only while you have
  MCP switched on. It passes calls on and keeps none of them.

Found a security problem? [SECURITY.md](SECURITY.md) says how to tell us in
private.

## Where it comes from

RushStudio is a modified version of
**[Rustudio](https://github.com/rustudio-org/rustudio)** 0.11.2, © the Rustudio
contributors: its engine, renderer, physics and the core of the editor are their
work. Rushverse added the phone interface, Easy mode, the templates and pieces,
and what is listed in the [changelog](CHANGELOG.md).

### Contributors

- Alexander — Original Developer of Rustudio
- The Rustudio contributors
- Rushverse

[CREDITS.md](CREDITS.md) and [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)
name the libraries, fonts, icons and sounds.

## Licence

[GNU General Public License, version 3](LICENSE) only. You may use, change and
share RushStudio, also for money. If you hand out a changed version, share its
source under the same licence and say that you changed it.
