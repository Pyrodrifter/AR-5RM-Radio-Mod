"""Builds GAMES, one app with all fifteen games, and GAMES DATA, the second slot it needs.

    python pack_games.py BUILD_DIR [OUT_DIR]

The games are the ones in ARCADE, ARCADE 2, PUZZLES, BOARD GAMES and BRAIN GAMES, built
again with their place among the fifteen (GAMES_FIRST) and packed. Most of a game's size
is code it shares with the others. So one game, the menu and the loader are stored as they
are, and the packed games copy from them. apps/games/gamesload unpacks one on the radio.
"""
import os, struct, subprocess, sys, zlib
from concurrent.futures import ProcessPoolExecutor, ThreadPoolExecutor

HERE = os.path.dirname(os.path.abspath(__file__))
FW = os.path.normpath(os.path.join(HERE, "..", "firmware-source"))
APPS = os.path.join(FW, "apps")
TARGET = "thumbv7em-none-eabi"
# In the order of the menu's list. Each pack's games keep their order.
PACKS = [("arcade", ["snakeii", "spaceimp", "rapidroll"]), ("arcade2", ["breakout", "invaders", "hopper"]),
         ("puzzles", ["blocks", "mines", "twenty48"]), ("boards", ["fourrow", "reversi", "checkers"]),
         ("brain", ["solitaire", "sudoku", "codebreak"])]
GAMES = [g for _, games in PACKS for g in games]

ARENA, ARENA_SIZE, LOADER_TOP = 0x200001D0, 8192, 440
GAME_MAX = ARENA_SIZE - LOADER_TOP       # a game, with its zeroed statics, stays below the loader
SLOT, HEADER, SCORES = 32 * 1024, 108, 4096
MIN_COPY, MAX_COPY, TRIES = 2, 4000, 300


# ---------- building ----------

def cargo(folder, script, target_dir, first=None, **more):
    env = dict(os.environ, **more, RUSTFLAGS=f"-C link-arg=-T{script} -C link-arg=--nmagic --cfg games_app")
    env.pop("GAMES_FIRST", None)
    if first is not None:
        env["GAMES_FIRST"] = str(first)
    run = subprocess.run(["cargo", "build", "--release", "--target", TARGET, "--target-dir", target_dir],
                         cwd=folder, env=env, capture_output=True, text=True)
    if run.returncode:
        sys.exit(f"{folder}:\n{run.stderr[-4000:]}")
    return os.path.join(target_dir, TARGET, "release", os.path.basename(folder))


def build(build_dir):
    """Paths of the built programs. Packs build side by side, each in its own folder."""
    slash = lambda p: p.replace("\\", "/")
    script, loader = (slash(os.path.join(APPS, "games", n)) for n in ("app.x", "loader.x"))
    if " " in script:  # a linker script's path can't have spaces in RUSTFLAGS
        script, loader = "../../games/app.x", "../loader.x"

    def pack(job):
        name, games, first = job
        out = slash(os.path.join(build_dir, f"games-{name}"))
        return {g: cargo(os.path.join(APPS, name, g), loader if g == "gamesload" else script, out, first) for g in games}

    jobs = [(name, games, sum(len(g) for _, g in PACKS[:i])) for i, (name, games) in enumerate(PACKS)]
    jobs += [("games", [g], None) for g in ("gamesmenu", "gamesload", "gamesdata")]
    built = {}
    with ThreadPoolExecutor(3) as pool:
        # The last three share a folder, so they go one after another.
        for made in pool.map(pack, jobs[:len(PACKS)]):
            built.update(made)
    for job in jobs[len(PACKS):]:
        built.update(pack(job))
    return built


def read_program(path):
    """The stored image, the zeroed bytes after it, and the entry's offset."""
    d = open(path, "rb").read()
    entry, phoff = struct.unpack_from("<II", d, 24)
    phnum = struct.unpack_from("<H", d, 44)[0]
    image, top = bytearray(), 0
    for i in range(phnum):
        typ, off, virt, phys, filesz, memsz, _, _ = struct.unpack_from("<8I", d, phoff + 32 * i)
        if typ != 1 or not memsz:
            continue
        if filesz:
            at = phys - ARENA
            assert at >= 0, (path, hex(phys))
            image += bytes(max(0, at + filesz - len(image)))
            image[at:at + filesz] = d[off:off + filesz]
        top = max(top, virt + memsz - ARENA)
    return bytes(image), max(0, top - len(image)), entry - ARENA


