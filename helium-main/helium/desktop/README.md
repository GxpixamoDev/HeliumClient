# Helium Client for desktop

On Windows x64, run `HeliumClient-windows-x64-setup.exe`. Setup installs Helium for your Windows account and adds a Start menu shortcut. You can uninstall it from Installed apps.

If the Windows launcher exits during startup, its error dialog gives the startup log location when available. The default is `%LOCALAPPDATA%\helium-launcher\logs\desktop-startup.log`.

On Apple Silicon, open `HeliumClient-macos-arm64.pkg` and follow Installer. Open **Helium Client** from Applications. The app uses an ad hoc signature. The installer has no Developer ID signature or Apple notarization.

On Linux x86-64, extract the complete archive and run `./HeliumClient`. If you use a portable Windows or macOS ZIP, extract it completely before opening the executable or app.

Choose the Helium instance and press **Play**. Fresh resource preparation requires Java 25 and Minecraft Java Edition 26.4 from your own installation. Existing prepared resources can be selected using `HORIZON_RESOURCES`. Microsoft sign-in uses Helium’s bundled public application ID. You can override it in **Connections** or through `HORIZON_MSA_CLIENT_ID`. The Versions page gets signed Helium game packages from [heliumversions](https://github.com/GxpixamoDev/heliumversions/releases).

Replay Studio needs FFmpeg and FFprobe on your PATH, with H.264 and AAC encoding enabled. Node.js is included with the desktop download. On Linux, the game needs a supported graphics driver, ALSA and libudev. The launcher also uses the X11/XCB, xkbcommon-x11, Wayland, Vulkan and fontconfig runtime libraries.

Helium 26.4 uses a new default game folder (`helium/game`). The native engine reads and writes Minecraft 26.4 saves (data version 5136). To bring over a 26.3 world, copy it into the new game folder. Helium can then upgrade the copy.

## Building

From `helium-main/`, run `bash helium/desktop/build-native` on the target OS with Rust 1.100.0. On Windows use a Visual Studio developer shell with Git Bash and set `RUSTFLAGS=-C target-feature=+crt-static`. On macOS use Xcode command line tools. On Ubuntu install the development packages for ALSA, libudev, Vulkan, fontconfig, Wayland, X11/XCB and xkbcommon-x11. Set `HORIZON_GAME_BUILD_ID` to the source revision when building from a source archive without Git metadata.

The script puts the native binaries in `native/`. On Linux run `bash helium/build-companion-linux` to build the portable Helium mod and its shared WebAssembly standard library. Copy `helium_companion.hmod` and `horizon-wasm-std.wasm` from `target/local-linux/` into each platform’s `native/` folder. All platforms must use artifacts from the same source revision.

To assemble a download locally, use Python 3.11+, Rust, Node.js and npm. Run `python helium/desktop/package.py NATIVE_OUTPUTS DOWNLOAD_DIRECTORY` from the `helium-main` folder on the target operating system. The native output directory layout matches the build workflow’s artifacts. macOS packaging uses Xcode command line tools and `pkgbuild`. Windows packaging uses Inno Setup 7. Set `ISCC` to its `ISCC.exe` path or add it to PATH.

## Licenses

Helium's original software is under MIT. The native game and launcher incorporate Horizon code under LGPL-3.0-or-later. The distribution includes the upstream license, its GPL supplement, third-party notices, the Helium MIT license and the Node.js license. Source for Helium and its Horizon changes is maintained at [GxpixamoDev/HeliumClient](https://github.com/GxpixamoDev/HeliumClient).


### App icons and player names

The installed app uses rounded Helium icons on Windows, Apple Silicon macOS and Linux x64. Lower **Video Settings → Resolution Scale** to reduce world rendering cost. Player names, shadows and the Helium mark use the display resolution.

In **PvP & HUD → General** or launcher **Client mods → Display mods**, Nick Hider can mask your own profile, other players, or both. In **Resource Packs**, nested folders appear in pack names. In **Helium Companion → Config**, enable world day, yaw and pitch, velocity, the build-height grid or the healing inventory counter.

Enable **Mumble positional audio** for voice with other Helium players using Mumble Link on the same server and dimension. Enable **WorldEdit selection outlines** in Client mods to see selections sent by a WorldEdit server.
