# Helium Client security

## Reporting a security problem

For a vulnerability, check the repository’s [Security page](https://github.com/GxpixamoDev/HeliumClient/security) for private reporting options. If private reporting is unavailable, ask a maintainer for a private contact channel without posting sensitive details.

Include the affected build, platform, impact and a minimal reproduction using a test profile. Remove tokens, account files, signing material and private server information. Ordinary bugs can go to the [issue tracker](https://github.com/GxpixamoDev/HeliumClient/issues).

## Checking a download

Use the [Helium Client releases](https://github.com/GxpixamoDev/HeliumClient/releases) and compare the downloaded file’s SHA-256 digest with its entry in `SHA256SUMS`. On Windows use `Get-FileHash` in PowerShell. On Linux use `sha256sum` and on macOS use `shasum -a 256`.

The [updater](../helium/desktop/updates.mjs) checks the signed manifest and the platform package. If verification fails, stop and report the version and platform. The [download guide](../../README.md#download-the-desktop-preview) explains platform signing and notarization for the preview.

## Local data

Use a separate test profile when sharing logs or screenshots. Keep credentials, launcher data, saves and game resources out of pull requests. See [account handling](microsoft-account.md) and [build isolation](../AGENTS.md).

[Archived upstream reference](https://github.com/GxpixamoDev/HeliumClient/blob/68ea4674fffdf72c6687548d25921e1ff3e8a85e/helium-main/docs/security.md)
