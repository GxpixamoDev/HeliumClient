# Helium Client (BETA)

Helium Client is a Minecraft client project built around **Helium Render Engine**, with a focus on smoother play on low-end PCs.

Repository: [GxpixamoDev/HeliumClient](https://github.com/GxpixamoDev/HeliumClient)

## Helium 26.4

The native launcher downloads signed Helium game packages from [heliumversions](https://github.com/GxpixamoDev/heliumversions/releases). [Desktop previews](https://github.com/GxpixamoDev/HeliumClient/releases) include the launcher for Windows x64, Apple Silicon and Linux x86-64. The first preview targets Minecraft Java Edition 26.4 and protocol 778. It reads and writes the 26.4 world format (data version 5136) and upgrades copies of older worlds opened in Helium. It uses a separate game folder by default.

## Development status

This workspace contains an existing Rust client and launcher derived from Horizon. Helium is in development. Features inherited from Horizon, experimental Helium changes, and measured results must be distinguished before release. No universal FPS improvement or Java mod compatibility is promised.

## Helium Render Engine

The engine's performance priorities are:

- **Lighting:** reduce redundant light updates and chunk rebuilds while preserving correct block light, sky light, and chunk boundaries.
- **Render scale:** reduce GPU load with configurable internal resolution and measured scaling behavior.
- **Frame generation:** investigate optional intermediate frames with correct history handling, HUD presentation, and HDR preservation. Generated frames must be reported separately from rendered frames; they do not increase simulation speed.
- **Low-end smoothness:** control background work, mesh uploads, and allocations to reduce frame-time spikes during movement and chunk loading.

These are development objectives, not verified performance claims. Validation should report hardware, resolution, render distance, settings, average FPS, 1% lows, and frame-time percentiles using identical scenes before and after changes.

## Mods and compatibility

Java performance mods serve as references for behavior and architecture. Their JAR files cannot be assumed to run inside a Rust client. Each feature requires an explicit native implementation or a verified compatibility layer.

Horizon content mods, native code mods, shader packs, and resource packs use different interfaces. Compatibility depends on the pinned engine version and must be tested per package. See [Horizon documentation](https://playhorizon.dev/docs/) and [mod documentation](https://github.com/horizon-rust/horizon/blob/main/docs/mods.md).

## Build and run

See the [desktop download and setup guide](helium-main/helium/desktop/README.md). The active Rust game and launcher are in [helium-main](helium-main/). The [Helium guide](helium-main/helium/README.md) covers preparation, gameplay, settings and replay export. The [native build script](helium-main/helium/desktop/build-native) compiles the game, launcher and hosting tools on each supported operating system. Bring your own Minecraft Java Edition 26.4 resources. Fresh preparation requires Java 25. Microsoft sign-in uses Helium’s bundled public application ID.

## License

The original Helium software is available under MIT. Horizon’s game and native launcher use LGPL-3.0-or-later. See [licensing and attribution](LICENSE.md) for the scope and third-party notices.

## Credits

Helium Client is maintained by GxpixamoDev. Horizon and its contributors provide the existing Rust foundation; see the preserved upstream notices. Helium Render Engine is the name of Helium's rendering work and does not imply ownership of third-party code.

Not an official Minecraft product. Not approved by or associated with Mojang or Microsoft.


## Verify a download

Each desktop release includes SHA256SUMS for the installers. The game catalog publishes a separate signed checksum list that the launcher verifies before installation. [Desktop downloads](https://github.com/GxpixamoDev/HeliumClient/releases)
