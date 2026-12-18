# Forking Helium Client

Read the [licensing guide](../../LICENSE.md) before distributing a build. Give your fork its own name, branding, service configuration and update signing keys. Check which endpoints the launcher uses before releasing it.

## Building without the optional engine features

The inherited `horizon-extras` Cargo feature controls a set of engine integrations. Its name is part of the build interface. Disabling it does not change the desktop launcher’s own branding or its account registration.

```sh
cargo build --release -p horizon-game --no-default-features --features audio,controllers
```

Test this configuration separately. The desktop packages use their own [build script](../helium/desktop/build-native).

## Not behind the feature

Engine optimizations and compatibility work can remain active without the optional integrations. Check the [layer map](layers.md) before moving code across a feature boundary.

## Microsoft sign-in in a fork

Register a separate application for your launcher. Use the application’s own public client ID and complete the Microsoft and Minecraft services approval process for your build. Source licenses do not transfer another project’s application registration. See [Microsoft sign-in](microsoft-account.md).
