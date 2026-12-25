# Contributing to RushStudio

Bug reports, ideas, translations of wording, templates, ready-made scripts and
code are all welcome. Be kind: many people here are making their first game.

## Report a bug or share an idea

Open an issue and pick a form. For a bug, the version (Settings, About), your
phone and the steps matter most. Security problems go the private way:
[SECURITY.md](SECURITY.md).

## Change the code

1. Fork the repository and make a branch.
2. Set up: [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) for a desktop build,
   which is the fastest way to try things, and
   [docs/BUILD_ANDROID.md](docs/BUILD_ANDROID.md) for the app file.
3. Keep the change to one thing. For something large, open an issue first.
4. Run the tests for what you touched:

   ```sh
   cargo test -p rustudio --lib rush::     # RushStudio's own layer
   cargo test -p rustudio-core -p rustudio-addons
   ```

5. Open a pull request. Add a picture from a phone-sized window for anything
   people can see.

## Good places to start

| You want to add | Look at |
|---|---|
| a no-code behavior | `src/rush/behaviors.rs`, and "Adding a Rush Behavior" in [DEVELOPMENT.md](docs/DEVELOPMENT.md) |
| a template | `src/rush/worlds.rs`, `src/rush/templates.rs` |
| a ready-made script | `src/rush/script_library.rs`, `src/rush/scripts/` |
| a check for broken games | `src/rush/check.rs` |

## What we look for

- **It works on a weak phone.** Nothing draws while nothing changes, and
  nothing heavy runs on the screen's thread.
- **Plain words.** A child should understand the text on a button.
- **Saved games keep opening.** Never rename a key that is written into a file
  without still reading the old one.
- **Safe scripts.** Generated Luau decides about health, money and prices on
  the server.

## Licence

RushStudio is GPL-3.0-only. By sending a change you agree that it is shared
under that licence. Only send work you made or may share, and list anything you
bring in from elsewhere in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
