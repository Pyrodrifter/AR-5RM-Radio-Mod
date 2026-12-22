"""Write updates.json, the list of files the CPS offers from a GitHub release (format: cps_updates.js).

Run it last, after building the firmware, the apps and AR-5RM_CPS.html:

    python make_update_manifest.py --version 0.2.0 --notes "Startup animations."

Then commit updates.json together with every file it lists, and tag that commit: the CPS reads them all at the
release's tag. --themes takes a JSON file: [{"name": "EMBER", "colors": {"bg": [r, g, b], ...}}].
"""

import argparse
import datetime
import hashlib
import json
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
APPS = "UV-5RM Custom Firmware/apps"
FIRMWARE = "AR-5RM Firmware/AR-5RM_NRF_BASELINE.BF"
CPS = "AR-5RM_CPS.html"
THEME_KEYS = ["bg", "card", "card_hi", "line", "text", "dim", "accent", "ok", "warn", "alert"]
# The CPS refuses larger files.
MAX_FIRMWARE, MAX_APP, MAX_CPS = 61456, 32768, 8 << 20


def git(*args):
    result = subprocess.run(["git", "--no-optional-locks", "-c", "core.quotepath=off", *args],
                            cwd=ROOT, capture_output=True, check=True)
    return result.stdout.decode("utf-8").split("\0")


def entry(path, limit, tracked):
    data = (ROOT / path).read_bytes()
    if not 0 < len(data) <= limit:
        sys.exit(f"{path} is {len(data)} bytes; the CPS accepts 1 to {limit}")
    # GitHub paths are case-sensitive and Windows' are not, so use git's spelling.
    path = tracked.get(path.casefold(), path)
    return {"path": path, "size": len(data), "sha256": hashlib.sha256(data).hexdigest()}


def app_title(path):
    data = path.read_bytes()
    if data[:4] != b"OVL1" or len(data) < 108:
        sys.exit(f"{path} is not an app package")
    return data[12:28].split(b"\0")[0].decode("ascii")


def read_themes(path):
    themes = json.loads(Path(path).read_text(encoding="utf-8"))
    for theme in themes:
        if not re.fullmatch(r"[A-Za-z0-9 .+-]{1,12}", theme["name"]):
            sys.exit(f"Theme name {theme['name']!r}: use 1 to 12 letters, digits, spaces or . + -")
        for key in THEME_KEYS:
            color = theme["colors"].get(key)
            if not (isinstance(color, list) and len(color) == 3 and all(type(v) is int and 0 <= v <= 255 for v in color)):
                sys.exit(f"Theme {theme['name']}: {key} must be [r, g, b], 0 to 255")
    return [{"name": t["name"], "colors": {k: t["colors"][k] for k in THEME_KEYS}} for t in themes]


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--version", required=True, help="for example 0.2.0")
    parser.add_argument("--notes", default="", help="one or two sentences shown above the file list")
    parser.add_argument("--themes", help="JSON file with themes to offer")
    parser.add_argument("--date", default=datetime.date.today().isoformat())
    parser.add_argument("--out", type=Path, default=ROOT / "updates.json")
    args = parser.parse_args()
    if not 1 <= len(args.version) <= 40 or len(args.notes) > 4000:
        sys.exit("The version can have 40 characters and the notes 4000")
    datetime.date.fromisoformat(args.date)

    tracked = {path.casefold(): path for path in git("ls-files", "-z") if path}
    apps = []
    for file in sorted((ROOT / APPS).glob("*.app")):
        apps.append({"name": app_title(file), **entry(f"{APPS}/{file.name}", MAX_APP, tracked)})
    titles = [app["name"] for app in apps]
    if len(set(titles)) != len(titles):
        sys.exit(f"Two packages have the same title: {sorted(t for t in titles if titles.count(t) > 1)}")

    manifest = {
        "format": "ar-5rm-updates-v1",
        "version": args.version,
        "date": args.date,
        "notes": args.notes,
        "firmware": {"name": "AR-5RM NRF baseline", **entry(FIRMWARE, MAX_FIRMWARE, tracked)},
        "apps": sorted(apps, key=lambda app: app["name"]),
        "themes": read_themes(args.themes) if args.themes else [],
        "cps": entry(CPS, MAX_CPS, tracked),
    }
    args.out.write_text(json.dumps(manifest, indent=2, ensure_ascii=False) + "\n", encoding="utf-8", newline="\n")
    print(f"Wrote {args.out}: version {args.version}, firmware, {len(apps)} apps, {len(manifest['themes'])} themes, CPS")

    listed = [manifest["firmware"]["path"], manifest["cps"]["path"], *(app["path"] for app in apps)]
    untracked = [path for path in listed if path not in tracked.values()]
    changed = {line[3:] for line in git("status", "--porcelain", "-z", "--untracked-files=no") if line}
    stale = [path for path in listed if path in changed]
    if untracked:
        print("Not in git yet, so the release would lack them:\n  " + "\n  ".join(untracked), file=sys.stderr)
    if stale:
        print("Changed since the last commit; commit them before tagging:\n  " + "\n  ".join(stale), file=sys.stderr)


if __name__ == "__main__":
    main()
