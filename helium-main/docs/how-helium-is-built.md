# How Helium is built

Helium separates the desktop launcher from the game it starts. A launcher update can fix installation or account handling while players keep their chosen native game build.

## From source to an installer

1. The [native build script](../helium/desktop/build-native) builds the launcher and game on Windows x64, Intel and Apple Silicon Macs and Linux x86-64. Launcher-only builds can reuse a previously tested game after checking its source revision.
2. [Desktop CI](../../.github/workflows/desktop.yml) runs the relevant tests and assembles the app, Node runtime and Companion mod. The [installer checks](../helium/desktop/verify_installer.py) run on fresh Windows and macOS machines.
3. A [preview tag](../../.github/workflows/publish-preview.yml) selects a successful desktop build for the tagged source. The publisher uploads the installers, Linux archive, update packages and checksums.

## What the launcher downloads

| Action | Source | What changes |
| --- | --- | --- |
| **Update launcher** | [Signed launcher manifest](https://github.com/GxpixamoDev/heliumversions/blob/main/launcher.json) | The desktop runtime and launcher |
| **Versions → Install** | [Game catalog](https://github.com/GxpixamoDev/heliumversions/blob/main/versions.json) | A game version in its own directory |
| **Prepare & play** | Your existing Minecraft installation or authorized setup | The resources needed for the selected version |

The [launcher updater](../helium/desktop/updates.mjs) verifies the signed manifest and checks the size and digest of the selected platform package. The game catalog uses signed checksum lists. These checks are separate from Windows publisher signatures and Apple notarization.

[Build locally](../helium/desktop/README.md#building) · [Source and license credits](../../LICENSE.md) · [Published builds](https://github.com/GxpixamoDev/HeliumClient/releases)
