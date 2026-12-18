# Sharing a mod for Helium

Build the package and run `cargo horizon-mod check target/horizon-mod/<id>.hmod` with your mod’s ID. Test it in a clean instance on the game build you plan to support.

## Share a package

1. Publish the checked `.hmod` and its source in your project’s own release.
2. List the supported game builds, dependencies and operating systems. Include the SHA-256 hash so players can verify the download.
3. Give every changed package a new version. Keep older files available for people using the earlier build.

## Optional registry publication

The [upstream registry](https://github.com/horizon-rust/horizon-mods) has its own review and file format requirements. Follow its [registry index](../reference/registry-index.md) for submissions. The Helium game catalog is reserved for client versions.

## Integrity and signing

- **Integrity.** Every download is checked against the SHA-256 the index lists before the file reaches the game
  folder.
- **Signing.** Authors sign files with an Ed25519 key (minisign format: a `.minisig` beside the file); the index pins
  each project's public key, so an update signed by another key is refused. Unsigned local files stay allowed, with an
  "unsigned" mark.
- **Takedowns.** A file the registry takes down (`revoked.toml`) is refused by the launcher and turned off where
  installed.
