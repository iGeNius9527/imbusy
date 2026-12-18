"""Package a built binary with the notices for its Cargo target (release CI only)."""

import argparse
import json
from pathlib import Path
import subprocess
import tarfile
import zipfile


ROOT = Path(__file__).resolve().parents[1]


def notice_files(target):
    """Keep the actual files, including notices outside the SPDX expression."""
    metadata = json.loads(subprocess.check_output([
        "cargo", "metadata", "--format-version", "1", "--locked",
        "--filter-platform", target,
    ], cwd=ROOT))
    for package in metadata["packages"]:
        if package["id"] == metadata["resolve"]["root"]:
            continue
        folder = Path(package["manifest_path"]).parent
        name = f'{package["name"]}-{package["version"]}'
        files = sorted(p for p in folder.iterdir() if p.is_file() and
                       p.name.upper().startswith(("LICENSE", "LICENCE", "COPYING",
                                                  "NOTICE", "COPYRIGHT", "UNLICENSE")))
        if not any(p.name.upper().startswith(("LICEN", "COPYING", "UNLICENSE")) for p in files):
            raise ValueError(f"Check license files for {name} before publishing")
        for path in files:
            yield path, f"third-party/{name}/{path.name}"

    sysroot = subprocess.check_output(["rustc", "--print", "sysroot"], text=True).strip()
    rust = Path(sysroot) / "share/doc/rust"
    library = rust / "COPYRIGHT-library.html"
    yield library, "third-party/rust/COPYRIGHT-library.html"
    # The same sysroot also contains licenses for the compiler and its tools.
    notices = library.read_text(encoding="utf-8")
    for path in sorted((rust / "licenses").glob("*.txt")):
        if path.stem in notices:
            yield path, f"third-party/rust/licenses/{path.name}"


def work_files():
    """Ship the guide and the same fictional inputs used in its walkthrough."""
    for name in (
        "docs/LOCAL-WORK.md", "docs/LOCAL-WORK.zh-CN.md",
        "examples/stock.csv", "examples/stock.zh-CN.csv",
        "examples/packing.txt", "examples/packing.zh-CN.txt",
        "assets/preview-readings.png", "assets/preview-readings-zh.png",
    ):
        yield ROOT / name, name


def package(target, archive):
    exe = "imbusy.exe" if "windows" in target else "imbusy"
    files = [
        (ROOT / "target" / target / "release" / exe, exe),
        (ROOT / "LICENSE-MIT", "LICENSE-MIT"),
        (ROOT / "LICENSE-APACHE", "LICENSE-APACHE"),
        *work_files(),
        *notice_files(target),
    ]
    if archive.name.endswith(".tar.gz"):
        with tarfile.open(archive, "w:gz") as out:
            for path, name in files:
                out.add(path, arcname=name)
    elif archive.suffix == ".zip":
        # Some registry archives normalize timestamps to the Unix epoch.
        with zipfile.ZipFile(archive, "w", zipfile.ZIP_DEFLATED, strict_timestamps=False) as out:
            for path, name in files:
                out.write(path, arcname=name)
    else:
        raise ValueError("Expected a .zip or .tar.gz archive")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("target")
    parser.add_argument("archive", type=Path)
    args = parser.parse_args()
    package(args.target, args.archive)
