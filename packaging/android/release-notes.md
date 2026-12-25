## RTLauncher v0.1010

### Changes
- **Removed Monocraft from the App UI:**
  - Removed bundled `Monocraft.ttf`, `Monocraft-SemiBold.ttf`, and `Monocraft-Bold.ttf` (and `LICENSE-Monocraft.txt`) from `crates/horizon-theme/fonts/` and stopped packaging them in the APK.
  - Switched internal UI theme fonts (`android_control_theme.rs`, `horizon_look.rs`, `ui_theme.rs`) to **Geist / Geist Mono**.
  - Switched Android dialog & restart screen fonts (`Md2Dialog.java`, `LauncherActivity.java`) to system `sans-serif` / `sans-serif-medium`.
- **MD2 Dialogs Everywhere:**
  - Converted all 6 remaining raw dark `AlertDialog.Builder` dialogs in `ControlEditorActivity` (background image pickers, key mapping picker, HEX color picker, Load map, and Save map) to `Md2Dialog.dark` / `Md2Dialog.showDark` with consistent Material 2 styling and `#F0323E` action buttons (while keeping click sounds muted in the editor).
- **Minor Version Bump:**
  - Bumped to **`v0.1010`** (`VERSION_CODE = 20`) under the `v0.1{major}{minor}{fix}` scheme, built for **all 4 ABIs** (`arm64-v8a`, `armeabi-v7a`, `x86_64`, `x86`) with the same release signing key.

> **Note:** In-game Minecraft fonts are unchanged.

---
Not affiliated with Mojang or Microsoft. Based on Horizon (MIT).
