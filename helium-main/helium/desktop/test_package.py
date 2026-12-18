"""Check native package names and contents independently of the CI host."""
import gzip
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch
import zipfile

import package


class MacPackageTest(unittest.TestCase):
    def test_release_assets_for_both_mac_architectures(self):
        for machine, cpu in (("x86_64", "x64"), ("arm64", "arm64")):
            with self.subTest(machine=machine), tempfile.TemporaryDirectory() as tmp, \
                    patch("package.platform.machine", return_value=machine):
                temp = Path(tmp)
                label = package.desktop_label("Darwin", machine)
                self.assertEqual(label, "macos-" + cpu)
                self.assertEqual(package.RUNTIMES["Darwin", machine][0], f"darwin-{cpu}.tar.gz")
                app = temp / "Helium Client.app"
                root = app / "Contents/Resources"
                for path in ("bin/horizon-official", "bin/horizon-server", "bin/horizon-prepare",
                             "bin/helium-launcher-native", "bin/horizon-wasm-std.wasm",
                             "bin/helium_companion.hmod", "research-lock.json", "LICENSE",
                             "THIRD_PARTY_NOTICES.md", "helium/LICENSE", "mods/example",
                             "LICENSES/example", "helium/platform.mjs", "helium/desktop/runtime.mjs",
                             "helium/desktop/updates.mjs", "helium/desktop/uninstall.mjs",
                             "helium/desktop/sessions.mjs"):
                    file = root / path
                    file.parent.mkdir(parents=True, exist_ok=True)
                    file.write_bytes(cpu.encode())
                game = package.game_archive(root, temp, "Darwin", "")
                self.assertEqual(game.name, f"helium-macos-{cpu}.zip")
                with zipfile.ZipFile(game) as archive:
                    self.assertEqual(archive.read(f"Helium-{package.VERSION}/horizon-client"), cpu.encode())
                update = package.launcher_package(root, temp, label, "")
                self.assertEqual(update.name, f"HeliumLauncher-macos-{cpu}.gz")
                with gzip.open(update) as archive:
                    self.assertEqual(json.loads(archive.readline())["platform"], label)
                with patch("package.subprocess.run") as run:
                    installer = package.mac_installer(app, temp)
                    self.assertEqual(installer.name, f"HeliumClient-macos-{cpu}.pkg")
                    self.assertEqual(run.call_args.args[0][-1], str(installer))

    def test_unsupported_cpu_is_not_assumed_to_be_apple_silicon(self):
        with self.assertRaises(ValueError):
            package.desktop_label("Darwin", "i386")
