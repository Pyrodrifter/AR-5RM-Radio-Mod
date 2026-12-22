# Startup animation format

The AR-5RM build can play a short animation in place of the still startup picture. The CPS writes it, the
firmware plays it. All numbers are little-endian.

## Where it lives

Physical SPI flash `0x1C5000`..`0x1EF000` (168 KB, 42 sectors), after the background's marker sector and
before TEXT's log at `0x1F0000`. Apps may not write there.

| Offset | Size | Contents |
|---|---|---|
| `0x0000` | 2048 | 64 palettes, one per frame: 16 RGB565 colors, 32 bytes each. Unused ones are `0xFF` |
| `0x0800` | 1536 | Unused, `0xFF` |
| `0x0E00` | 512 | Header chunk, written last |
| `0x1000` | up to 163,840 | Frames, back to back |
| `0x29000` | 512 | Claim chunk (328): `ANMR`, then `0xFF`. Only the CPS uses it; the firmware ignores it |

Header chunk:

| Byte | Meaning |
|---|---|
| 0..3 | `ANM1` |
| 4 | Frame count: 1..16 at scale 1, 1..64 at scale 2 |
| 5 | Time per frame in 10 ms units, 3..200 |
| 6 | Times to play, 1..10 |
| 7 | Scale: 1 = 160x128 frames, 2 = 80x64 frames with every pixel doubled |
| 8.. | `0xFF` |

A frame is 4 bits per pixel, rows top to bottom, the high nibble first: 10,240 bytes at scale 1 and 2,560
at scale 2. Frame `i` starts at `0x1000 + i * size` and uses palette `i`.

Any header with a value out of range counts as no animation, and the still picture is shown.

## Writing it

Command `m` (`0x6D`), in the CPS protocol's usual frame. The address is a chunk number, `offset / 512`,
0..335, and the data is exactly 512 bytes. Writing a chunk whose number is a multiple of 8 erases its 4 KB
sector first. The reply is an empty `m` frame, or error 2 for a bad chunk or length.

Address `0xFFFF` with no data writes nothing and is answered the same way: it asks whether the firmware
supports animations. Firmware that doesn't answers error 3 (unknown command).

Order: chunks 0..3 (palettes; chunk 0 erases the old header, so an interrupted write leaves no animation),
then the frames from chunk 8 up, then chunk 7 (the header).

Removing it: write chunk 0 filled with `0xFF`.

Reading back uses the existing raw flash read, `D` (`0x44`), whose address is the physical address / 64.

No backup has shown what factory radios keep in this region, so the CPS claims it once per radio:

- Claim chunk present: the region belongs to animations. Write, replace and remove freely, whatever an
  earlier animation or an interrupted write left behind.
- Otherwise the CPS reads the whole region and stops if any byte isn't `0xFF`. If it is all blank, it writes
  the claim chunk, reads it back, and only then writes anything else. A claim cut short counts as blank:
  every byte of chunk 328 is `0xFF` or what the claim holds there, and the rest of the region is blank.

Nothing erases the claim, not even removing the animation.

## Playing it

Shown when the startup display setting shows the picture. The power key stops it, as it stops the tune.
