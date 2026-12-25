# Project Tree — Minecraft Rust (`RTLauncher/android`)

- **GitHub Repository**: `https://github.com/RTLauncher/android` (`main`, Git `sha256` object format)
- **Upstream Base**: `https://github.com/starling-client/starling`
- **Android App**: `com.minecraft.rust` (`Minecraft Rust`, version `1.26.3-0.0.1`)
- **Tracked Files**: 11669 files

## Searching & Inspecting From GitHub (Zero Heavy Local Storage)

```bash
# Search code across GitHub without keeping local build caches (target/)
gh search code --repo RTLauncher/android "draw_mojang_loading"

# Fetch any file directly from GitHub
gh api repos/RTLauncher/android/contents/packaging/android/build_apk.py --jq '.content' | base64 -d

# Monitor CI APK builds and download GitHub Releases
gh run list -R RTLauncher/android --limit 10
gh release list -R RTLauncher/android

# Lightweight blobless shallow clone if editing locally
git clone --filter=blob:none --depth=1 https://github.com/RTLauncher/android.git
```

## Top-Level Structure

```text
android/
├── .cargo/ (1 file)
├── .claude/ (1 file)
├── .dockerignore
├── .gitattributes
├── .githooks/ (2 files)
├── .github/ (24 files)
├── .gitignore
├── AGENTS.md
├── CLAUDE.md
├── CONTRIBUTING.md
├── Cargo.lock
├── Cargo.toml
├── GOVERNANCE.md
├── LICENSE
├── LICENSES/ (2 files)
├── PLAN.md
├── PROJECT_TREE.md
├── README.md
├── ROADMAP.md
├── SYNC.md
├── THIRD_PARTY_NOTICES.md
├── benchmarks/ (71 files)
├── clippy.toml
├── crates/ (7443 files)
├── docs/ (479 files)
├── flake.lock
├── flake.nix
├── launcher/ (416 files)
├── licenses/ (2 files)
├── mods/ (416 files)
├── native-mods/ (9 files)
├── nix/ (8 files)
├── packaging/ (126 files)
├── research-lock.json
├── roadmap/ (5 files)
├── tests/ (293 files)
├── third_party/ (529 files)
├── tools/ (1817 files)
├── xtask/ (5 files)
```

## GitHub Workflows (`.github/workflows/`)

- `.github/workflows/android-sdk.yml`
- `.github/workflows/android.yml`
- `.github/workflows/cancel-on-close.yml`
- `.github/workflows/ci.yml`
- `.github/workflows/claim-command.yml`
- `.github/workflows/hnmod-compat.yml`
- `.github/workflows/mod-registry.yml`
- `.github/workflows/mojang-republish.yml`
- `.github/workflows/native-mods.yml`
- `.github/workflows/overlap-note.yml`
- `.github/workflows/pack-bench.yml`
- `.github/workflows/parity-main.yml`
- `.github/workflows/pr-labels.yml`
- `.github/workflows/sync-check.yml`

## Android Packaging & Assets (`packaging/`)

- `packaging/PLAY.txt`
- `packaging/android/` (38 files)
- `packaging/executable_link.rs`
- `packaging/fork-launcher-release-notes.md`
- `packaging/icons/` (22 files)
- `packaging/linux/` (3 files)
- `packaging/macos/` (8 files)
- `packaging/server/` (10 files)
- `packaging/shaderpacks/` (39 files)
- `packaging/touch/` (1 files)
- `packaging/windows/` (2 files)
- Key files in `packaging/android/`: `AndroidManifest.xml`, `bedrock-controls.json`, `build-server.txt`, `build_apk.py`, `mod_build_gateway.py`, `mod_build_once.py`, `mod_build_sandbox.sh`, `mod_build_server.py`, `native-hooks-0.8.json`, `native_build.sh`, `native_mixins_source.py`, `native_mod_adapt.py`, `native_mod_permissions.py`, `release-notes.md`, `release_assets.py`

## Crates (`crates/`)

