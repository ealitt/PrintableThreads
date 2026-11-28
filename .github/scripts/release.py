#!/usr/bin/env python3
"""Release helpers shared by the Fusion and SolidCraft release workflows.

  release.py notes  --product P --tag T --repo OWNER/NAME --source FILE [--first-section] DIR
      Markdown release notes: a Download section linking every asset in DIR of that release,
      then the release notes from FILE (with --first-section, only its first "# " section).
  release.py stable --product P SRC DST
      Copy SRC's assets into DST under fixed names, with SHA256SUMS.txt, for the rolling
      "<product>-latest" release that the README's one-click links point at.
"""
import argparse
import hashlib
import pathlib
import re
import shutil
import sys

# (pattern on the versioned file name, fixed name, label), in download-table order.
ASSETS = {
    "fusion": [
        (r"^PrintableThreads-[\d.]+-macOS\.pkg$", None, "Fusion on macOS, signed and notarized"),
        (r"^PrintableThreads-[\d.]+-macOS-unsigned\.pkg$", "PrintableThreads-Fusion-macOS-unsigned.pkg", "Fusion on macOS"),
        (r"^PrintableThreads-[\d.]+-Windows\.exe$", None, "Fusion on Windows, signed"),
        (r"^PrintableThreads-[\d.]+-Windows-unsigned\.exe$", "PrintableThreads-Fusion-Windows-unsigned.exe", "Fusion on Windows"),
        (r"^PrintableThreads-[\d.]+\.zip$", "PrintableThreads-Fusion.zip", "Fusion, manual ZIP"),
    ],
    "solidcraft": [
        (r"^printable-threads-[\d.]+\.zip$", "PrintableThreads-SolidCraft.zip", "SolidCraft 0.50 or later"),
        (r"^printable-threads-[\d.]+-solidcraft-0\.47\.zip$", "PrintableThreads-SolidCraft-0.47.zip", "SolidCraft 0.47–0.49 (no panel)"),
    ],
}
INSTALL = {
    "fusion": "Close Fusion, run the installer, then reopen Fusion: **Design › Solid › Create › Printable Threads**. "
    "Unsigned installers can be blocked by macOS or Windows; see the README's install section.",
    "solidcraft": "In SolidCraft open **File › Plugins…**, choose **Install** and pick the zip, then restart SolidCraft. "
    "The Model tab's Plugins group gains Create Thread, Apply Thread, Edit Thread and Thread List.",
}


def matches(product, folder):
    """[(file, fixed name or None, label)] for the assets in folder, in table order."""
    files = sorted(p.name for p in pathlib.Path(folder).iterdir() if p.is_file())
    found = []
    for pattern, fixed, label in ASSETS[product]:
        # A versioned name, or the fixed name already given to it by `stable`.
        found += [(f, fixed, label) for f in files if re.match(pattern, f) or f == fixed]
    return found


def first_section(text):
    parts = re.split(r"(?m)^# ", text)
    return ("# " + parts[1]).strip() if len(parts) > 1 else text.strip()


def notes(args):
    rows = matches(args.product, args.dir)
    if not rows:
        sys.exit(f"no {args.product} assets in {args.dir}")
    base = f"https://github.com/{args.repo}/releases/download/{args.tag}"
    lines = ["## Download", "", "| For | File |", "|---|---|"]
    lines += [f"| {label} | **[{f}]({base}/{f})** |" for f, _, label in rows]
    lines += ["", INSTALL[args.product], "", "Checksums: `SHA256SUMS.txt`.", ""]
    body = pathlib.Path(args.source).read_text()
    lines.append(first_section(body) if args.first_section else body.strip())
    print("\n".join(lines))


def stable(args):
    dst = pathlib.Path(args.dst)
    dst.mkdir(parents=True, exist_ok=True)
    copied = []
    for f, fixed, _ in matches(args.product, args.src):
        if fixed:
            shutil.copyfile(pathlib.Path(args.src) / f, dst / fixed)
            copied.append(fixed)
    if not copied:
        sys.exit(f"no {args.product} assets in {args.src}")
    sums = "".join(f"{hashlib.sha256((dst / n).read_bytes()).hexdigest()}  {n}\n" for n in sorted(copied))
    (dst / "SHA256SUMS.txt").write_text(sums)
    print("\n".join(sorted(copied)))


def main():
    p = argparse.ArgumentParser()
    sub = p.add_subparsers(dest="cmd", required=True)
    n = sub.add_parser("notes")
    n.add_argument("--product", choices=ASSETS, required=True)
    n.add_argument("--tag", required=True)
    n.add_argument("--repo", required=True)
    n.add_argument("--source", required=True)
    n.add_argument("--first-section", action="store_true")
    n.add_argument("dir")
    s = sub.add_parser("stable")
    s.add_argument("--product", choices=ASSETS, required=True)
    s.add_argument("src")
    s.add_argument("dst")
    args = p.parse_args()
    {"notes": notes, "stable": stable}[args.cmd](args)


if __name__ == "__main__":
    main()
