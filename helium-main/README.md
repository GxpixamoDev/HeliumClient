![An airship approaching Helium’s mountain dock at sunrise](docs/media/helium/airship.png)

# Helium Client source

This directory contains the native **Minecraft Java Edition 26.4** client, desktop launcher, Companion mod and server tools. To play, [download the desktop app](../README.md#download-the-desktop-preview). The launcher handles first-time setup and game updates.

## Find your way around

| Area | Start here | What you can change |
| --- | --- | --- |
| Desktop | [Launcher](launcher/README.md) · [Packaging](helium/desktop/README.md#building) | Profiles, game discovery, Wardrove, installers and launcher updates |
| Game | [Client entry point](crates/horizon-client/) · [Architecture](docs/architecture.md) | Rendering, player input, screens and gameplay |
| Companion | [Mod source](helium/companion/) · [Player guide](helium/README.md) | Zoom, HUD widgets, hotkeys and per-player options |
| Networking | [Networking guide](helium/network/README.md) · [Server guide](docs/hosting.md) | Party connections, multiplayer and hosting |
| Extensions | [Modding guide](docs/modding/src/introduction.md) · [API index](docs/api/README.md) | Content packages, native hooks, WebAssembly and shaders |

## Build a launcher change

The launcher has its own Cargo workspace. From this directory, install the [desktop prerequisites](helium/desktop/README.md#building) and run the checks for the part you changed.

```sh
cargo test --locked --manifest-path launcher/Cargo.toml --lib sources::tests
cargo test --locked --manifest-path launcher/Cargo.toml --lib account::wardrove::tests
node --test helium/desktop/desktop.test.mjs
bash helium/desktop/build-native launcher
```

The last command produces the native launcher in `native/`. The [desktop packaging guide](helium/desktop/README.md#building) covers the game, runtime, Companion and platform installers. Use a separate test profile when running a development build.

## Before you contribute

Read the [contribution guide](CONTRIBUTING.md) and [developer documentation](docs/README.md). Keep game files, saves, logs and credentials out of source control. Existing crate names, command names and file formats are compatibility identifiers. Use them exactly as shown in examples.

[Licenses and credits](../LICENSE.md) · [Third-party notices](THIRD_PARTY_NOTICES.md) · [Issue tracker](https://github.com/GxpixamoDev/HeliumClient/issues)
