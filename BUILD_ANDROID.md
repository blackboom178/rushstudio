# Building RushStudio for Android

Package `com.rushverse.rushstudio` · min SDK 28 (Android 9) · target SDK 35 ·
ABIs arm64-v8a (main), armeabi-v7a, x86_64 (emulators/Chromebooks).

The build does not use Gradle. `tools/android/build-apk.sh` cross-compiles
the Rust `cdylib` (`crates/rustudio-android` → `librustudio_android.so`),
compiles the Java host (`tools/android/java/com/rushverse/rushstudio/`) with
`javac` + `d8`, packages it with `aapt2`, then aligns and signs it.

## Requirements

| Tool | Version used |
|---|---|
| Rust | 1.95+ (built with 1.97.0) + `rustup target add aarch64-linux-android` |
| Android SDK | platform `android-35`, build-tools `35.0.0` |
| Android NDK | r27c (`ndk;27.2.12479018`) |
| JDK | 17+ (`javac --release 11` is used; JDK 21 also works) |
| Host OS | Linux or macOS (bash). On **Windows use WSL2** (Ubuntu) |

### Getting the SDK without Android Studio (Linux / WSL2)

```sh
sudo apt install openjdk-17-jdk-headless unzip
mkdir -p ~/Android/Sdk/cmdline-tools && cd ~/Android/Sdk/cmdline-tools
curl -LO https://dl.google.com/android/repository/commandlinetools-linux-13114758_latest.zip
unzip commandlinetools-linux-*_latest.zip && mv cmdline-tools latest
yes | ./latest/bin/sdkmanager --sdk_root=$HOME/Android/Sdk \
    "platforms;android-35" "build-tools;35.0.0" "ndk;27.2.12479018"
export ANDROID_SDK_ROOT=$HOME/Android/Sdk
rustup target add aarch64-linux-android
```

## Build

```sh
# Fast build for testing on devices (no LTO, parallel codegen):
tools/android/build-apk.sh --arm64 --profile release-android-fast
# Optimised build for distribution (thin LTO, single codegen unit; much slower):
tools/android/build-apk.sh --arm64
# Other ABIs:
tools/android/build-apk.sh --arm32
tools/android/build-apk.sh --x86_64       # emulator
tools/android/build-apk.sh --universal    # arm64 + x86_64
```

Output: `target/android/rushstudio-<version>-<abi>.apk`

Install on a phone with USB debugging on:

```sh
adb install -r target/android/rushstudio-0.11.2-arm64-v8a.apk
adb logcat -s RushStudioActivity Rustudio   # logs (the native log tag kept its upstream name)
```

## Signing

With no key configured, the script creates and uses a **test key**
(`~/.android/debug.keystore`). Never hand out an app signed with it: it doesn't
install over the real one.

The real key was made on 2026-12-24 and lives outside this repository, in a
folder with `rushstudio-release.keystore`, `password.txt` and
`rushstudio.lineage`:

```sh
export ANDROID_RELEASE_KEYS=/secure/path/signing/release
tools/android/build-apk.sh --arm64
```

- Everyone who holds that folder can make updates that phones accept as
  RushStudio. Keep it private and keep a second copy: without it, the app can
  never be updated again under this name.
- Builds up to rush.4 were signed with a test key. `rushstudio.lineage` is that
  key's signed statement that the new one follows it (`apksigner rotate`), so
  the app installs over those builds and keeps their projects. The test key can
  no longer update an app that has the new signature.

## Google Play (AAB)

Google Play requires an Android App Bundle (`.aab`). The Gradle-free script
produces APKs only. To make an AAB, either (a) wrap the same `.so`, Java
sources, manifest and resources in a minimal Gradle `com.android.application`
module, or (b) use `bundletool build-bundle` on a module zip built with
`aapt2 link --proto-format`. Neither is set up yet (KNOWN_LIMITATIONS.md).
Note the GPL-3.0 source obligation for Play releases too.

## What changed from upstream

- Package `io.github.rippelz.rustudio` → `com.rushverse.rushstudio`.
  Activity `RushStudioActivity`. JNI exports renamed to match
  (`Java_com_rushverse_rushstudio_RushStudioActivity_*`).
- Label "RushStudio"; launcher icons at the proper densities.
- `REQUEST_INSTALL_PACKAGES` removed (the in-app updater is disabled).
- Keep-alive notification channel and text rebranded.

## Result in this environment

See TEST_REPORT.md ("Android build") for the exact command, the outcome and
the APK checksum.
