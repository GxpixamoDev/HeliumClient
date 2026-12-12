# Helium Client for desktop

Extract the complete download to a folder you can keep. Open `HeliumClient.exe` on Windows x64, `Helium Client.app` on Apple Silicon, or `./HeliumClient` on Linux x86-64. Keep the executable and its supporting files together. These builds use the platform’s native Rust game and launcher. The macOS build uses an ad hoc signature.

Choose the Helium instance and press **Play**. Fresh resource preparation requires Java 25 and Minecraft Java Edition 26.3 from your own installation. Existing prepared resources can be selected using `HORIZON_RESOURCES`. For Microsoft sign-in, supply Helium’s approved public application ID through **Connections** or the `HORIZON_MSA_CLIENT_ID` environment variable. Friends and Wardrobe use the server configured by the operator.

Replay Studio needs FFmpeg and FFprobe on your PATH, with H.264 and AAC encoding enabled. Node.js is included with the desktop download. On Linux, the game needs a supported graphics driver, ALSA and libudev.

## Building

From the source checkout, the desktop workflow compiles the game, launcher and helpers on their respective operating systems. Its Linux Companion job builds the portable mod and matching WebAssembly runtime. The packaging job combines those outputs, adds the pinned Node.js distribution and checks the native entry point and game command line.

To assemble a download locally, use Python 3.11+, Rust, Node.js and npm. Run `python helium/desktop/package.py NATIVE_OUTPUTS DOWNLOAD_DIRECTORY` from the Horizon folder on the target operating system. The native output directory layout matches the build workflow’s artifacts. macOS packaging also uses Xcode command line tools.

## Licenses

Helium's original software is under MIT. The bundled Horizon game and native launcher use LGPL-3.0-or-later. The distribution includes the upstream license, its GPL supplement, third-party notices, the Helium MIT license and the Node.js license. Source for Helium and its Horizon changes is maintained at [GxpixamoDev/HeliumClient](https://github.com/GxpixamoDev/HeliumClient).
