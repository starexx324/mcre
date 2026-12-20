#!/usr/bin/env python3
"""Require every architecture APK before creating the release's shared assets."""
import argparse
from pathlib import Path

from build_apk import ROOT, zip_folder

RELEASE_ABIS = ("arm64-v8a", "armeabi-v7a", "x86", "x86_64")


def apk_name(version, abi):
    return f"minecraft-{version}.apk" if abi == "arm64-v8a" else f"minecraft-{version}-{abi}.apk"


def prepare(folder, version, visuals, abis=RELEASE_ABIS):
    version = version.removeprefix("v")
    missing = [abi for abi in abis if not (folder / apk_name(version, abi)).is_file()]
    if missing:
        raise ValueError("Missing release APKs: " + ", ".join(missing))
    zip_folder(visuals, folder / "Visuals.zip")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--version", required=True)
    parser.add_argument("--output", type=Path, default=ROOT / "target/android")
    args = parser.parse_args()
    try:
        prepare(args.output, args.version, ROOT / "packaging/shaderpacks/visuals")
    except ValueError as error:
        parser.exit(1, str(error) + "\n")