# ---------- packing (the format is described in apps/games/gamesload/src/main.rs) ----------

def gamma_bits(v):
    return 2 * v.bit_length() - 1


def pack_game(job):
    """The shortest stream of single bytes and copies for `data`, after `shared`."""
    shared, data = job
    s, start = shared + data, len(shared)
    n, seen, before = len(s), {}, {}
    for i in range(n - 1):
        places = seen.setdefault(s[i:i + 2], [])
        if i >= start:
            before[i] = places[-TRIES:]
        places.append(i)
    cost, step = [0] * (n + 1), [None] * (n + 1)
    for i in range(n - 1, start - 1, -1):
        best, how = 9 + cost[i + 1], None
        for j in before.get(i, ()):
            back, m = i - j, MIN_COPY
            while i + m < n and m < MAX_COPY and s[j + m] == s[i + m]:
                m += 1
            head = 9 + gamma_bits((back - 1 >> 8) + 1)
            lengths = range(MIN_COPY, m + 1) if m <= 16 else (*range(MIN_COPY, 9), 9, 16, 17, m - 2, m - 1, m)
            for length in lengths:
                c = head + gamma_bits(length - 1) + cost[i + length]
                if c < best:
                    best, how = c, (back, length)
        cost[i], step[i] = best, how

    out, flag_at, room = bytearray(), 0, 0

    def bit(b):
        nonlocal flag_at, room
        if not room:
            flag_at, room = len(out), 8
            out.append(0)
        room -= 1
        out[flag_at] |= b << room

    def gamma(v):
        for k in range(v.bit_length() - 2, -1, -1):
            bit(0)
            bit(v >> k & 1)
        bit(1)

    i = start
    while i < n:
        if step[i] is None:
            bit(0)
            out.append(s[i])
            i += 1
        else:
            back, length = step[i]
            bit(1)
            gamma((back - 1 >> 8) + 1)
            out.append(back - 1 & 255)
            gamma(length - 1)
            i += length
    return bytes(out)


def unpack_game(flash, at, shared_end, length):
    """What the loader does, to check the packed games."""
    bits, out = 0x80, bytearray()

    def byte():
        nonlocal at
        at += 1
        return flash[at - 1]

    def bit():
        nonlocal bits
        bits = bits << 1 & 0xFFFFFFFF
        if not bits & 255:
            bits = byte() << 1 | 1
        return bits >> 8 & 1

    def gamma():
        v = 1
        while not bit():
            v = v << 1 | bit()
        return v

    while len(out) < length:
        if not bit():
            out.append(byte())
            continue
        back = (gamma() - 1 << 8) + byte() + 1
        for _ in range(gamma() + 1):
            here = len(out)
            out.append(out[here - back] if back <= here else flash[shared_end + here - back])
    return bytes(out)


def checksum(image):
    """FNV-1a of the game and the zeros up to the loader."""
    total = 0x811C9DC5
    for b in image.ljust(GAME_MAX, b"\0"):
        total = (total ^ b) * 0x01000193 & 0xFFFFFFFF
    return total


# ---------- the two packages ----------

def package(name, segments, build_hash):
    """`segments`: (bytes, zeroed bytes after them, entry offset). Nothing is moved, so the
    first starts right after the header and each of the others on a 4-byte boundary."""
    body, entries = bytearray(), b""
    for image, zeroed, entry in segments:
        body += bytes(-len(body) % 4)
        entries += struct.pack("<IIIII", HEADER + len(body), len(image), zeroed, entry, zlib.crc32(image))
        body += image
    head = struct.pack("<4sIB3x16s", b"OVL1", build_hash, len(segments), name.encode()) + entries
    return head.ljust(HEADER, b"\0") + bytes(body)


