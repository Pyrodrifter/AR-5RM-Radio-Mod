"""Package built app ELFs as .app files. Same layout as tools/mkapp.py, parsing the ELF directly."""
import os, struct, sys, zlib

fw_root, elf_dir, out_dir = sys.argv[1:4]
MAGIC, NAME_LEN, MAX_SEGMENTS, HEADER_SIZE = b"OVL1", 16, 4, 108
ARENA_SIZE, ARENA_MAX, SLOT_SIZE, ORIGIN = 8192, 12288, 32 * 1024, 0x200001D0
PKG_FMT, SEG_FMT = f"<4sIB3x{NAME_LEN}s", "<IIIII"
APPS = [("SETTINGS", ["menu", "radio", "system"]), ("CHAN MGR", ["chanmgr"]), ("SEARCH", ["search"]),
        ("SCANQT", ["scanqt"]), ("SPECTRUM", ["spectrum"]), ("FM", ["fm"]),
        ("RPT FINDER", ["rptfind"]), ("BAND SWEEP", ["bandsweep"]), ("FOX HUNT", ["foxhunt"]),
        ("SEARCH/QT SCAN", ["qtscan2", "search2"]),
        ("TEXT", ["textapp"]), ("RADIO WATCH", ["radiowatch"]), ("SATELLITE RX", ["satrx"]),
        ("SCRAMBLE LAB", ["scramblelab"]), ("TX LAB", ["txlab"]),
        ("SNAKE", ["snake"]),
        ("ARCADE", ["arcmenu", "snakeii", "spaceimp", "rapidroll"]),
        ("PUZZLES", ["puzmenu", "blocks", "mines", "twenty48"]), ("APRS RX", ["aprs-rx"]),
        ("WEATHER", ["weather"]), ("SIGNAL GRAPH", ["siggraph"]), ("SSTV", ["sstv"]),
        ("ARCADE 2", ["arc2menu", "breakout", "invaders", "hopper"]),
        ("BOARD GAMES", ["brdmenu", "fourrow", "reversi", "checkers"]),
        ("BRAIN GAMES", ["brnmenu", "solitaire", "sudoku", "codebreak"]),
        ("TOOLBOX", ["toolmenu", "timers", "rfcalc", "bandguide"]), ("ACTIVITY LOG", ["actlog"]),
        ("MORSE", ["morsemenu", "mkey", "mbeacon"]), ("SIGNAL", ["signal"]),
        ("DIGITAL", ["digmenu", "weak", "textmodes", "aprspage"]), ("SERIAL", ["sermenu", "cat", "gps"])]
# Game packs keep high scores in the last 4 KB of their slot (game-kit/src/scores.rs).
GAME_PACKS = ('ARCADE', 'PUZZLES', 'ARCADE 2', 'BOARD GAMES', 'BRAIN GAMES')

lib = os.path.join(fw_root, "abi", "src", "lib.rs")
build_hash = zlib.crc32(open(lib, "rb").read()) & 0xFFFFFFFF


def read_elf(path):
    d = open(path, "rb").read()
    assert d[:4] == b"\x7fELF" and d[4] == 1
    shoff = struct.unpack_from("<I", d, 32)[0]
    shentsize, shnum, shstrndx = struct.unpack_from("<HHH", d, 46)
    sec = [struct.unpack_from("<10I", d, shoff + i * shentsize) for i in range(shnum)]
    strs = sec[shstrndx][4]
    name = lambda off, base: d[base + off:d.index(b"\0", base + off)].decode()
    image = bytearray()
    bss_end = 0
    for s in sec:
        _, typ, flags, addr, off, size, *_ = s
        if not flags & 2 or size == 0:
            continue
        if typ == 8:
            bss_end = max(bss_end, addr - ORIGIN + size)
            continue
        rel = addr - ORIGIN
        assert rel >= 0, (name(s[0], strs), hex(addr))
        if len(image) < rel:
            image += b"\0" * (rel - len(image))
        image[rel:rel + size] = d[off:off + size]
    entry = None
    for s in sec:
        if s[1] != 2:  # SHT_SYMTAB
            continue
        strtab = sec[s[6]][4]
        for i in range(s[5] // 16):
            st_name, st_value, *_ = struct.unpack_from("<IIIBBH", d, s[4] + i * 16)
            if name(st_name, strtab) == "app_entry":
                entry = st_value
    assert entry is not None, f"{path}: no app_entry"
    # The loader clears bss_len bytes straight after the image. The linker may align .bss
    # past the image's end, so count from there to the real end of .bss, or its last bytes
    # keep whatever the previous app left (TEXT's "pending" flag did: it re-sent a message).
    bss = max(0, bss_end - len(image))
    return bytes(image), bss, entry - ORIGIN


only = sys.argv[4:]
if any(title not in dict(APPS) for title in only):
    sys.exit('Unknown app name in package selection')

for title, parts in APPS:
    if only and title not in only:
        continue
    body, entries = bytearray(), []
    for part in parts:
        image, bss, entry_off = read_elf(os.path.join(elf_dir, part))
        total = len(image) + bss
        assert total <= (ARENA_SIZE if title in ('TEXT', 'RADIO WATCH', 'SATELLITE RX', 'SNAKE', 'APRS RX', 'WEATHER', 'SIGNAL GRAPH', 'SSTV', 'TOOLBOX', 'ACTIVITY LOG', 'MORSE') + GAME_PACKS else ARENA_MAX), (part, total)
        body += b"\0" * (-len(body) % 4)
        offset = HEADER_SIZE + len(body)
        body += image
        entries.append(struct.pack(SEG_FMT, offset, len(image), bss, entry_off, zlib.crc32(image) & 0xFFFFFFFF))
        print(f"  {part}: image={len(image)} bss={bss} total={total}/{ARENA_SIZE} entry={entry_off:#x}")
    name_field = title.encode()[:NAME_LEN].ljust(NAME_LEN, b"\0")
    header = struct.pack(PKG_FMT, MAGIC, build_hash, len(parts), name_field) + b"".join(entries)
    header += b"\0" * 20 * (MAX_SEGMENTS - len(parts))
    assert len(header) == HEADER_SIZE
    pkg = header + bytes(body)
    assert len(pkg) <= SLOT_SIZE, (title, len(pkg))
    if title in ('TEXT', 'RADIO WATCH'):
        assert len(pkg) <= SLOT_SIZE - 512, 'App code overlaps the CPS settings block'
    if title == 'SATELLITE RX':
        assert len(pkg) <= SLOT_SIZE - 4096, 'App code overlaps the CPS pass plan'
    if title == 'SSTV':
        assert len(pkg) <= SLOT_SIZE - 24576, 'App code overlaps the CPS picture'
    if title in GAME_PACKS + ('MORSE',):  # MORSE keeps the call sign there
        assert len(pkg) <= SLOT_SIZE - 4096, 'Game code overlaps the high-score sector'
    out = os.path.join(out_dir, title.lower().replace("/", " ") + ".app")
    open(out, "wb").write(pkg)
    print(f"{title}: {len(pkg)} bytes, {len(parts)} segment(s), hash {build_hash:#010x} -> {out}")
