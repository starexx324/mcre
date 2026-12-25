# RTLauncher

A native Rust Android client for **Minecraft: Java Edition 26.3**.

RTLauncher compiles directly to Android machine code with Vulkan rendering, supports Iris/OptiFine shader packs (including Complementary, BSL, MakeUp, Photon, and Bliss), and ships with a native Android touch HUD, control editor, and gamepad support.

## Specs
- **Game version:** Minecraft: Java Edition 26.3
- **Package ID:** `live.starexx`
- **Platform:** Android 8.0+ (API 26)
- **Architectures:** `arm64-v8a` (primary), `armeabi-v7a`, `x86_64`, `x86`
- **Graphics:** Vulkan required on `arm64-v8a`; optional on other ABIs (OpenGL ES selectable in Telemetry)
- **Runtime:** Native Rust during gameplay (a temporary Java 25 runtime is downloaded once during first-run setup to prepare assets)
- **Storage:** About 1.5–2 GB free
- **Accounts:** Microsoft (required for official game file downloads and online-mode servers), Ely.by, and offline profiles

## Features
- **Singleplayer & Multiplayer:** vanilla save format, world generation, mobs, villagers, raids, redstone, commands, and automatic upgrades for 1.8–26.2 worlds.
- **Shader Packs:** load Iris/OptiFine packs from shared storage with per-pack options, resolution, and FPS limit controls.
- **Touch Controls & Editor:** native Android overlay (`ControlsOverlayView`) above Vulkan with a dedicated editor (`ControlEditorActivity`) for moving, resizing, styling, custom images, raw key bindings, fixed or floating joysticks with auto-sprint and forward lock, an `Aim` hold-and-look toggle, and JSON presets (`controls/default.json`).
- **Controllers:** USB and Bluetooth gamepad support with customizable bindings and vanilla-style controller/radial menus.
- **Resource Packs, Skins & Capes:** loaded from shared storage; classic and slim skins/capes in the wardrobe.
- **Material 2 Dialogs:** consistent `Md2Dialog` styling across Android UI dialogs (no bundled Monocraft font).

## Version Scheme
`v0.1{major}{minor}{fix}` (prefix `0.1`, no separator between major, minor, and fix — e.g. `v0.1000`, `v0.1010`, `v0.1020`).

## Build from Source
Requires Rust (pinned via `tools/ci/rustup_install.sh`), `cargo-ndk` (`3.5.4` in CI), Android SDK (`build-tools;35.0.0`, `platforms;android-36`), NDK `28.2.13676358`, JDK 25, and Python 3.10+.

```bash
git clone https://github.com/starexx324/mcre.git
cd mcre
python3 packaging/android/build_apk.py
```

APK output format: `target/android/rtlauncher-v<VERSION_NAME>_<ABI>.apk`.

## Project Layout
See [`AGENTS/index.md`](AGENTS/index.md) and [`AGENTS/tree.md`](AGENTS/tree.md) for architecture notes and the directory map.

## Attribution & License
- **RTLauncher** modifications and maintenance by **Ankit Mehta** (`starexx324`).
- **Starling** (upstream Android port, co-founded by JuanLuci and Vasysik, and contributors): **PolyForm Shield + Starling Additional Terms 1.0** (see [`LICENSE`](LICENSE)).
- **Horizon** (upstream Minecraft: Java Edition engine in Rust by Ludovic Marie and contributors): **MIT License**.

> Not an official Minecraft product. Not approved by or associated with Mojang or Microsoft. RTLauncher contains no Minecraft code, assets, or data.
