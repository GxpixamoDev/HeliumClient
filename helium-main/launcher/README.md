# Helium Launcher

[Download Helium](../../README.md#download-the-desktop-preview) · [Desktop setup](../helium/desktop/README.md) · [Command reference](../docs/launcher-commands.md) · [Troubleshooting](#if-setup-stops)

The launcher keeps your players, game instances and installed versions in one place. The screenshots below show launcher **26.4.13** with a local test player named Alex.

![Home shows the selected Helium instance, Prepare & play and the Companion mod](../docs/media/helium/home.png)

## First launch

1. Select a player in the top right. Microsoft sign-in is required for authenticated servers. A local profile can play singleplayer or join servers that accept offline players.
2. Select the Helium instance in the sidebar. Press **Prepare & play**.
3. If Helium needs Minecraft 26.4, sign in with an account that owns Java Edition or point it to your existing installation. First setup may need internet access for Java, metadata and server resources.

![Setup offers Microsoft sign-in, a folder chooser, Paste folder path and the official trial](../docs/media/helium/setup.png)

### If setup stops

- **The file picker won’t open.** Copy an absolute folder path and select **Paste folder path**.
- **The client JAR is missing.** Select the installation containing `versions`, `libraries` and `assets`. You can select its parent if it contains a `.minecraft` or `minecraft` folder.
- **A Prism or Modrinth profile contains only saves, mods and options.** Choose the original instance inside the launcher’s folder tree so Helium can locate the shared libraries. A copied profile may lack those files.
- **The wrong version is installed.** Check for Minecraft Java Edition 26.4. Helium checks the files before saving your selection and resumes setup with the same player.

## Skins and capes

Select the player first, then open **Wardrove**. Choose **Add classic skin**, **Add slim skin** or **Add cape** and select a PNG up to 64 KiB. Skins can be 64×64 or 64×32. Capes use 64×32.

![Wardrove with the player preview and buttons for adding a classic skin, slim skin or cape](../docs/media/helium/wardrove.png)

Choose **Wear in Helium** for a local appearance. For an official skin or a cape your account owns, sign in and use the Minecraft account controls. The launcher keeps separate selections for each player.

If a look seems missing after an update, check the player name and reopen Wardrove. Helium can reconstruct a missing copy from the saved library or the selected PNG. Keep a backup before uninstalling. **Uninstall Helium and delete data** removes the local library.

## Launcher updates and game versions

**Update launcher** in the sidebar checks for a signed desktop update. The launcher restarts when idle. If a game is running, the change takes effect the next time you open Helium.

**Versions** manages game builds from the [Helium catalog](https://github.com/GxpixamoDev/heliumversions). **In use** identifies the current game. The number at the bottom left identifies the launcher.

![Versions shows the current Helium game, older releases and the automatic installation switch](../docs/media/helium/versions.png)

## Development

The launcher uses [GPUI Fast](https://github.com/longbridge/gpui-fast) and a separate Rust workspace. See [building the launcher](../README.md#build-a-launcher-change), [resource preparation](../docs/launcher-preparation.md), [data locations](../docs/launcher-data-location.md) and the [launcher API](../docs/api/launcher.md). Run command examples with the native executable for the build under test.

For a startup problem, include the OS, launcher version, selected game version and the exact error in a [Helium issue](https://github.com/GxpixamoDev/HeliumClient/issues). Remove account information, personal paths, tokens and private server addresses first.

[Diagnostics and performance logs](../docs/launcher-tools.md) · [Original implementation notes for earlier builds](https://github.com/GxpixamoDev/HeliumClient/blob/68ea4674fffdf72c6687548d25921e1ff3e8a85e/helium-main/launcher/README.md)
