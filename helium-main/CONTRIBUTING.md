# Contributing to Helium Client

Start with the [source map](README.md) and [build guide](helium/desktop/README.md#building). Changes to the desktop launcher, native game and Companion mod have different build and test steps. Include the component and its version in your report.

## Build it

Follow the [desktop instructions](helium/desktop/README.md#building) for your platform. For a smaller change, use the [architecture guide](docs/architecture.md) to find the affected crate and the closest regression test. Use a fresh game directory and a temporary launcher profile for tests.

Keep game files, account data, signing keys and generated resources out of commits. Check the [test environment](AGENTS.md) before running the launcher against a fixture.

## Vanilla first, then better

Helium gets there in two stages. First it plays exactly like vanilla; that is what parity work is for. Then it
improves on vanilla where players gain from it, mostly speed: FPS, TPS, loading, memory.

Wherever vanilla has a feature, vanilla is the specification, down to the order of random calls. "Parity" here means
Helium gives the same results as the pinned 26.4 client and server for the same inputs, checked by a **harness**: a
`tools/test_*_parity.py` script that runs a small Java oracle against the real game and a Rust probe against Helium,
and compares their outputs.

- **Read the vanilla code before writing Helium's.** `tools/rea_vanilla.py` queries the pinned game bytecode:
  `python3 tools/rea_vanilla.py method net.minecraft.world.level.block.DispenserBlock dispenseFrom`.
  Say in your pull request which vanilla classes and methods you followed.
- **Minecraft Java Edition 26.4** is the current compatibility target. Include the reference version in your report when comparing earlier behavior.
- **Ports of vanilla behaviour come with a harness**, new or extended, so the next change can't silently break
  them. [The parity workflow](docs/parity-workflow.md) shows how harnesses run; copy a nearby one. Where vanilla
  has nothing to compare (Helium's own features, performance work, refactors), no harness is needed: one Rust
  test of the changed behaviour, or the numbers before and after.
- **Helium's own features** (the launcher, the new menus) follow [the design system](docs/design-system.md) and are
  off by default wherever they would change the vanilla look.
- **Three layers: engine, platform, Helium.**
  - Vanilla code never depends on the platform (mods, shader packs, HDR, the settings system) or on Helium
    (its settings, desktop integration and optional features).
  - The platform never depends on Helium.
  - Helium uses only the platform, never the engine: keep these boundaries visible in review.

  [docs/layers.md](docs/layers.md) says where a new feature goes; CI checks the dependencies.
- **Everything players run is Rust.** Python and Java are fine for dev tools and harness drivers in `tools/`, never
  for player-facing code.
- **No game files in the repo.** Never commit game files, decompiled source or prepared resources (`.local/`):
  `tools/check_public_tree.py` rejects them (`git config core.hooksPath .githooks` runs it before every commit).
  The pre-push hook checks the full history reachable from the branches and tags being pushed. Run
  `python3 tools/check_public_tree.py --history` to audit the history of all local refs.

### When it doesn't have to be 1:1

Parity is about what players and the vanilla game see, not about copying vanilla's internals. Performance work (a
multithreaded server tick, rendering, chunk loading, memory) doesn't have to keep vanilla's internal order or its
exact random calls. It has to work together with normal Minecraft:

- **Vanilla clients and servers still work with it.** A vanilla 26.4 client plays on a Helium server, Helium joins
  vanilla servers, and saves and worlds open in both, as before.
- **The game still plays the same.** Farms, redstone, mobs and drops work the way players know from vanilla. A
  difference may only show where no player can rely on it, such as which of two mobs ticks first or exactly which
  random number a mob gets.
- **Vanilla's slow paths aren't copied.** When vanilla spends a lot of FPS or TPS on something that can reach the
  same result faster, Helium does it faster. Copying a performance problem isn't parity.
- **Say what changes.** The pull request names the vanilla behaviour it no longer reproduces exactly, why players
  won't notice it or why it's worth it, and how it was checked: numbers before and after, and the harnesses that
  still pass. A change players could notice, such as a different tick order on a busy server, goes behind a setting.

## Vendor libraries and Java mods

- **Upscalers and latency tools.** AMD FSR (MIT) may go in the repository.
  NVIDIA's DLSS, Reflex and any other library under an NVIDIA license may not: they ship only as an optional native mod
  that downloads NVIDIA's files itself, on the player's machine. No NVIDIA binaries, headers or SDK files in the
  repository.
- **The JVM bridge** (running Java mods) is only ever a separate, optional download, never installed or on by
  default. The game may offer to turn it on when it finds a Java mod; the player decides. It is promoted out of beta
  only after MSPT and RAM benchmarks against the Java client with the same mods ([#13914](https://github.com/horizon-rust/horizon/issues/13914)).

## Licence

Keep upstream notices with the code they cover. The [licensing guide](../LICENSE.md) explains which Helium components are MIT and which engine and launcher changes remain LGPL-3.0-or-later.

## Before asking for review

Run the tests for each changed component. If you changed the interface, check it with both a new profile and an existing one. Use a test account for screenshots and remove player names, server addresses and personal paths from shared logs.

## Claim before you start

Check the [issue tracker](https://github.com/GxpixamoDev/HeliumClient/issues) for work already in progress. For a large change, describe the approach in the issue so other contributors can coordinate.

## Pull requests

Explain what the player sees, how to reproduce the original behavior and which platforms you checked. Include the commands you ran, any remaining limitations and a screenshot for visible changes. Keep unrelated formatting and generated game data out of the diff.

See [release flow](docs/release-flow.md) for the desktop and main branches. For sensitive findings, follow [security reporting](docs/security.md#reporting-a-security-problem).