def pack_all(name, items, programs, menu, loader, build_hash, pool, note=None, keep=0):
    """The package `name`, with its menu, the loader and the packed `items`. The last `keep`
    bytes of its slot stay free. With `note`, what doesn't fit goes in a second package,
    which shows that when it's opened."""
    images = {g: programs[g][0] for g in items}
    for g in items:
        image, zeroed, entry = programs[g]
        assert entry == 1, f"{g} doesn't start with its entry point"
        assert len(image) + zeroed <= GAME_MAX, f"{g} needs {len(image) + zeroed} bytes, and {GAME_MAX} fit"
    even = lambda b: b + bytes(-len(b) % 4)
    lead = even(menu[0]) + even(loader[0])
    table_size = 8 * len(items)

    # Which game to store as it is: the one the others gain most from.
    tries = []
    for whole in items:
        shared = lead + even(images[whole])
        tries.append((whole, shared, [pool.submit(pack_game, (shared, images[g])) for g in items]))
    sized = [(len(shared) + sum(len(p.result()) for p in packs), whole, shared, [p.result() for p in packs])
             for whole, shared, packs in tries]
    _, whole, shared, packed = min(sized, key=lambda t: t[0])

    # The biggest packed ones go in the second package until the rest fit.
    room = SLOT - keep - HEADER - len(shared) - table_size
    here, there = list(range(len(items))), []
    for i in sorted(here, key=lambda i: -len(packed[i])):
        if sum(len(packed[k]) for k in here) <= room:
            break
        here.remove(i)
        there.append(i)
    assert note or not there, f"{name} is {sum(len(p) for p in packed) - room} bytes too long for one slot"
    note_bytes = even(note[0]) if note else b""
    data = b"".join(packed[i] for i in there)
    blob = b"".join(packed[i] for i in here)

    # Segments: menu, loader, the shared game, then the table and the packed games.
    # The shared bytes end where the table starts.
    more = name + " DATA"
    table = bytearray()
    start = {i: HEADER + len(shared) + table_size + sum(len(packed[k]) for k in here[:n]) for n, i in enumerate(here)}
    start |= {i: HEADER + len(note_bytes) + sum(len(packed[k]) for k in there[:n]) for n, i in enumerate(there)}
    for i, g in enumerate(items):
        table += struct.pack("<HHI", len(images[g]), start[i] | (0x8000 if i in there else 0), checksum(images[g]))
    first = package(name, [menu, loader, (even(images[whole]), 0, 0), (bytes(table) + blob, 0, 0)], build_hash)
    extra = package(more, [note, (data, 0, 0)], build_hash) if note else b""
    assert len(first) <= SLOT - keep, f"{name} is {len(first) - SLOT + keep} bytes too long"
    assert len(extra) <= SLOT, f"{more} is {len(extra) - SLOT} bytes too long"

    # Unpack each from the finished packages.
    flash = first.ljust(SLOT, b"\xff") + extra.ljust(SLOT, b"\xff")
    table_at = struct.unpack_from("<I", first, 28 + 3 * 20)[0]
    for i, g in enumerate(items):
        length, place, total = struct.unpack_from("<HHI", first, table_at + 8 * i)
        got = unpack_game(flash, (place & 0x7FFF) + (SLOT if place >> 15 else 0), table_at, length)
        assert got == images[g] and checksum(got) == total, f"{g} doesn't unpack to what was packed"
        print(f"  {g:10} {len(images[g]):5} -> {len(packed[i]):4} bytes in {more if i in there else name}"
              f"{', stored whole for the others to share' if g == whole else ''}")
    print(f"{name}: {len(first)} of {SLOT - keep} bytes." + (f" {more}: {len(extra)} of {SLOT} bytes." if note else ""))
    return first, extra


def main():
    build_dir = os.path.abspath(sys.argv[1])
    out_dir = sys.argv[2] if len(sys.argv) > 2 else os.path.join(HERE, "..", "apps")
    build_hash = zlib.crc32(open(os.path.join(FW, "abi", "src", "lib.rs"), "rb").read())
    programs = {name: read_program(path) for name, path in build(build_dir).items()}
    for name, (image, zeroed, _) in programs.items():
        print(f"  {name}: {len(image)} + {zeroed}")
    with ProcessPoolExecutor(max(1, (os.cpu_count() or 4) // 2)) as pool:
        games, extra = pack_all("GAMES", GAMES, programs, programs["gamesmenu"], programs["gamesload"], build_hash, pool,
                                programs["gamesdata"], SCORES)
    for name, data in (("games.app", games), ("games data.app", extra)):
        open(os.path.join(out_dir, name), "wb").write(data)


if __name__ == "__main__":
    main()