- **`crates/cargo-horizon-mod`** (40 files): `bounded.rs`, `check.rs`, `inject.rs`, `inject_sync.rs`, `inject_update.rs`, `internals.rs`, `jar.rs`, `layouts.rs`, `main.rs`, `registry.rs`, `sdk_cmds.rs`, `sdk_fetch.rs`, `sdk_fetch/`, `uses_table.rs`, `wasm.rs`, `wasm/`
- **`crates/horizon-addresses`** (2 files): `lib.rs`
- **`crates/horizon-android`** (1 files): (root crate files)
- **`crates/horizon-anticheat`** (4 files): `combat.rs`, `lib.rs`, `timer.rs`
- **`crates/horizon-assets`** (38 files): dirs include `bake/`, `blockstate/`, `item_model/`
- **`crates/horizon-bench`** (4 files): `compare.rs`, `hardware.rs`, `lib.rs`
- **`crates/horizon-bots`** (2 files): `main.rs`
- **`crates/horizon-chat-filter`** (5 files): `lib.rs`, `normalise.rs`, `tests.rs`
- **`crates/horizon-client`** (2911 files): dirs include `advancements/`, `api_text/`, `bin/`, `cauldron/`, `client_perf/`, `crafting/`, `diagnostics/`, `entities/`, `entity_nbt/`, `entry/`, `game/`, `ha_launcher/`, `health/`, `item_render/`, `item_sync/`, `join_seq/`, `lan/`, `lod_net/`, `menu/`, `merchant/` (+18 dirs)
- **`crates/horizon-client-core`** (25 files): `src/` modules include `block_entity_nbt.rs`, `block_entity_types.rs`, `bossbar.rs`, `component.rs`, `fastutil_order.rs`, `gamerules.rs`, `identifier.rs`, `key_display.rs`, `lang.rs`, `lib.rs`, `nbt_path.rs`, `nbt_value.rs`, `particle_type.rs`, `pattern.rs`, `potions.rs` (+8 files)
- **`crates/horizon-client-input`** (22 files): dirs include `gamepad/`
- **`crates/horizon-client-lib`** (2 files): (root crate files)
- **`crates/horizon-client-render`** (536 files): dirs include `android_controls/`, `android_runtime/`, `api_context/`, `bidi/`, `block_entities/`, `chunk/`, `core_shader/`, `datapack/`, `environment/`, `gfx/`, `hud/`, `hud_kit/`, `jei_recipes/`, `lod/`, `mesher/`, `models/`, `options_ui/`, `pack_formats/`, `pack_options_ui/`, `packs/` (+10 dirs)
- **`crates/horizon-command`** (21 files): dirs include `codec/`
- **`crates/horizon-core`** (97 files): dirs include `bin/`, `biome/`, `carving/`, `density/`, `geometry/`, `jmath/`, `noise/`, `position/`, `random/`, `ticks/`
- **`crates/horizon-cosmetics`** (17 files): `account.rs`, `emote.rs`, `feed.rs`, `fetch.rs`, `fetch_tests.rs`, `follow.rs`, `fx.rs`, `item.rs`, `lib.rs`, `mark.rs`, `pose.rs`, `prefs.rs`, `preview.rs`, `trail.rs`, `viewer.rs`
- **`crates/horizon-discord`** (2 files): `lib.rs`
- **`crates/horizon-dualsense`** (7 files): `device.rs`, `haptics.rs`, `haptics_stub.rs`, `lib.rs`, `trigger.rs`
- **`crates/horizon-engine-slots`** (4 files): `lib.rs`, `platform.rs`
- **`crates/horizon-friends`** (14 files): `code.rs`, `crypto.rs`, `direct.rs`, `game.rs`, `guest.rs`, `host.rs`, `invite.rs`, `lib.rs`, `portmap.rs`, `reach.rs`, `session.rs`, `stun.rs`, `wire.rs`
- **`crates/horizon-game`** (8 files): `lib.rs`, `main.rs`
- **`crates/horizon-game-discovery`** (3 files): `lib.rs`
- **`crates/horizon-guest-stack`** (3 files): `guest_stack_constants.rs`, `lib.rs`
- **`crates/horizon-hdr`** (3 files): `lib.rs`, `wayland.rs`
- **`crates/horizon-heartbeat`** (2 files): `lib.rs`
- **`crates/horizon-hooks`** (10 files): `hud.rs`, `lang.rs`, `lib.rs`, `pages.rs`, `perf.rs`, `players.rs`, `registry.rs`, `settings.rs`, `tunnel.rs`
- **`crates/horizon-hot-paths-game`** (2 files): `main.rs`
- **`crates/horizon-internals`** (2 files): `lib.rs`
- **`crates/horizon-items`** (46 files): dirs include `blocks/`, `enchant/`, `item_data/`, `properties/`
- **`crates/horizon-java-properties`** (2 files): `lib.rs`
- **`crates/horizon-mcp`** (2 files): `lib.rs`
- **`crates/horizon-mod-api`** (161 files): `__private.rs`, `content/`, `equip_reads.rs`, `fluid_state.rs`, `lib.rs`, `load_state.rs`, `parts/`, `profiler.rs`, `profiler/`, `testing.rs`, `wire/`
- **`crates/horizon-mod-api-gen`** (284 files): dirs include `bin/`, `build/`, `catalog/`, `dispatch/`, `functions/`, `host/`, `parts/`, `surface/`, `wire/`
- **`crates/horizon-mod-api-macros`** (5 files): `lib.rs`, `payload.rs`, `point.rs`, `wire.rs`
- **`crates/horizon-mod-deps`** (2 files): `lib.rs`
- **`crates/horizon-mod-dimension-game`** (3 files): `main.rs`
- **`crates/horizon-mod-host`** (8 files): `lib.rs`, `loading.rs`, `native_libraries.rs`
- **`crates/horizon-mod-package`** (78 files): dirs include `content/`, `dependencies/`, `holder/`, `index/`, `install_lock/`, `local_control/`, `manifest/`, `output/`, `runtime_leases/`, `sdk/`, `selection/`
- **`crates/horizon-mod-point-emit`** (2 files): `lib.rs`
- **`crates/horizon-mod-point-shape`** (9 files): `build_data.rs`, `lib.rs`
- **`crates/horizon-mod-points`** (12 files): `guest.rs`, `lib.rs`, `registry.rs`
- **`crates/horizon-mod-registry`** (13 files): `archive.rs`, `github.rs`, `lib.rs`, `main.rs`, `page.rs`, `ratings.rs`
- **`crates/horizon-mod-render`** (4 files): `lib.rs`, `render.rs`
- **`crates/horizon-mod-runtime`** (19 files): `attachments.rs`, `attachments/`, `block_definitions.rs`, `block_entities.rs`, `byte_channel.rs`, `capability_generations.rs`, `dispatch_failures.rs`, `lib.rs`, `registry_keys.rs`, `subscribers.rs`, `water_tickets.rs`
- **`crates/horizon-mod-source`** (5 files): `lib.rs`, `mod_uses.rs`, `modules.rs`, `wire_types.rs`
- **`crates/horizon-mod-surface`** (15 files): `child.rs`, `counterexamples_tests.rs`, `diff.rs`, `diff_tests.rs`, `lib.rs`, `records.rs`, `scan.rs`, `scan_tests.rs`, `shape.rs`, `shape_tests.rs`, `syntax.rs`, `tests.rs`, `uses.rs`, `uses_tests.rs`
- **`crates/horizon-mod-vocab`** (1335 files): dirs include `__private/`, `attachment_queries/`, `block/`, `client/`, `command/`, `content/`, `entity/`, `exports/`, `hooks/`, `host/`, `item/`, `parts/`, `payload/`, `state_predicate/`, `testing/`, `text/`, `wire/`, `world/`
- **`crates/horizon-mod-wasm`** (183 files): `src/` modules include `compile_budget.rs`, `compile_budget_tests.rs`, `compile_child.rs`, `copy_probe.rs`, `equip_scope_tests.rs`, `fixture.rs`, `lib.rs`, `link.rs`, `module_cache.rs`, `module_cache_gate_tests.rs`, `module_cache_tests.rs`, `points.rs`, `prepared.rs`, `registration_capabilities.rs`, `runtime.rs` (+4 files)
- **`crates/horizon-narrator`** (9 files): `lib.rs`, `screen.rs`, `speech.rs`, `speech/`
- **`crates/horizon-official`** (4 files): `lib.rs`, `main.rs`
- **`crates/horizon-official-servers`** (2 files): `lib.rs`
- **`crates/horizon-optifine`** (27 files): `blink.rs`, `cem/`, `cit.rs`, `color.rs`, `ctm.rs`, `ctm/`, `emissive.rs`, `fusion.rs`, `fusion/`, `lib.rs`, `matchers.rs`, `paths.rs`, `properties.rs`, `random.rs`, `random_textures.rs`, `resource_tests.rs`, `sky.rs`
- **`crates/horizon-perf`** (148 files): dirs include `cli/`, `export/`, `mcp/`, `query/`, `summary/`
- **`crates/horizon-perf-format`** (27 files): `brief.rs`, `counters.rs`, `files.rs`, `health.rs`, `lib.rs`, `merge.rs`, `slow.rs`, `strings.rs`, `timing.rs`, `writer.rs`
- **`crates/horizon-perf-share`** (5 files): `lib.rs`, `local.rs`, `share.rs`
- **`crates/horizon-platform`** (2 files): `lib.rs`
- **`crates/horizon-polytone`** (17 files): `attributes.rs`, `colors.rs`, `creative_tabs.rs`, `expr/`, `lib.rs`, `modifiers.rs`, `pack.rs`, `particles.rs`, `sprites.rs`, `target.rs`
- **`crates/horizon-port-pack`** (39 files): dirs include `legacy_structure_mods/`, `resourcepacks/`, `upgrade/`, `zip_intake/`
- **`crates/horizon-prepare`** (19 files): `artifacts.rs`, `check.rs`, `exporters.rs`, `files.rs`, `inventory.rs`, `java.rs`, `launch_api.rs`, `lib.rs`, `main.rs`, `pool.rs`, `pyjson.rs`, `sounds.rs`, `survival.rs`, `worker.rs`
- **`crates/horizon-protocol`** (133 files): dirs include `adapter/`, `connection/`, `crypto/`, `frame/`, `item/`, `packets/`, `payload_negotiation/`, `resolver/`
- **`crates/horizon-relay`** (13 files): `lib.rs`, `limits.rs`, `main.rs`
- **`crates/horizon-release-sign`** (10 files): `lib.rs`, `main.rs`, `native_build.rs`
- **`crates/horizon-server`** (46 files): dirs include `prune/`
- **`crates/horizon-server-files`** (14 files): `biome_regions.rs`, `chat_guard.rs`, `durable.rs`, `duration.rs`, `eula.rs`, `json.rs`, `lib.rs`, `private_file.rs`, `profiles.rs`, `properties.rs`, `user_cache.rs`, `user_lists.rs`
- **`crates/horizon-server-launch`** (5 files): `config.rs`, `install.rs`, `lib.rs`, `prune.rs`
- **`crates/horizon-shader-api`** (47 files): `bin/`, `check.rs`, `inputs.rs`, `lib.rs`, `manifest.rs`, `package.rs`, `reference.rs`, `stages.rs`
- **`crates/horizon-shaders`** (77 files): dirs include `post/`, `translate/`
- **`crates/horizon-system`** (3 files): `lib.rs`, `scrub.rs`
- **`crates/horizon-telemetry`** (10 files): `batch.rs`, `consent.rs`, `lib.rs`, `live.rs`, `outbox.rs`, `payload.rs`, `server_status.rs`, `upload.rs`
- **`crates/horizon-telemetry-server`** (27 files): `classes.rs`, `export.rs`, `game_report.rs`, `github.rs`, `history.rs`, `hub.rs`, `intake.rs`, `lib.rs`, `live.rs`, `main.rs`, `store.rs`, `summary.rs`
- **`crates/horizon-theme`** (105 files): `glass.rs`, `lib.rs`, `night.rs`
- **`crates/horizon-threads`** (30 files): dirs include `heap_sample/`, `profile/`, `sampler/`, `work/`
- **`crates/horizon-world`** (634 files): dirs include `attributes/`, `bin/`, `carrier/`, `damage_source/`, `datafix/`, `level/`, `loot/`, `native_load_context/`, `registry/`, `worldgen/`
- **`crates/starling-account`** (9 files): `ely.rs`, `files.rs`, `files/`, `java.rs`, `lib.rs`, `profiles.rs`, `skins.rs`, `tests.rs`
- **`crates/starling-catalog`** (6 files): `launcher/`, `lib.rs`, `list.rs`

