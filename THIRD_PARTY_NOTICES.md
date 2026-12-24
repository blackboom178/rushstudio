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

- **Sounds and music** (`assets/rush/sounds/`): made for RushStudio with
  `tools/rush/make_sounds.py`; the tunes are © 2026 Rushverse, GPL-3.0 with the
  rest of the work. Every note is played on sampled instruments from
  **FluidR3 GM**, © 2000-2002, 2008 Frank Wen, © 2008 Toby Smithe, MIT License:

  > Permission is hereby granted, free of charge, to any person
  > obtaining a copy of this software and associated documentation
  > files (the "Software"), to deal in the Software without
  > restriction, including without limitation the rights to use,
  > copy, modify, merge, publish, distribute, sublicense, and/or sell
  > copies of the Software, and to permit persons to whom the
  > Software is furnished to do so, subject to the following
  > conditions:
  >
  > The above copyright notice and this permission notice shall be
  > included in all copies or substantial portions of the Software.
  >
  > THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
  > EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES
  > OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND
  > NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT
  > HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY,
  > WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
  > FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR
  > OTHER DEALINGS IN THE SOFTWARE.

## Content downloaded at run time (not redistributed)

On first launch the app downloads Roblox Studio's built-in content (default
character, player scripts, fonts, textures, sounds) from Roblox's CDN onto the
user's device. None of it is in this repository or in RushStudio binaries.
The ready-made pieces and templates name sounds that Roblox keeps itself
(`rbxasset://sounds/…`, and tracks from its free music library by number);
none of those recordings are included.
See `CREDITS.md` for the file-by-file list.

## RushStudio artwork

`assets/icons/rushstudio.svg` and the PNG/ICO renders derived from it are
provisional artwork made for RushStudio (© 2026 Rushverse, GPL-3.0 with the
rest of the work). Replace them with official Rushverse artwork when
available.
