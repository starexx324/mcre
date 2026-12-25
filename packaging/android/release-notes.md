## Minecraft Rust v26.3_0.1.3

### Highlights
- **Native Android Touch HUD (`touch_hud.rs` + `ControlsOverlayView`):**
  - Controls now render natively above Vulkan using the system font (`sans-serif`), smooth vector shapes, and optional custom PNG images — no double-drawn background buttons during editing.
  - Added **5px background blur** on Android 12+ behind the translucent 60% `#333333` Control Editor backdrop.
  - Dragging selected (or unselected) controls works directly while the sidebar is open, with live `X`/`Y` coordinate updates.
  - Removed the toggle border ring — toggled buttons simply stay highlighted while active.
  - Added **Aim** button toggle (`"am": 1`) so you can hold a button (e.g. bow / block bridging) and drag the same finger to look around simultaneously.
- **Overhauled Joystick (MCPE / Horizon-Android behavior):**
  - Switched to true smooth analog `PadState` movement matching `GoyDevv/Horizon-Android` (`touch.rs`) while keeping your custom texture/background.
  - Fixed **Auto Sprint** with joystick — sprinting activates cleanly when pushing past the outer circle edge and stops immediately when pulling back inside.
  - Added **Floating** joystick toggle (`"ft": 1`) — hidden when unused; drag anywhere on the left half to move.
  - **Forward Lock** now requires a deliberate hard upward push past the joystick edge.
- **Cleaner Key Tokens & Defaults:**
  - Removed the `KEY_` prefix from mappings and `controls/default.json`, while remaining backwards-compatible with both prefixed (`KEY_W`) and unprefixed (`W`) names.
  - Added **"Fetch default"** in the Control Editor context menu (and silent first-launch fetch from `starexx324/mcre`).
- **Pure Vanilla Options & Menus:**
  - Converted the **Controller Radial Menu**, **Radial Action Picker**, and **Pack Options** screens from the custom shell to standard Vanilla Options Menu widgets.
  - Applied `GoyDevv/Horizon-Android`'s **Video Settings** and **Control Settings** layouts (no ghost buttons; `Shaders...` and `Customize Controls...` fill the slots).
  - Moved **Virtual mouse sensitivity** & **Virtual mouse scale** together into **Mouse Settings**.
  - Renamed `More (...) button` to **`Quick Keys`**.
- **Fixes & Releases:**
  - Fixed **Login / Add Profile**: restored `Add profile` and `Back` on first launch, and fixed `Back` to return to **Choose an account type** instead of **Accounts**.
  - Removed Android Screenshot Detection (fixes crash on capture).
  - Fixed the in-app **Update Checker** (`starling_releases.rs`) to point at `starexx324/mcre`, parse `v26.3_0.1.3`-style tags, and match `minecraft-rust-v{version}_{abi}.apk` for all future updates (`0.1.4+`).
  - Published for **all 4 ABIs**: `arm64-v8a`, `armeabi-v7a`, `x86_64`, and `x86`.

---
Not affiliated with Mojang or Microsoft. Based on Horizon (MIT).
