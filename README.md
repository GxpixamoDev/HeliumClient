![Helium Client above an alpine observatory under the northern lights](helium-main/docs/media/helium/observatory.png)

# Helium Client

A native Rust client and desktop launcher for **Minecraft Java Edition 26.4**. Set up an instance, choose a skin and cape, and arrange your HUD before joining a world.

[Install guide](helium-main/helium/desktop/README.md) · [Launcher walkthrough](helium-main/launcher/README.md) · [Player guide](helium-main/helium/README.md) · [Developer docs](helium-main/docs/README.md) · [Report an issue](https://github.com/GxpixamoDev/HeliumClient/issues)

## Download the desktop preview

The **26.4.14** launcher includes the **26.4.10** game build. You can update the launcher separately from the game you select in **Versions**.

| Platform | Download | First launch |
| --- | --- | --- |
| Windows x64 | [Setup executable](https://github.com/GxpixamoDev/HeliumClient/releases/download/v26.4.14-preview.1/HeliumClient-windows-x64-setup.exe) | Run Setup and open **Helium Client** from Start. |
| macOS on Apple Silicon | [Installer package](https://github.com/GxpixamoDev/HeliumClient/releases/download/v26.4.14-preview.1/HeliumClient-macos-arm64.pkg) | Open the package, then launch **Helium Client** from Applications. |
| macOS on Intel | [Installer package](https://github.com/GxpixamoDev/HeliumClient/releases/download/v26.4.14-preview.1/HeliumClient-macos-x64.pkg) | Open the package, then launch **Helium Client** from Applications. |
| Linux x86-64 | [Desktop archive](https://github.com/GxpixamoDev/HeliumClient/releases/download/v26.4.14-preview.1/HeliumClient-linux-x64.tar.gz) | Extract the whole archive and run `./HeliumClient` inside it. |

For Mac, open **Apple menu → About This Mac**. If you see an Intel processor, choose the x64 package. For an Apple chip, choose arm64.

The Windows installer is unsigned. The Mac app has an ad hoc signature and the installer is not notarized. Compare your download with [SHA256SUMS](https://github.com/GxpixamoDev/HeliumClient/releases/download/v26.4.14-preview.1/SHA256SUMS) or [browse all releases](https://github.com/GxpixamoDev/HeliumClient/releases).

## Start playing

1. Choose a player in the top right and select **Prepare & play**.
2. Sign in with a Microsoft account that owns Java Edition to download the files, or choose **Use an existing Minecraft folder** for an installed copy. You can also paste the folder path.
3. Let Helium check Java 25 and prepare the resources. If you bring over an older world, open a **copy** in Helium’s separate game folder so you keep the original save.

![Helium Home with Prepare & play, the selected player and the installed Companion mod](helium-main/docs/media/helium/home.png)

## Make it yours

| I want to… | Where to go |
| --- | --- |
| Move a HUD widget | Press **Right Shift** in a world and open **PvP & HUD → Edit HUD**. |
| Adjust zoom | Open **Options → Mods → Helium Companion → Config**. Hold **C** and scroll to change magnification. |
| Change a skin or cape | Open [Wardrove](helium-main/launcher/README.md#skins-and-capes) and select **Wear in Helium**. |
| Improve frame times | Start with [Video Settings](helium-main/docs/graphics.md). Lowering world resolution keeps player names at display resolution. |
| Switch game versions | Open **Versions** and pick a [signed game package](https://github.com/GxpixamoDev/heliumversions). |

The native client supports `.hmod` packages. Use a compatible Java instance for Fabric or Forge mods.

## Source and licenses

Start with the [source map](helium-main/README.md) or [contribution guide](helium-main/CONTRIBUTING.md). Original Helium components use MIT. The inherited engine and launcher remain under LGPL-3.0-or-later. See [licenses and upstream credits](LICENSE.md).

Helium is an independent project. It is not an official Minecraft product or endorsed by Mojang or Microsoft.
