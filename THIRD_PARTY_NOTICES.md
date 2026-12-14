# Third-party notices

## RushStudio

Copyright © 2026 Rushverse, for the modifications listed in CHANGELOG.md.
Licensed under the GNU General Public License v3.0 only (see `LICENSE`).

RushStudio is an independent, unofficial application. It is not made,
endorsed or supported by Roblox Corporation. "Roblox" and "Roblox Studio" are
trademarks of Roblox Corporation.

## Upstream: Rustudio

RushStudio is based on **Rustudio 0.11.2**,
<https://github.com/rustudio-org/rustudio>, © the Rustudio contributors,
licensed GPL-3.0-only. Rustudio's own README is preserved at
`docs/UPSTREAM-README.md` and its credits at `CREDITS.md`.

### GPL-3.0 obligations for anyone distributing RushStudio binaries

1. Keep `LICENSE`, this file, `CREDITS.md` and the copyright notices.
2. Provide the **complete corresponding source** for every binary you
   distribute (APK, IPA, desktop build), or a written offer valid for three
   years, under the same license. Before release, set
   `branding::SOURCE_REPO` to the public repository so the About screen
   links to it.
3. Keep the modification notices (`CHANGELOG.md`).
4. You can't add restrictions beyond the GPL. Check app-store terms against this
   (see BUILD_IOS.md).

## Bundled and vendored components

- `vendor/`: patched copies of egui, epaint, egui-wgpu, egui_dock, winit,
  rbx_dom_weak, rbx_binary, rustls, rapier3d, parry3d, mlua, mlua-sys and
  luau0-src. Each keeps its own license file and terms. Luau is MIT
  (© Roblox Corporation); mlua is MIT; egui is MIT/Apache-2.0; rapier and
  parry are Apache-2.0; rustls is Apache-2.0/ISC/MIT.
- Crates from crates.io (663 packages in `Cargo.lock`): each under its own
  license, mostly MIT and/or Apache-2.0. Run `cargo about` or `cargo license`
  to get the exact list for a release build.
- **Tabler Icons**: MIT License (`assets/tabler/`).
- **Fonts**: notices are shown in the app (About → Font licenses) and
  defined in `crates/rustudio-engine/src/fallback.rs`.

## Content downloaded at run time (not redistributed)

On first launch the app downloads Roblox Studio's built-in content (default
character, player scripts, fonts, textures, sounds) from Roblox's CDN onto the
user's device. None of it is in this repository or in RushStudio binaries.
See `CREDITS.md` for the file-by-file list.

## RushStudio artwork

`assets/icons/rushstudio.svg` and the PNG/ICO renders derived from it are
provisional artwork made for RushStudio (© 2026 Rushverse, GPL-3.0 with the
rest of the work). Replace them with official Rushverse artwork when
available.
