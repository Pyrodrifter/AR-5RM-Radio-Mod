"""Builds app folders: one app, in one slot, that holds several small apps.

    python pack_folders.py BUILD_DIR [OUT_DIR]

It works like GAMES (pack_games.py). The apps are built again with their place in the
folder (FOLDER_ITEM), so that EXIT goes back to its list, and packed. Only put apps here
that don't transmit and don't keep data in their own slot: the firmware stops a
transmission when an app closes, not when one segment follows another.
"""
import os, sys, zlib
from concurrent.futures import ProcessPoolExecutor, ThreadPoolExecutor

import pack_games as pg

# The folder's name and file, then each app's name in the list and its source folder.
FOLDERS = [("RX TOOLS", "rx tools.app", [
    ("SPECTRUM", "spectrum"), ("BAND SWEEP", "bandsweep"), ("FOX HUNT", "foxhunt"), ("RPT FINDER", "rptfind"),
    ("WEATHER", "weather"), ("SIGNAL GRAPH", "siggraph"), ("ACTIVITY LOG", "actlog"),
    ("SCANNER", "scanner"), ("NOISE CHECK", "noisecheck")]),
    ("FIELD KIT", "field kit.app", [
    ("GRID", "grid"), ("SUN AND MOON", "sunmoon"), ("LIGHT", "light"), ("RADIO TALK", "radiotalk"),
    ("HAM QUIZ", "hamquiz"), ("RESISTOR", "resistor"), ("COUNTER", "counter"), ("DICE", "dice"),
    ("UNITS", "units"), ("COAX", "coax")]),
    ("FUN BOX", "fun box.app", [
    ("ECHO", "echo"), ("REACTION", "reaction"), ("TIC TAC TOE", "tictac"), ("CHESS", "chess"), ("MAZE", "maze"),
    ("LIFE", "life"), ("SECRET WORD", "secretword"), ("LANDER", "lander"), ("BLACKJACK", "blackjack"), ("SHOW", "show")]),
    ("RADIO LAB", "radio lab.app", [
    ("TOUCH TONES", "touchtones"), ("SOUND SCOPE", "soundscope"), ("SIGNAL SHAPE", "sigshape"),
    ("CLEAR CHANNEL", "clearchan"), ("KEY FOB", "keyfob"), ("TONE CODES", "tonecodes"), ("CALL SIGNS", "callsigns"),
    ("HORIZON", "horizon"), ("QR CODE", "qrcode"), ("CALCULATOR", "calc")]),
    ("GAME ROOM", "game room.app", [
    ("PONG", "pong"), ("CACTUS RUN", "cactus"), ("FLAP", "flap"), ("ROCKS", "rocks"), ("BATTLESHIP", "battleship"),
    ("FIFTEEN", "fifteen"), ("BOX PUSH", "boxpush"), ("LIGHT TRAILS", "trails"), ("DUNGEON", "dungeon"),
    ("CAVERNS", "caverns")]),
    ("TRAIL KIT", "trail kit.app", [
    ("CHECK IN", "checkin"), ("PACE COUNT", "pace"), ("CROSS FIX", "crossfix"), ("STORM", "storm"),
    ("SEARCH PLAN", "searchplan"), ("FEELS LIKE", "feels"), ("AIR SIGNALS", "airsignals"), ("SEA FLAGS", "seaflags"),
    ("CPR PACE", "cpr"), ("BIG SIGN", "bigsign")]),
    ("GAME VAULT", "game vault.app", [
    ("MUNCHER", "muncher"), ("SKY SHIELD", "skyshield"), ("MINI GOLF", "golf"), ("CANNONS", "cannons"),
    ("NIGHT DRIVE", "nightdrive"), ("FIVE DICE", "fivedice"), ("GEMS", "gems"), ("VIDEO POKER", "poker"),
    ("SWITCHES", "switches"), ("STACKER", "stacker")])]


def build(build_dir, name, items):
    slash = lambda p: p.replace("\\", "/")
    out = lambda n: slash(os.path.join(build_dir, f"folder-{n}"))
    jobs = [(os.path.join(pg.APPS, app), "../games/app.x", out(app), None, {"FOLDER_ITEM": str(i)})
            for i, (_, app) in enumerate(items)]
    jobs += [(os.path.join(pg.APPS, "folder", "foldermenu"), "../../games/app.x", out("menu"), None,
              {"FOLDER_NAME": name, "FOLDER_ITEMS": ",".join(n for n, _ in items)}),
             (os.path.join(pg.APPS, "games", "gamesload"), "../loader.x", out("load"), None, {})]
    with ThreadPoolExecutor(4) as pool:
        built = list(pool.map(lambda j: pg.cargo(*j[:4], **j[4]), jobs))
    return {os.path.basename(p): pg.read_program(p) for p in built}


def main():
    build_dir = os.path.abspath(sys.argv[1])
    out_dir = sys.argv[2] if len(sys.argv) > 2 else os.path.join(pg.HERE, "..", "apps")
    build_hash = zlib.crc32(open(os.path.join(pg.FW, "abi", "src", "lib.rs"), "rb").read())
    # The folders don't share anything, so they are built side by side.
    with ThreadPoolExecutor(len(FOLDERS)) as pool:
        built = list(pool.map(lambda f: build(os.path.join(build_dir, f[0].replace(" ", "")), f[0], f[2]), FOLDERS))
    for (name, file, items), programs in zip(FOLDERS, built):
        for program, (image, zeroed, _) in programs.items():
            print(f"  {program}: {len(image)} + {zeroed}")
        with ProcessPoolExecutor(max(1, (os.cpu_count() or 4) // 2)) as pool:
            data, _ = pg.pack_all(name, [app for _, app in items], programs, programs["foldermenu"], programs["gamesload"],
                                  build_hash, pool)
        open(os.path.join(out_dir, file), "wb").write(data)


if __name__ == "__main__":
    main()
