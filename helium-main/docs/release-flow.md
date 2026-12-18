# Helium release flow

Helium ships a desktop launcher and a separately selectable game. The [build overview](how-helium-is-built.md) shows where each artifact comes from.

## Merging

Desktop work lands on `helium-desktop`. Review the diff against `main` and keep the website changes already there when merging. Confirm the result includes the desktop commit and test the affected components.

## Builds

The [desktop workflow](../../.github/workflows/desktop.yml) runs on pushes to `helium-desktop` and by manual dispatch. It builds packages for Windows x64, Linux x86-64, Intel Macs and Apple Silicon Macs. Use the [local build guide](../helium/desktop/README.md#building) when testing without publishing.

## Desktop previews

The [preview workflow](../../.github/workflows/publish-preview.yml) runs on tags matching `v*-preview.*`. Check the source revision of the tested build, the installer checks and the platform archives before tagging. A branch merge alone does not publish a preview.

## Signed checksums

Check the release assets and `SHA256SUMS` on the [release page](https://github.com/GxpixamoDev/HeliumClient/releases). The [update catalog](https://github.com/GxpixamoDev/heliumversions) carries the signed launcher manifest and game version records. Validate the selected platform, package size and digest before announcing an update. Keep signing keys out of both repositories.

## Earlier workflows

The upstream project used different nightly channels, reviewer roles, parity jobs and SDK publication rules. The historical record below describes those workflows.

[Archived upstream reference](https://github.com/GxpixamoDev/HeliumClient/blob/68ea4674fffdf72c6687548d25921e1ff3e8a85e/helium-main/docs/release-flow.md)
