# Helium on Windows ARM64

The [Windows desktop preview](../../README.md#download-the-desktop-preview) ships for x64. The following native ARM64 build notes are for developers experimenting with `aarch64-pc-windows-msvc`.

## Build from source

Use Windows 11 on ARM, or cross-compile from Windows x64. Install stable Rust, the
`aarch64-pc-windows-msvc` Rust target, Visual Studio C++ build tools for ARM64, and a Windows SDK
with ARM64 libraries. Install LLVM/Clang and put `clang.exe` on `PATH`; the `ring` dependency uses
Clang to compile its ARM64 code. The MSVC target also needs the Visual C++ linker and Windows import
libraries.

To run `horizon-prepare compile-exporters`, install JDK 25 and Python 3.11+; that command compiles
the Java exporters used by the game.

```powershell
rustup target add aarch64-pc-windows-msvc
cargo build --release --locked --target aarch64-pc-windows-msvc `
  -p horizon-game -p horizon-client-lib --bin horizon-client --bin horizon-ctl `
  -p horizon-prepare --bin horizon-prepare -p horizon-server --bin horizon-server
```

The launcher has a separate workspace:

```powershell
cd launcher
cargo test --release --locked --target aarch64-pc-windows-msvc --lib
cargo build --release --locked --target aarch64-pc-windows-msvc
```

## Releases and limitations

There is no native Windows ARM64 installer in the current preview. Test both the launcher and game when building for ARM64. A native mod must match the architecture of the game that loads it.

On Windows ARM64, `Graphics API: Auto` tries DirectX 12 before Vulkan following a device-loss observed
in testing. Vulkan remains selectable in settings.
