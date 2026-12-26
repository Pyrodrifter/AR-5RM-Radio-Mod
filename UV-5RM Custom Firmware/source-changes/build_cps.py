"""Build the offline Custom CPS page from the shared uploader template.

This is the old builder. The CPS is now made in https://github.com/Pyrodrifter/Radio-Mod-CPS,
and running this makes an AR-5RM_CPS.html from before that. It is kept for reference only.
"""

import base64
import hashlib
import json
import re
import sys
from pathlib import Path


source_changes = Path(__file__).resolve().parent
firmware = source_changes.parent
settings = (firmware / "firmware-source/src/app/settings.rs").read_text(encoding="utf-8")
dcs_table = re.search(r"DCS_TABLE\s*:[^=]*=\s*\[(.*?)\];", settings, re.S)
dcs = re.findall(r"0o(\d+)", dcs_table.group(1))
assert len(dcs) == 105 and dcs[33] == "205"

page = (source_changes / "uploader_template.html").read_text(encoding="utf-8")
# Parts of the page with their own files. One that is missing leaves its page saying so.
for marker, name in [("__CPS_RADIOS__", "cps_radios.js"), ("__CPS_APPS__", "cps_apps.js"), ("__CPS_UPDATES__", "cps_updates.js"), ("__CPS_ANIM__", "cps_anim.js")]:
    module = source_changes / name
    if not module.is_file():
        print(f"{name} not found, so this build leaves it out")
        continue
    code = module.read_text(encoding="utf-8")
    # The page is one <script>, and the tests cut it at the wiring line.
    for reserved in ("</script", "<!--", "/* ---------- wiring"):
        assert reserved not in code.lower(), f"{name} must not contain {reserved}"
    assert page.count(f"/* {marker} */") == 1
    page = page.replace(f"/* {marker} */", code)
page = page.replace('url("__SKULL__")', "none")
page = page.replace("__CSV__", '""').replace("__SECTIONS__", "[]")
page = page.replace("__DCS__", json.dumps(dcs))
text_app = (firmware / 'apps/text.app').read_bytes()
page = page.replace('__TEXT_APP__', base64.b64encode(text_app).decode('ascii'))
watch_app = (firmware / 'apps/radio watch.app').read_bytes()
page = page.replace('__WATCH_APP__', base64.b64encode(watch_app).decode('ascii'))
sat_app = (firmware / 'apps/satellite rx.app').read_bytes()
page = page.replace('__SAT_RX_APP__', base64.b64encode(sat_app).decode('ascii'))
# Apps & firmware: every app package in apps/, the standard nine first, and the baseline firmware.
order = ['settings', 'text', 'chanmgr', 'searchqt', 'spectrum', 'bandsweep', 'foxhunt', 'rptfinder', 'fm']
packages = sorted((firmware / 'apps').glob('*.app'),
                  key=lambda f: (order.index(f.stem) if f.stem in order else len(order), f.stem))
catalog = [base64.b64encode(f.read_bytes()).decode('ascii') for f in packages]
page = page.replace('"__APP_CATALOG__"', json.dumps(json.dumps(catalog)))
# The UV-21R's own SETTINGS, copied from apps/ in its project (UV-21R-Radio-Mod).
uv21r_settings = (firmware / 'apps-uv21r/settings.app').read_bytes()
page = page.replace('__UV21R_SETTINGS__', base64.b64encode(uv21r_settings).decode('ascii'))
baseline = firmware.parent / 'AR-5RM Firmware' / 'AR-5RM_NRF_BASELINE.BF'
if baseline.is_file():
    raw = baseline.read_bytes()
    bundled_fw = {'name': 'AR-5RM NRF baseline', 'sha256': hashlib.sha256(raw).hexdigest(),
                  'b64': base64.b64encode(raw).decode('ascii')}
    page = page.replace('"__BASELINE_FIRMWARE__"', json.dumps(json.dumps(bundled_fw)))
    # The firmware with each UI, made by build_uis.py. They have the hold 7 and hold 9 keys, which the baseline doesn't.
    shots = json.loads((source_changes / 'ui_shots.json').read_text(encoding='utf-8'))
    choices = []
    for ui, name, by, theme, about in [
            ('current', 'Current', 'this project, December 2026', 'NIGHT OPS', 'Brackets around the side in use, symbols for power, bandwidth and tones, and a numbered signal meter.'),
            ('clean', 'Clean', 'this project, November 2026', 'CLEAN BLUE', 'Plain panels with large, thin digits. Power, tone and shift are written out.'),
            ('rounded', 'Rounded', 'this project, November 2026', 'CLASSIC RED', 'Bold rounded letters, filled labels and a solid bar for the selected row.'),
            ('original', 'Original', 'jakegarrett13-afk, UV-5RM Radio Mod', 'ORIGINAL RED', 'The UI this firmware started with: both sides always shown, and your startup picture behind the menus.'),
            ('yetifeng', 'Yetifeng', 'bryceroyal, Yetifeng5RM', 'YETIFENG', 'Huge digits for the side in use, with its band, step and tones below, and menus in large letters.'),
            ('kestrel', 'Kestrel', 'polystirenman, UV-5RM-Kestrel', 'KESTREL', 'A card for each side. With dual watch off, the second card shows six settings instead.')]:
        raw = (baseline.parent / f'AR-5RM_UI_{ui.upper()}.BF').read_bytes()
        choices.append({'id': ui, 'name': name, 'by': by, 'theme': theme, 'about': about, 'shots': shots[ui],
                        'sha256': hashlib.sha256(raw).hexdigest(), 'b64': base64.b64encode(raw).decode('ascii')})
    page = page.replace('"__UI_CHOICES__"', json.dumps(json.dumps(choices)))
