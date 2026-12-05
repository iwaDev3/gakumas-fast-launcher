"""Update CLIENT_VERSION / ELECTRON_VERSION in src/dmm.rs from the latest official DMM GAMES PLAYER.

DMM rejects clients older than the version it requires (result_code 912), so the
launcher must follow the official release. Prints "version=..." and "electron=..."
when the file was updated, nothing otherwise. Requires 7z.
"""

import re
import subprocess
import tempfile
import urllib.request
from pathlib import Path

# The update feed the official client (electron-updater) reads
DOWNLOAD = "https://dlapp-dmmgameplayer.games.dmm.com/"
TARGET = Path(__file__).resolve().parent.parent.joinpath("src/dmm.rs")

CLIENT_VERSION_RE = re.compile(r'pub const CLIENT_VERSION: &str = "[^"]*";')
ELECTRON_VERSION_RE = re.compile(r'pub const ELECTRON_VERSION: &str = "[^"]*";')


def latest() -> tuple[str, str]:
    """Version and installer file name of the latest release."""
    with urllib.request.urlopen(DOWNLOAD + "latest.yml", timeout=60) as res:
        feed = dict(
            line.split(": ", 1)
            for line in res.read().decode().splitlines()
            if not line.startswith(" ") and ": " in line
        )
    return feed["version"], feed["path"]


def electron_version(installer: str) -> str:
    """Electron version bundled with the installer, taken from DMMGamePlayer.exe."""
    with tempfile.TemporaryDirectory() as tmp:
        setup = Path(tmp).joinpath("setup.exe")
        urllib.request.urlretrieve(DOWNLOAD + installer, setup)
        subprocess.run(
            ["7z", "x", "-y", f"-o{tmp}", str(setup), "$PLUGINSDIR/app-64.7z"],
            check=True,
            stdout=subprocess.DEVNULL,
        )
        subprocess.run(
            [
                "7z",
                "x",
                "-y",
                f"-o{tmp}",
                str(Path(tmp).joinpath("$PLUGINSDIR/app-64.7z")),
                "DMMGamePlayer.exe",
            ],
            check=True,
            stdout=subprocess.DEVNULL,
        )
        exe = Path(tmp).joinpath("DMMGamePlayer.exe").read_bytes()
    match = re.search(rb"Chrome/[\d.]+ Electron/(\d+\.\d+\.\d+)", exe)
    if match is None:
        raise SystemExit("Electron version not found in DMMGamePlayer.exe")
    return match.group(1).decode()


def main() -> None:
    version, installer = latest()
    source = TARGET.read_text(encoding="utf-8")
    match = re.search(r'pub const CLIENT_VERSION: &str = "([^"]+)";', source)
    if match is None:
        raise SystemExit(f"CLIENT_VERSION not found in {TARGET}")
    if version == match.group(1):
        return

    electron = electron_version(installer)
    source = CLIENT_VERSION_RE.sub(f'pub const CLIENT_VERSION: &str = "{version}";', source)
    source = ELECTRON_VERSION_RE.sub(f'pub const ELECTRON_VERSION: &str = "{electron}";', source)
    TARGET.write_text(source, encoding="utf-8", newline="\n")
    print(f"version={version}")
    print(f"electron={electron}")


if __name__ == "__main__":
    main()
