# Building RushStudio for iPhone and iPad

**Status:** the iOS sources are rebranded (bundle id `com.rushverse.rushstudio`,
product name and display name `RushStudio`, document type UTIs, app icon,
launch background). **No IPA has been built from this tree yet.** Building needs
macOS with Xcode, or the Linux iOS-SDK route described in
[`tools/ios/README.md`](../tools/ios/README.md). Neither was available while this
was written. Everything below is upstream's working pipeline with the
RushStudio names applied.

## Option A: macOS + Xcode (recommended)

Prerequisites: Xcode 15+, [XcodeGen](https://github.com/yonaskolb/XcodeGen)
(`brew install xcodegen`), Rust 1.95+.

```sh
rustup target add aarch64-apple-ios aarch64-apple-ios-sim
tools/ios/bundle.sh          # device build -> target/ios/rushstudio-<version>-ios.ipa (unsigned, ad-hoc)
tools/ios/bundle.sh --sim    # Simulator build -> target/ios/RushStudio-sim.app
xcrun simctl install booted target/ios/RushStudio-sim.app
xcrun simctl launch booted com.rushverse.rushstudio
```

The script builds `crates/rustudio-ios` as a static library
(`librustudio_ios.a`; the internal crate name is kept), generates
`RushStudio.xcodeproj` from `tools/ios/project.yml`, builds it with
`CODE_SIGNING_ALLOWED=NO`, then ad-hoc signs and zips `Payload/RushStudio.app`.

## Option B: Linux with an iOS SDK

See [`tools/ios/README.md`](../tools/ios/README.md): `./tools/ios/bundle-linux.sh`
produces `target/ios-linux/RushStudio-<version>-ios-arm64-unsigned.ipa`.

## Signing and installing

- **Your own devices (free Apple ID):** sideload the unsigned/ad-hoc IPA with
  AltStore, SideStore or Sideloadly (they re-sign with your Apple ID; apps
  expire after 7 days).
- **TestFlight / App Store:** you need an Apple Developer Program membership
  and a distribution certificate and provisioning profile for
  `com.rushverse.rushstudio`. Open the generated project in Xcode, set your
  team, enable signing and archive. Never commit certificates or profiles to
  the repository.

## Before the App Store: read this

1. **GPL-3.0 vs. App Store terms.** RushStudio is GPL-3.0 (inherited from
   Rustudio). The App Store's usage rules add restrictions that GPL
   section 10 forbids. Most GPL projects avoid the App Store for this reason
   (VLC was pulled in 2011 over it). Get legal advice before you submit.
   Sideloading and TestFlight carry less of this risk, but it isn't zero.
2. **Executable code (Guideline 2.5.2).** RushStudio runs user-authored Luau
   in an interpreter (no JIT, which iOS forbids anyway). Apple allows that in
   educational and creative contexts, but it's at the reviewer's discretion.
   Describe it plainly in review notes.
3. **Trademarks / unofficial status.** Keep "Roblox" out of the app name and
   icon. Use the unofficial-product disclaimer (already in About and the
   README).
4. **Sign-in.** Upstream's session is Roblox's Quick Login web session, not
   OAuth. Plan a move to registered Open Cloud OAuth before store
   distribution (KNOWN_LIMITATIONS.md).

## Minimum iOS version

`project.yml` targets iOS 15.0. Upstream's README says 16+. Treat 16 as the
tested minimum until RushStudio has been run on device.

## What's iOS-specific in the code

- `crates/rustudio-core/src/ios_ffi.rs`: safe areas, keyboard, haptics,
  Files and Share Sheet, Keychain-backed session storage via the `keyring` crate.
- `tools/ios/Sources/IosBridge.swift`: the UIKit host. Its Swift classes keep
  the internal `Rustudio*` names, which are referenced from Rust and never
  shown to users.