print(f"Bundled {len(catalog)} app packages" + (" and the baseline firmware" if baseline.is_file() else ""))
vendor = source_changes / 'vendor'
orbit = '/*\n' + (vendor / 'satellite-LICENSE.md').read_text(encoding='utf-8') + '\n*/\n'
orbit += (vendor / 'satellite-5.0.0.min.js').read_text(encoding='utf-8')
page = page.replace('/* __ORBIT_LIBRARY__ */', orbit)

# Startup pictures and animations made for this radio, drawn by the scripts in startup_art/.
READY = {
    "PICTURES": ("pictures", "png", {"sunset-tower": "Sunset tower", "carrier": "Carrier", "radar": "Radar", "night-pass": "Night pass", "beacon": "Beacon",
                                     "city-lights": "City lights", "aurora": "Aurora", "ground-station": "Ground station", "terminal": "Terminal", "operator": "Operator",
                                     "handheld": "Handheld", "sky-island": "Sky island", "vacuum-tubes": "Vacuum tubes", "dish-array": "Dish array",
                                     "rover": "Rover", "table-radio": "Table radio", "meadow": "Meadow", "aquarium": "Aquarium", "eco-city": "Eco city", "arcade-cabinet": "Arcade cabinet",
                                     "submarine": "Submarine", "lava-lamps": "Lava lamps"}),
    "ANIMATIONS": ("animations", "gif", {"liftoff": "Liftoff", "campfire": "Campfire", "visitors": "Visitors", "lighthouse": "Lighthouse", "blocks": "Blocks",
                                           "night-drive": "Night drive", "orbit": "Orbit", "power-on": "Power on", "strike": "Strike", "aero": "Aero",
                                           "turkey": "Turkey", "pipes": "Pipes", "dolphin": "Dolphin", "warp": "Warp",
                                           "silk": "Silk", "liquid": "Liquid", "ripple": "Ripple", "letters": "Letters", "mobile": "Mobile", "tiles": "Tiles", "crane": "Crane", "one-line": "One line", "hologram": "Hologram", "ink": "Ink", "kaleidoscope": "Kaleidoscope",
                                           "paper-sea": "Paper sea", "starry": "Starry", "boogie": "Boogie", "op-art": "Op art", "cut-outs": "Cut outs", "koi": "Koi", "threads": "Threads",
                                           "bloom": "Bloom", "stairs": "Stairs", "fuji": "Fuji", "pop-art": "Pop art", "zen": "Zen", "jellyfish": "Jellyfish", "golden-tree": "Golden tree",
                                           "deco": "Deco", "circles": "Circles", "lanterns": "Lanterns", "whale": "Whale", "soft-clock": "Soft clock"}),
}
for marker, (folder, kind, titles) in READY.items():
    buttons = ""
    for name, title in titles.items():
        data = base64.b64encode((source_changes / "startup_art" / folder / f"{name}.{kind}").read_bytes()).decode("ascii")
        buttons += f'''
                <button type="button" data-ready="{name}"><img src="data:image/{kind};base64,{data}" width="80" height="64" alt=""><span>{title}</span></button>'''
    assert page.count(f"<!-- __READY_{marker}__ -->") == 1
    page = page.replace(f"<!-- __READY_{marker}__ -->", buttons + "\n              ")

sys.path.insert(0, str(source_changes / "startup_art"))
from startup_tones import MORSE_NAME, tones  # noqa: E402

art_tones = tones()
groups = [("Made for the startup animations", READY["ANIMATIONS"][2]), ("Made for the startup pictures", READY["PICTURES"][2])]
options = "".join(f'        <optgroup label="{label}">' + "".join(
    f'<option value="{name}">{title}{f" ({MORSE_NAME} in Morse code)" if name == "beacon" else ""}</option>' for name, title in titles.items()) + "</optgroup>\n"
    for label, titles in groups)
assert sorted(art_tones) == sorted(name for _, titles in groups for name in titles)
for marker, text in [("<!-- __ART_TUNE_OPTIONS__ -->", options), ("/* __ART_TUNES__ */", ", ".join(f'"{name}": "{tune}"' for name, tune in art_tones.items()))]:
    assert page.count(marker) == 1
    page = page.replace(marker, text)

output = firmware.parent / "AR-5RM_CPS.html"
output.write_text(page, encoding="utf-8", newline="\n")
print(f"Wrote {output}")