## Key Client Subdirectories & Modified Files (`crates/horizon-client/`)

- `src/` subdirectories: `advancements/` (1), `api_text/` (1), `bin/` (4), `cauldron/` (2), `client_perf/` (2), `crafting/` (50), `diagnostics/` (1), `entities/` (10), `entity_nbt/` (11), `entry/` (2), `game/` (1747), `ha_launcher/` (42), `health/` (5), `item_render/` (8), `item_sync/` (2), `join_seq/` (7), `lan/` (87), `lod_net/` (2), `menu/` (23), `merchant/` (1), `mobs/` (189), `mod_content/` (5), `mod_registry/` (1), `motion/` (8), `multiplayer/` (1), `net/` (5), `perf_net/` (1), `raw_payloads/` (13), `realms/` (6), `recipe_book/` (24), `recipe_book_screen/` (1), `save/` (22), `server_packs/` (1), `server_perf/` (8), `stations/` (1), `studio/` (9), `title/` (23), `vanillagen/` (5)

- `crates/horizon-android/Cargo.toml`
- `crates/horizon-client/src/android.rs`
- `crates/horizon-client/src/android_lib.rs`
- `crates/horizon-client/src/android_control_ui.rs`
- `crates/horizon-client/src/android_control_theme.rs`
- `crates/horizon-client/src/android_control_text.rs`
- `crates/horizon-client/src/accounts.rs`
- `crates/horizon-client/src/game.rs`
- `crates/horizon-client/src/platform.rs`
- `crates/horizon-client/src/preparer.rs`
- `crates/horizon-client/src/starling_store.rs`
- `crates/horizon-client/src/title.rs`
- `crates/horizon-client/src/title/draw.rs`
- `crates/horizon-client/src/title/account.rs`
- `crates/horizon-client/src/title/preset_buttons.rs`
- `crates/horizon-client/src/ui_theme.rs`
- `crates/horizon-client/src/game/runtime/loading_screen.rs`
- `crates/horizon-client/src/game/interface/options.rs`
- `crates/horizon-client/src/game/interface/startup_menu.rs`
- `crates/horizon-client/src/game/starling/setup/mod.rs`
- `crates/horizon-client/src/game/starling/setup/onboarding.rs`
- `crates/horizon-client/src/game/starling/native_builds.rs`
- `crates/horizon-client/src/game/starling/own_skin.rs`
- `crates/horizon-client/src/game/starling/touch/mod.rs`
- `crates/horizon-client/src/ha_launcher/mod.rs`
- `crates/horizon-client/src/ha_launcher/launcher_pages.rs`
- `crates/horizon-client-render/src/options_ui.rs`
- `crates/horizon-client-render/src/options_ui/layout.rs`
- `PLAN.md`
- `PROJECT_TREE.md`

## Tools, Native Mods, and Oracle Mods

- `tools/` subdirectories (1045 scripts directly in `tools/`): `tools/android_dylib_toy/` (7), `tools/benchmark-deps/` (3), `tools/ci/` (288), `tools/fixtures/` (43), `tools/fn_replace/` (1), `tools/hotspots/` (10), `tools/join-locate-probe/` (6), `tools/lang_review/` (11), `tools/layering/` (4), `tools/lra-catalog/` (3), `tools/mixins/` (1), `tools/native_dylib_probe/` (7), `tools/pad_glyphs/` (3), `tools/port_map/` (115), `tools/refactors/` (244), `tools/shm-scene/` (3), `tools/starling/` (5), `tools/sync/` (18)
- `native-mods/`: `native-mods/prebuilt.txt` (1), `native-mods/wrench` (8)
- `mods/`: `mods/horizon/src/` (416)
