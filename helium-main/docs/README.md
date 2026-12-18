![Helium Client observatory at night](media/helium/observatory.png)

# Helium documentation

[Get the launcher](../../README.md#download-the-desktop-preview) · [First launch](../launcher/README.md#first-launch) · [Skins and capes](../launcher/README.md#skins-and-capes) · [Settings and controls](../helium/README.md) · [Report a bug](https://github.com/GxpixamoDev/HeliumClient/issues)

## Start here and workflow

- [How Helium is built](how-helium-is-built.md) explains the desktop packages and the two signed update channels.
- [Source map](../README.md) and [architecture](architecture.md) connect player features to the Rust crates that implement them.
- [Building from source](../helium/desktop/README.md#building) covers dependencies and platform packaging.
- [Contribution guide](../CONTRIBUTING.md) and [maintainer responsibilities](../GOVERNANCE.md) describe changes and reviews.
- [Release process](release-flow.md) and [version numbers](versioning.md) distinguish launcher updates from game updates.
- [Project status](../DEVELOPMENT_STATUS.md) and [open issues](https://github.com/GxpixamoDev/HeliumClient/issues) cover the desktop preview.
- [Modding guide](modding/src/introduction.md) and [API index](api/README.md) cover content packs, native extensions and tools.
- [Agents and test profiles](../AGENTS.md), [layers](layers.md) and [forking](forking.md) explain workspace boundaries and compatibility identifiers.
- [Build times](build-times.md) and [scoped source reviews](security-reviews.md) record past engineering checks.

The current game targets **Minecraft Java Edition 26.4**. The engineering archive includes earlier releases, source identifiers and parity measurements for 26.3. Use the [desktop guide](../helium/desktop/README.md) for current installation instructions.

## Client, graphics and features

- [Native client](native-client.md): options, controls, musl Linux installation, the dedicated server, `horizon-ctl` scripting, packaging, architecture.
- [Graphics](graphics.md): the graphics settings screen (pages, search, descriptions), the graphics benchmark and what it measured.
- [HDR and render passes](hdr-passes.md): what a pass on the world's picture (upscaling, anti-aliasing, frame generation, post effects, captures) keeps so HDR works, and how to check it.
- [Controllers](controllers.md): playing with PlayStation, Xbox and Nintendo Switch Pro controllers, Steam Deck built-in controls, analog movement, and the input layer.
- [Extras](extras.md): optional zoom, minimap, FPS and keystroke overlays, dynamic lights and auto-reconnect, all off by default.
- [PvP & HUD](pvp.md): optional client settings for PvP players (custom crosshair, block outline, hit colour, HUD widgets), fair-play boundaries, and why each is off by default.
- [Wardrove](../launcher/README.md#skins-and-capes) covers local skins, official account changes and capes.
- [Play with Friends](play-with-friends.md): invite codes, encrypted tunnels and the relay for sharing a local world without port forwarding.
- [Narrator](narrator.md): vanilla's text-to-speech (Ctrl+B): the voices per platform, how screens record what they narrate, `horizon-ctl narration`, and where it still differs from vanilla.
- [Resource packs](resource-packs.md) documents the supported formats and compatibility checks.
- [Reusing resource-pack overlays](reuse-pack-overlays.md): historical benchmark baseline and notes for the previous materialising overlay loader (superseded by in-place resolution in [resource-packs.md](resource-packs.md)).
- [Realms availability](realms-availability.md): vanilla's check that this client may use Realms, the five results, how a screen reads it (one `Pending`, kept), its caching, and how to test a consumer.
- [Translations](translations.md): language coverage across ~85 languages and human review of machine-written strings.

Use **Right Shift** in a world to open **Helium Settings**. [PvP & HUD](pvp.md) covers overlays and the [player guide](../helium/README.md) covers zoom, controls and Companion.

## Dedicated server

- [Host a server](hosting.md): install `horizon-server`, prepare the game files, first run, `server.toml`, the commands, the web panel, backups, services and Docker; what works today and what doesn't yet.
- [For server owners](owners.md): every `server.properties` key next to its `server.toml` field.
- [A server's levels](server-levels.md): how the dedicated server and single player's server thread tick, save and travel between dimensions.
- [The anticheat](anticheat.md): the dedicated server's own checks, on by default (`combat` and `ground` act, `timer` and `prediction` only log) and set in `server.toml`'s `[anticheat]`: violation levels, setback, alerts, kicks, the log, and how to write a check.
- [The chat filter](chat-filter.md): the dedicated server refuses hate slurs in chat, message commands, signs, anvil names and book titles: the list and its normalising, mutes, temporary bans, `[chat_filter]`.
- [Velocity forwarding](velocity-forwarding.md): the player-information exchange behind a Velocity proxy and how it was checked.
- [Pregeneration](pregeneration.md): `/pregen`, generating, lighting and saving an area ahead of the players.
- [Natural spawning on the parallel tick](parallel-natural-spawning.md): how `HORIZON_PARALLEL_TICK` proposes chunk spawns in parallel and commits them serially.
- [Parallel mob tick](mob-islands.md): reach and acceptance requirements for the opt-in `upstream-parallel-mobs` mob-island loop.
- [Survival multiplayer](smp.md) documents the upstream test server’s native mod.
- [Hosting a server: design](server.md): `horizon-server`, the design and the plan: install, `server.toml`, the CLI, the web panel, backups, services, Docker, and the bot benchmark against vanilla.
- [Server design comparisons](server-next.md) record earlier server tests and optimization proposals.

## Mods, shaders and APIs

- [Helium APIs](api/README.md): every surface other programs build on (mods, shaders, agent control, servers, the launcher, launch, content, data formats), each with its guide, generated reference, stability and changelog, and the [stability and versioning policy](api/stability.md).
- [The modding book](modding/src/introduction.md): content mods (data), WebAssembly mods and native mods (Rust), how to make, install and publish them ([entry page](mods.md)). [Native mods](modding/src/how-to/native-mods.md): how the launcher builds them ([contract & SDK notes](native-mods.md)). [Hook counterparts](../crates/horizon-mod-vocab/src/hooks/): the NeoForge and Fabric catalog conventions.
- [Writing the modding book](modding-book.md): Diátaxis structure, preprocessors, prose rules and wasm fixture checks for contributors to `docs/modding/`.
- [Block pick results](native-block-clone-item.md): how `BlockPart::clone_item_stack` handles creative/middle-click pick results across local and guest paths.
- [Exact-build native dylib probe](native-dylib-probe.md): developer probe checking exact-build dynamic linking against a prebuilt SDK.
- [Shader packs](shaders.md): Helium's own WGSL shader packs, how to make and check one (`horizon-shader`).
- [Upgrading a 26.2 data pack](datapack-upgrade.md): `horizon-port-pack upgrade-datapack` rewrites a 26.2 worldgen pack in 26.3's formats, and how the rewrite is checked against vanilla.
- [Modpacks](modpacks.md): porting whole packs (ATM10 and smaller): import, inventory, carry-over, an agent per mod with a harness against the Java original, coverage, and how "10x" is measured.
- [Agent control](agent-control.md): what AI agents can drive in the launcher and the game, and the design of the control socket, `horizon-ctl` and MCP.
- [horizon-ctl commands](horizon-ctl-commands.md): every command `horizon-ctl` takes, its CLI arguments, and the corresponding MCP tools for driving the game.

## Performance and telemetry

- [Archived client benchmark](benchmark.md) compares the upstream engine with Minecraft 26.3 and a modded Java client.
- [Benchmark report format](benchmark-report.md): the versioned JSON every benchmark writes (game, launcher, `tools/perf_bench.py`) and the local log.
- [Archived server benchmarks](performance/server-vs-vanilla.md) compare earlier releases with vanilla 26.3, Paper and Fabric.
- [Archived Pumpkin comparison](performance/server-vs-pumpkin.md) records the same workload on two Rust servers.
- [Hot-path performance trends](hot-path-trends.md): the dispatch-only job that counts instructions and allocations of the tick, commands, chunk saving and mod dispatch on fixed workloads, and how to compare two runs.
- [Memory](memory.md): what holds the game's memory (`horizon-ctl memory`, the `alloc-census` heap census and its measured cost, resident memory in benchmark reports, heap profilers on probes).
- [Performance platform (Spec P)](perf-platform.md): design for the `.hzperf` capture format, the `horizon-perf` dev tool and the web viewer.
- [JFR analysis for Java comparisons](profiling.md): profiling vanilla Java runs with Java Flight Recorder when comparing hot paths.
- [Upstream data collection design](telemetry.md) explains the inherited telemetry interfaces and their consent settings.

## Launcher and platforms

- [Launcher walkthrough](../launcher/README.md) covers first launch, Wardrove, game versions and updates. [Launcher tools](launcher-tools.md) covers scripting and diagnostics.
- [Launcher commands](launcher-commands.md): every command of `horizon-launcher`, CLI arguments, and the tools `horizon-launcher mcp` offers for driving launcher actions.
- [Moving launcher data](launcher-data-location.md): moving launcher data, worlds and build caches to another drive (including spaces and Unicode paths on Windows).
- [The launcher's mod browser](mod-browser.md): searching Modrinth and the upstream mod registry for mods, modpacks, resource packs and shader packs, compatibility checks before install, and checksum verification.
- [Launcher resource preparation](launcher-preparation.md): compiling Java exporter classes into release bundles, verifying local Minecraft assets against `research-lock.json`, and multi-lane export workflows.
- [Microsoft account sign-in](microsoft-account.md): signing players in with their Microsoft account in the launcher, joining online-mode servers, the owner gate, and the OAuth device-code flow.
- [Nix and NixOS](nix.md): the flake's packages: server, engine, prepare, client and launcher, and the `services.horizon-server` NixOS module.
- [Windows allocators](windows-allocators.md): mimalloc defaults, the optional `windows-segment-heap` Cargo feature for Win32 heap APIs, and how to validate the executable manifest.
- [Windows ARM64 source builds](windows-arm64.md) cover experimental targets. The desktop preview for Windows ships for x64.

## Parity

- [Helium compatibility](status.md) links to current issues and explains the earlier 26.3 test coverage.
- [Rust rewrite status](rust-parity.md): detailed subsystem parity log and differential coverage notes.
- [Parity workflow](parity-workflow.md): `tools/parity.py`, the gate, other machines, merging.
- [Port ledger](port-ledger.md): `tools/port_ledger.py`, every vanilla method next to the Rust functions that port it, both ways, with the gaps where a port isn't wired like vanilla.
- [Paper event parity](paper-parity.md): local trace comparisons, scenarios and tolerances against Paper 26.3.
- [Paper and Bukkit porting ledger](paper-ledger.md): mapping of Paper/Bukkit plugin services to Helium native-mod routes and limits.
- [Fabric API mapping ledger](fabric-ledger.md): mapping of Fabric transfer, registry and data APIs onto Helium's NeoForge-shaped parts and hooks.
- [Desktop builds](../../.github/workflows/desktop.yml) list the runners for Helium. [Earlier CI infrastructure](ci-runners.md) documents the upstream test environment.
- Area notes: [block behaviours and ticking](parity/blocks.md), [section meshing](parity/meshing.md), [redstone machines tick by tick](parity/redstone-diff.md), [the same seed in vanilla and Helium](parity/world-compare.md).
- [GPU noise parity](gpu-noise-parity.md): the WGSL Perlin probe, the locked per-adapter FMA contract and its coverage limits.
- [RADV divergence](radv-divergence.md): explicit-FMA tolerance, backend probes and the remaining scope.
- [Density-program IR design](density-ir-design.md): the density-graph export subset, the CPU/GPU lowering plan and representability limits.
- [GPU adapter enablement](gpu-adapter-enablement.md): host inventory, WGPU adapter selection and the device-passthrough blocker.
- [GPU density progress](gpu-noise-parity-progress.md): phases 1–48, measured gates and the resume anchor for the exact-or-off tier.
- [GPU density handoff](session-handoff.md): the short read-first list, the locked contract and the open next step.
- [Version ports](version-ports.md): how a new Minecraft release is detected, diffed against the pinned one and ported, and what stays manual.
- [Reading vanilla](parity-workflow.md#reading-vanilla): the local decompiled sources and bytecode queries the harnesses build on.

## World generation and data

- [World generation](world-generation.md): the pipeline from noise to features. Each stage's vanilla comparison is its harness (`tools/test_<name>_parity.py`); `python3 tools/port_ledger.py where Class.method` finds the Rust port of a vanilla method.
- [World height](world-height.md): each level's shape from its dimension type, data packs' taller levels.
- [World data](world-data.md): chunk storage, palettes, region files.

## Design notes

- [Design system](design-system.md): shared tokens and interface rules for the launcher, website and Helium game overlays.
- [HUD kit](ui-kit.md): the pieces Helium's own HUD overlays share: `Room`, which keeps the controller notice and splitscreen's join strip below the boss bars, and `Plate`, the box behind their text.
- [Linear light for HDR and shader packs](design/hdr-linear-light.md): the proposed shader API 0.2 colour contract and frame format for HDR output.
- [The shader API 0.2 frame](design/shader-api-frame.md): proposed: where a 0.2 pack's stages, post chain and tone curve run, who owns anti-aliasing and coverage, and room for clouds, mods, LabPBR and ray tracing.
- [Live mod reloading](design/mod-hotload.md): loading, enabling and updating mods from inside the game without a restart.
- [Wasm group faults](design/wasm-group-faults.md): what a wasm dependency group does after a trap or an interruption, and how interruption counts guest work.
- [Mod registry v2](design/registry-v2.md): project kinds, metadata, installation locations and the registry rollout.
- [Scoped whole-stack rollback](design/stack-snapshot.md): transaction-scoped, same-place savepoints for internals mods; the real transaction lifetime must be confirmed before implementation, and provider-owned places are initially refused.
