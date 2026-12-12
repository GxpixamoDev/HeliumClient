"""Exercise the installer on a fresh native CI runner."""
import os
from pathlib import Path
import platform
import subprocess
import sys
import tempfile

from package import verify_bundle

def verify(installer):
    if os.name == "nt":
        with tempfile.TemporaryDirectory() as directory:
            app = Path(directory) / "Helium Client"
            silent = ["/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART"]
            subprocess.run([str(installer), *silent, f"/DIR={app}"], check=True, timeout=300)
            verify_bundle(app)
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
