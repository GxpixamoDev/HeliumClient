# Operating Helium releases

When investigating a failed rollout, first identify which action failed. Record the operating system, CPU architecture, launcher version, game version and the error shown. Remove access tokens, account identifiers and private paths from logs.

| Symptom | Where to look |
| --- | --- |
| A package is missing | Compare [desktop build runs](https://github.com/GxpixamoDev/HeliumClient/actions/workflows/desktop.yml) with the [preview release](https://github.com/GxpixamoDev/HeliumClient/releases). |
| **Update launcher** offers the wrong package | Check the platform and version in [launcher.json](https://github.com/GxpixamoDev/heliumversions/blob/main/launcher.json). |
| A game version is missing | Compare [versions.json](https://github.com/GxpixamoDev/heliumversions/blob/main/versions.json) with the game release and its checksums. |
| **Prepare & play** cannot find resources | Use the [folder selection guide](../launcher/README.md#first-launch) and reproduce with a clean profile. |

## Self-hosted runners are offline

Check the `runs-on` entry of the failed job before troubleshooting a runner. The [Helium workflows](../../.github/workflows/) define the actual build environment. Infrastructure names in the older operations manual refer to upstream systems.

[Release flow](release-flow.md) · [Security reporting](security.md)

[Archived upstream reference](https://github.com/GxpixamoDev/HeliumClient/blob/68ea4674fffdf72c6687548d25921e1ff3e8a85e/helium-main/docs/operations.md)
