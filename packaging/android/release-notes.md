## RTLauncher v0.1000

### Full Rebrand & New Versioning
- **App Name:** Renamed **Minecraft Rust** → **RTLauncher**.
- **Package Name:** Changed `com.starexx.minecraft` → **`live.starexx.rt`** (`live/starexx/rt`), signed with the **same release signing key**.
- **Internal Rename:** Replaced all `Starling` / `starling` crates, modules, lang keys, resource namespaces, and tooling with **`Starexx` / `starexx`** (`starexx-account`, `starexx-catalog`, `game/starexx`, `starexx_mod_api`, `starexx_releases`, `starexx_store`, `starexx.*`, `starexx:`).
- **New Version Scheme:** `v0.1{major}{minor}{fix}` (prefix `0.1`, no separator between major/minor/fix), starting at **`v0.1000`** (`VERSION_CODE = 19`).
- **APK Naming:** `rtlauncher-v0.1000_{abi}.apk` for **all 4 ABIs** (`arm64-v8a`, `armeabi-v7a`, `x86_64`, `x86`).
- **In-App Updater:** Checks `starexx324/mcre` releases and matches `rtlauncher-v{version}_{abi}.apk` for automatic alerts on `v0.1001+`.

### Included from v26.3_0.1.3
- Native Android Touch HUD (`touch_hud.rs` + `ControlsOverlayView`) using system font, no double-drawn controls during editing, live X/Y dragging, and 5px Android 12+ editor backdrop blur.
- Overhauled MCPE/Horizon-Android analog joystick with fixed Auto Sprint, hard-push Forward Lock, and optional Floating mode (`"ft": 1`).
- **Aim** button toggle (`"am": 1`) to hold a button and drag the same finger to look around simultaneously.
- Pure Vanilla Options Menu across Controller Radial Menu, Radial Action Picker, and Pack Options (`Quick Keys` rename, `GoyDevv/Horizon-Android` Video & Control Settings layouts).

> **Note:** Because the Android package changed from `com.starexx.minecraft` to `live.starexx.rt`, Android installs **RTLauncher** as a fresh app (your shared storage files stay safe, and legacy folders migrate automatically).

---
Not affiliated with Mojang or Microsoft. Based on Horizon (MIT).
