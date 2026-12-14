"""Exercise the installer on a fresh native CI runner."""
import os
from pathlib import Path
import platform
import struct
import subprocess
import sys
import tempfile

from package import verify_bundle


def verify_windows_window(app, home):
    entry = app / "HeliumClient.exe"
    with entry.open("rb") as binary:
        binary.seek(0x3c)
        pe_offset, = struct.unpack("<I", binary.read(4))
        binary.seek(pe_offset + 24 + 68)  # Subsystem in the PE optional header
        if struct.unpack("<H", binary.read(2)) != (2,):  # IMAGE_SUBSYSTEM_WINDOWS_GUI
            raise RuntimeError("Opening HeliumClient.exe from Explorer would allocate a console")

    launcher = home / "launcher"
    env = dict(os.environ, HORIZON_LAUNCHER_HOME=str(launcher), HORIZON_HOME=str(home / "game"),
               HORIZON_LAUNCHER_LOCATION_FILE=str(home / "location.json"),
               XDG_DATA_HOME=str(home), XDG_CONFIG_HOME=str(home), HORIZON_LAUNCHER_NO_SELF_UPDATE="1",
               HORIZON_NO_AUDIO="1", HORIZON_LAUNCHER_TRASH=str(home), HORIZON_LAUNCHER_CLIPBOARD=str(home),
               HORIZON_LAUNCHER_DESKTOP=str(home), HELIUM_TEST_NATIVE=str(app / "bin/helium-launcher-native.exe"))
    # No subcommand and no parent console, as when opening the installed shortcut.
    bootstrap = subprocess.Popen([entry], cwd=app, env=env, creationflags=subprocess.DETACHED_PROCESS)
    try:
        script = r"""
$ErrorActionPreference = 'Stop'
$deadline = [DateTime]::UtcNow.AddSeconds(75)
do {
    $window = Get-Process -Name 'helium-launcher-native' -ErrorAction SilentlyContinue |
        Where-Object { $_.Path -eq $env:HELIUM_TEST_NATIVE -and $_.MainWindowHandle -ne 0 -and
            $_.MainWindowTitle -eq 'Helium Launcher' -and $_.Responding } | Select-Object -First 1
    if ($window) {
        if (!$window.CloseMainWindow()) { throw 'Could not close the visible launcher' }
        exit 0
    }
    Start-Sleep -Milliseconds 250
} while ([DateTime]::UtcNow -lt $deadline)
throw 'The installed launcher did not open a visible, responsive Helium Launcher window'
"""
        subprocess.run(["powershell.exe", "-NoProfile", "-NonInteractive", "-Command", script],
                       env=env, check=True, timeout=90)
        if bootstrap.wait(timeout=30) != 0:
            raise RuntimeError("The desktop launcher failed after closing its window")
        print("The installed Helium Launcher window opened, responded and closed cleanly.", flush=True)
    except Exception:
        log = launcher / "logs/desktop-startup.log"
        if log.is_file():
            print(log.read_text(encoding="utf-8", errors="replace")[-8000:], file=sys.stderr)
        raise
    finally:
        if bootstrap.poll() is None:
            subprocess.run(["taskkill", "/PID", str(bootstrap.pid), "/T", "/F"], check=False)
            bootstrap.wait(timeout=15)


def verify(installer):
    if os.name == "nt":
        with tempfile.TemporaryDirectory() as directory:
            app = Path(directory) / "Helium Client"
            silent = ["/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART"]
            subprocess.run([str(installer), *silent, f"/DIR={app}"], check=True, timeout=300)
            verify_bundle(app)
            with tempfile.TemporaryDirectory() as home:
                verify_windows_window(app, Path(home))
            subprocess.run([str(app / "unins000.exe"), *silent], check=True, timeout=300)
            if (app / "HeliumClient.exe").exists():
                raise RuntimeError("Uninstall left the Helium executable behind")
    elif platform.system() == "Darwin":
        app = Path("/Applications/Helium Client.app")
        if app.exists():
            raise RuntimeError("Installer verification requires a clean macOS runner")
        subprocess.run(["sudo", "-n", "/usr/sbin/installer", "-pkg", str(installer),
                        "-target", "/"], check=True, timeout=300)
        subprocess.run(["pkgutil", "--pkg-info", "click.playhelium.client"], check=True)
        subprocess.run(["codesign", "--verify", "--strict", str(app)], check=True)
        verify_bundle(app)
    else:
        raise RuntimeError("Use the Windows or macOS runner matching the installer")

if __name__ == "__main__":
    verify(Path(sys.argv[1]).resolve())
