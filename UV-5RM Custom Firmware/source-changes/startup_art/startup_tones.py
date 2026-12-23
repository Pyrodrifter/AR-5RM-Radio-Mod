"""The startup tones that go with the startup pictures and animations.

The radio plays one plain tone at a time: up to 48 notes and rests, in steps of 30 ms. An animation starts together
with the tone and shows each frame for two steps, so frame f is step 2 * f and 64 frames are 128 steps.
The radio rounds pitches to 10 Hz, which puts notes below about E4 out of tune. They are used for noises only.

build_cps.py puts these in the CPS. To hear them, with the art: python startup_tones.py FOLDER (needs ffmpeg).
"""
import math
import random

MORSE_NAME = "5RM"
LETTERS_FROM = 36        # the frame at which Liftoff's first letter starts to fall

STEP_MS, MOST, FRAME = 30, 48, 2
HZ = [110, 120, 120, 130, 140, 150, 160, 160, 170, 190, 200, 210, 220, 230, 250, 260, 280, 290, 310, 330, 350, 370, 390, 420, 440, 470, 490, 520,
      550, 590, 620, 660, 700, 740, 780, 830, 880, 930, 990, 1050, 1110, 1170, 1240, 1320, 1400]
KEYS = {"C": 0, "C#": 1, "D": 2, "D#": 3, "E": 4, "F": 5, "F#": 6, "G": 7, "G#": 8, "A": 9, "A#": 10, "B": 11}


def n(name):
    """The radio's number for a note such as "A4": 1 is A2, 45 is F6."""
    note = KEYS[name[:-1]] + 12 * (int(name[-1]) + 1) - 44
    assert 1 <= note <= 45, name
    return note


class Tune:
    def __init__(self):
        self.notes = []          # [note, length]; note 0 is a rest

    @property
    def step(self):
        return sum(length for _, length in self.notes)

    def play(self, note, length):
        note = n(note) if isinstance(note, str) else note
        if self.notes and self.notes[-1][0] == note:
            self.notes[-1][1] += length
        else:
            self.notes.append([note, length])
        return self

    def rest(self, length):
        return self.play(0, length)

    def until(self, step):
        """Silence up to a step."""
        assert step >= self.step, (step, self.step)
        return self.rest(step - self.step) if step > self.step else self

    def line(self, text):
        """"A4/3 -/1 C5/4": notes and rests with their lengths."""
        for part in text.split():
            name, length = part.split("/")
            self.play(0 if name == "-" else name, int(length))
        return self


# ---------------------------------------------------------------- animations
def liftoff():
    t = Tune().line("A4/2 -/2 A4/2 -/2 A5/2")                  # three, two, one
    for i in range(8):                                         # frame 5: the engine lights
        t.play((6, 12, 9, 4)[i % 4], 2)
    t.until(13 * FRAME)
    land = (LETTERS_FROM + 3) * FRAME                          # the first letter lands
    for i in range(14):                                        # it climbs, faster and faster, out of the picture
        t.play(round(13 + 32 * (i / 13) ** 1.35), 3)
    t.until(land)
    for note in ("G4", "C5", "E5", "G5", "E5"):                # one note as each letter lands
        t.play(note, 2 * FRAME)
    return t.play("C6", 24)


def campfire():
    t = Tune().line("G4/4 D5/4 B4/4 D5/4 -/2")
    for note in range(45, 31, -2):                             # frames 9 to 18: the shooting star
        t.play(note, 2)
    t.line("-/5 F6/1 -/2 D6/1 -/3")                            # the fire crackles
    t.until(24 * FRAME)
    for note in ("G4", "B4", "D5", "E5", "D5"):                # a letter lights up every three frames
        t.play(note, 3 * FRAME)
    return t.line("G5/14 -/2 E5/5 D5/5 B4/5 G4/15")


def visitors():
    t = Tune()
    for i in range(10):                                        # in from the right, wobbling
        t.play(round(41 - 1.1 * i) + (2 if i % 2 else 0), 3)
    t.until(16 * FRAME)
    for note in (22, 26, 30, 34, 38):                          # the beam comes on
        t.play(note, 2)
    t.until(22 * FRAME).line("B5/6 G5/6 D#5/6 F#5/6 C5/6")     # the name comes down in it
    t.line("B4/6").until(42 * FRAME)
    for note in (36, 31, 26, 21):                              # the beam goes off
        t.play(note, 2)
    t.until(47 * FRAME + 2)
    for note in (25, 27, 25, 28, 32, 36, 40, 44):              # and they are gone
        t.play(note, 2 if note < 30 else 1)
    t.until(54 * FRAME).line("G5/2 B5/2 E6/4 -/1")             # a glint runs over the name
    return t.line("B3/2 C#4/3 B3/3 A3/3")                      # the cow has seen it all before


def lighthouse():
    t = Tune()
    for bar in ("A5/5 F#5/3 G5/5 A5/3 F#5/8", "B5/5 G5/3 A5/5 F#5/3 E5/8", "A5/5 F#5/3 G5/5 B5/3 A5/8", "F#5/5 E5/3 D5/16"):
        t.line("D6/6 -/2 " + bar)                              # the bell: the light faces you every 16 frames
    return t


# ---------------------------------------------------------------- pictures
def sunset():
    return Tune().line("A4/4 C5/4 E5/4 A5/4 F4/4 A4/4 C5/4 F5/4 G4/4 B4/4 D5/4 G5/4 A5/4 E5/4 A5/14")


def carrier():
    t, middle = Tune(), n("D5")
    for i in range(30):                                        # the wave in the picture, heard
        x = i / 29
        t.play(round(middle + 13 * math.sin(math.pi * x) ** 2 * math.sin(2 * math.pi * 3 * x)), 2)
    return t.play(middle, 10)


def radar():
    return Tune().line("E6/3 -/4 E6/1 -/12 E6/3 -/4 E6/1 -/5 B5/2 -/2 B5/2 -/3 E6/3 -/4 E6/1 -/3 B5/2 -/1 B5/2 -/1 B5/2 -/1 G#5/8")


def night_pass():
    t = Tune()
    for i in range(10):                                        # its beacon, high as it comes and lower as it goes
        t.play(round(35 - 5.5 * math.tanh((i - 4.5) / 1.8)), 4).rest(3)
    t.notes.pop()
    return t


MORSE = {"5": ".....", "2": "..---", "1": ".----", "R": ".-.", "M": "--"}


def beacon():
    t = Tune()
    for letter in MORSE_NAME:
        for mark in MORSE[letter]:
            t.play("G5", 6 if mark == "-" else 2).rest(2)
        t.rest(4)
    t.notes.pop()
    return t


def city():
    return Tune().line("D5/5 F5/3 A5/5 C6/3 B5/5 A5/3 G5/5 F5/3 E5/8 -/5 G5/3 D5/5 E5/3 B5/14")


def aurora():
    return Tune().line("C5/6 G5/6 D6/6 E6/3 D6/3 E6/3 D6/3 B5/6 F#5/6 A5/3 B5/3 A5/3 B5/3 G5/18")


def ground():
    return Tune().line("A4/3 -/1 C5/3 -/1 E5/3 -/14 A5/3 -/1 C6/3 -/1 E6/3 -/6 E5/2 A5/2 E5/2 A5/2 E6/9")


def terminal():
    t, rnd = Tune().line("A5/6 -/6"), random.Random(9)
    for i in range(26):                                        # it counts its memory
        t.play(rnd.choice([28, 32, 35, 37, 40, 42, 44]) if i % 7 != 6 else 0, 1)
    return t.line("-/6 C5/4 -/1 G5/12")


def operator():
    t = Tune().line("G5/3 -/1 C6/3 -/2")
    for note in (33, 36, 39, 42, 45):                          # beep, boop, and hello
        t.play(note, 1)
    return t.line("-/6 E5/3 G5/3 C6/4 -/1 A5/3 G5/3 A5/3 B5/3 C6/12")


# ---------------------------------------------------------------- the 3D animations and pictures (3d/)
def blocks():
    t, rnd = Tune(), random.Random(3)
    for _ in range(12):                                        # cubes everywhere
        t.play(rnd.choice([n(k) for k in ("E4", "G4", "A4", "C5", "D5", "E5", "G5")]), 4)
    t.until(26 * FRAME)
    for note in ("C5", "E5", "G5", "A5", "C6", "E6"):          # a letter clicks together about every five steps
        t.play(note, 5)
    t.until(82)
    for i in range(10):                                        # it turns right round
        t.play(round(26 + 15 * math.sin(math.pi * i / 9)), 3)
    return t.until(56 * FRAME).line("G5/2 C6/2 E6/12")


def night_drive():
    t = Tune()
    for bar in ("A4 E5 A5 E5 C6 E5 A5 E5", "F4 C5 F5 C5 A5 C5 F5 C5", "G4 D5 G5 D5 B5 D5 G5 D5", "A4 E5 A5 C6 E6 C6"):
        for name in bar.split():
            t.play(name, 4)
    return t.play("A5", 8)


def orbit():
    t = Tune().line("D5/12 A5/12 D6/16 C6/8 A5/12 -/8")
    for note in ("D6", "E6", "D6", "F6", "E6", "D6"):          # frame 34: a letter comes down the link every three frames
        t.play(note, 2).rest(4)
    return t.line("A5/6 D6/18")


def power_on():
    t = Tune()
    for i in range(9):                                         # down it comes
        t.play(round(45 - 2.9 * i), 3)
    t.until(14 * FRAME).play(8, 3).until(21 * FRAME).play(10, 2).until(25 * FRAME).play(12, 1)
    t.until(32 * FRAME).line("G5/3 -/1 C6/3 -/1 E6/5")         # the screen comes on
    t.until(45 * FRAME)
    for note in ("C5", "E5", "G5", "C6", "G5"):                # one note as each letter lands
        t.play(note, 2 * FRAME)
    return t.play("E6", 16)


def strike():
    t = Tune()
    for i in range(6):                                         # ten very worried pins
        t.play("F5" if i % 2 else "E5", 2)
    t.play("F#5", 2).play("G5", 2).until(20)
    for i in range(11):                                        # the ball rolls in
        t.play(round(4 + 1.5 * i), 3)
    t.until(27 * FRAME)
    for note in (45, 12, 40, 8, 34, 5):                        # crash
        t.play(note, 1)
    t.until(31 * FRAME).line("G5/3 -/1 G5/3 -/1 G5/3 -/1 C6/10 -/2")
    for note in ("E5", "G5", "C6", "D6", "E6", "D6"):          # the name lands a letter at a time
        t.play(note, 4)
    return t.line("C6/4 E6/11")


def aero():
    t = Tune().line("G4/6 D5/6 G5/6 B5/6 A5/6 D5/6 G5/6 B5/6 D6/12 -/6").play(33, 1).play(39, 1).play(45, 1)   # frame 33: pop
    t.until(41 * FRAME)
    for note in ("G5", "A5", "B5", "D6", "E6", "D6"):          # letters float up
        t.play(note, 2 * FRAME)
    return t.line("B5/6 D6/16")


def handheld():
    return Tune().line("A4/6 E5/6 A5/6 B5/12 -/2 C6/4 B5/4 E5/8 -/2 A5/3 -/1 A5/3 -/1 E6/16")


def sky_island():
    return Tune().line("C5/6 E5/6 G5/6 B5/6 A5/6 G5/6 E5/6 G5/12 F5/6 A5/6 C6/6 E6/6 D6/6 B5/6 C6/16")


def vacuum_tubes():
    t = Tune()
    for i in range(12):                                        # they warm up
        t.play(20 + i, 2)
    return t.line("-/2 E5/8 G5/4 A5/8 A#5/4 B5/8 G5/4 E5/8 D5/4 E5/20")


def dish_array():
    t = Tune()
    for bar in ("E5 B5 E6", "D5 A5 D6", "C5 G5 C6", "D5 F#5 B5"):   # each dish passes it on
        for name in bar.split():
            t.play(name, 6)
        t.rest(4)
    return t.play("E6", 14)


def rover():
    return Tune().line("G5/2 -/2 G5/2 -/2 D6/6 -/4 E5/4 F#5/4 G5/4 A5/4 B5/8 -/4 A5/2 -/2 A5/2 -/2 E6/6 -/4 D6/4 B5/4 G5/18")


def table_radio():
    t = Tune()
    for note in (24, 38, 29, 43, 33, 40, 36, 38):              # across the dial, until a station comes in
        t.play(note, 2)
    return t.line("-/2 G4/5 B4/3 D5/5 E5/3 G5/5 E5/3 D5/8 C5/5 E5/3 G5/5 A5/3 C6/5 A5/3 B5/5 A5/3 G5/20")


def meadow():
    return Tune().line("D5/4 F#5/4 A5/4 D6/12 C#6/4 A5/8 B5/4 F#5/4 G5/4 B5/4 D6/12 E6/8 D6/20")


def aquarium():
    t = Tune()
    for low, high in (("C5", "G5"), ("E5", "B5"), ("G5", "D6"), ("A5", "E6")):   # bubbles
        t.play(low, 1).play(high, 2).rest(3)
    return t.line("E5/8 G5/4 C6/12 B5/4 G5/8 A5/8 E5/4 G5/20")


def turkey():
    t = Tune()
    gobble = lambda count: [t.play(35 if i % 2 else 28, 1) for i in range(count)]
    gobble(7)
    t.until(4 * FRAME).line("C5/3 -/1 E5/4").until(10 * FRAME).line("D5/3 -/1 F#5/4").until(16 * FRAME).line("E5/3 -/1 G#5/6")   # X, X, X
    t.until(24 * FRAME)
    gobble(5)                                                  # it spins
    t.until(29 * FRAME).line("A4/4 A5/4 C5/4 C6/3 -/1 D5/3 D6/2 -/1")
    t.until(40 * FRAME).line("E5/2 -/1 E5/2 -/1 A5/6")         # TURKEY!
    for note in ("C6", "A5", "C6", "D6", "E6", "D6"):          # the name lands a letter at a time
        t.play(note, 4)
    return t.line("C6/3 E6/9")


def pipes():
    t, rnd, scale = Tune(), random.Random(12), ["E4", "G4", "A4", "B4", "D5", "E5", "G5", "A5", "B5", "D6"]
    at = 4
    for i in range(28):                                        # a bend, a note
        at = max(0, min(9, at + rnd.choice((-3, -2, -1, 1, 2, 3))))
        t.play(scale[at], 2 if i % 3 else 4)
    t.until(44 * FRAME)
    for note in ("G5", "E5", "B5", "G5", "D6"):
        t.play(note, 4)
    return t.play("E6", 16)


def dolphin():
    t, scale = Tune(), ["A4", "D5", "F#5", "A5", "B5", "D6", "E6"]
    leap = lambda top, count, long: [t.play(scale[round(top * math.sin(math.pi * (i + 1) / (count + 1)))], long) for i in range(count)]
    leap(6, 11, 4)                                             # up, over and down again
    t.until(24 * FRAME)
    for note in (30, 14, 24, 9, 17):                           # splash
        t.play(note, 1)
    t.until(28 * FRAME)
    for note in (37, 41, 45, 40, 44):                          # and it says hello
        t.play(note, 1)
    t.until(33 * FRAME)
    leap(6, 9, 4)                                              # once more
    t.until(56 * FRAME)
    for note in (28, 12, 20):
        t.play(note, 1)
    return t.rest(1).line("A5/3 D6/9")


def warp():
    t = Tune()
    for i in range(20):                                        # faster and faster
        t.play("A4" if i % 2 == 0 else round(24 + 20 * (i / 19) ** 1.5), 5 if i < 10 else 3)
    t.until(43 * FRAME)
    for note in (38, 41, 43, 45):
        t.play(note, 1)
    return t.line("A5/6 -/1 A5/2 -/1 E6/8 D6/4 C6/4 E6/12")


def eco_city():
    return Tune().line("G5/4 B5/4 D6/8 B5/4 E6/8 D6/4 A5/8 C6/4 B5/4 G5/8 A5/4 B5/4 D6/8 -/4 E5/4 G5/4 A5/4 D6/20")


def arcade_cabinet():
    t = Tune().line("B5/2 E6/8 -/6")                           # a coin
    for bar in ("C5 E5 G5 C6 G5 E5", "A4 C5 E5 A5 E5 C5", "F4 A4 C5 F5 A5 C6", "G4 B4 D5 G5 B5 D6"):
        for name in bar.split():
            t.play(name, 3)
    return t.line("C6/4 -/2 C6/2 -/2 E6/14")


def submarine():
    return Tune().line("E6/3 -/9 E6/3 -/9 D5/6 G5/6 A5/3 B5/9 G5/6 A5/3 F#5/9 -/3 E5/6 A5/6 B5/3 C6/9 A5/6 B5/3 G5/14")


def lava_lamps():
    t = Tune()
    for name in ("E5", "G5", "D5", "A5", "F#5"):               # blobs: up slowly, and over
        t.play(n(name) - 2, 2).play(n(name) - 1, 2).play(name, 10).rest(2)
    return t.line("B5/8 A5/4 F#5/4 E5/18")


ANIMATIONS = {"liftoff": liftoff, "campfire": campfire, "visitors": visitors, "lighthouse": lighthouse,
              "blocks": blocks, "night-drive": night_drive, "orbit": orbit, "power-on": power_on, "strike": strike, "aero": aero,
              "turkey": turkey, "pipes": pipes, "dolphin": dolphin, "warp": warp}
PICTURES = {"sunset-tower": sunset, "carrier": carrier, "radar": radar, "night-pass": night_pass, "beacon": beacon,
            "city-lights": city, "aurora": aurora, "ground-station": ground, "terminal": terminal, "operator": operator,
            "handheld": handheld, "sky-island": sky_island, "vacuum-tubes": vacuum_tubes, "dish-array": dish_array, "rover": rover, "table-radio": table_radio, "meadow": meadow, "aquarium": aquarium,
            "eco-city": eco_city, "arcade-cabinet": arcade_cabinet, "submarine": submarine, "lava-lamps": lava_lamps}


def tones():
    """{name: "note.length note.length ..."}"""
    out = {}
    for name, compose in {**ANIMATIONS, **PICTURES}.items():
        t = compose()
        assert len(t.notes) <= MOST and all(0 <= note <= 45 and 1 <= length <= 255 for note, length in t.notes), (name, len(t.notes))
        assert t.step <= 128, (name, t.step)                   # no longer than the animation, so starting takes no longer
        assert t.notes[0][0] and t.notes[-1][0], name
        out[name] = " ".join(f"{note}.{length}" for note, length in t.notes)
    return out


def preview(folder):
    """The art with its tone, a video for each."""
    import array
    import subprocess
    import wave
    from pathlib import Path
    here, folder, rate = Path(__file__).resolve().parent, Path(folder), 48000
    folder.mkdir(parents=True, exist_ok=True)
    jobs = []
    for name, tune in tones().items():
        samples, phase = array.array("h"), 0.0
        for part in tune.split():
            note, length = map(int, part.split("."))
            for _ in range(length * STEP_MS * rate // 1000):
                phase += 2 * math.pi * (HZ[note - 1] if note else 0) / rate
                samples.append(int(9000 * math.sin(phase)) if note else 0)
        samples.extend([0] * (rate * 6 // 10))
        with wave.open(str(folder / f"{name}.wav"), "wb") as w:
            w.setnchannels(1); w.setsampwidth(2); w.setframerate(rate); w.writeframes(samples.tobytes())
        moving = name in ANIMATIONS
        picture = here / ("animations" if moving else "pictures") / f"{name}.{'gif' if moving else 'png'}"
        scale = 8 if moving else 4
        jobs.append(subprocess.Popen(["ffmpeg", "-y", "-loglevel", "error", *(["-ignore_loop", "1"] if moving else ["-loop", "1", "-framerate", "50"]),
                                      "-i", str(picture), "-i", str(folder / f"{name}.wav"), "-t", f"{len(samples) / rate}",
                                      "-vf", f"fps=50,scale=iw*{scale}:ih*{scale}:flags=neighbor,tpad=stop_mode=clone:stop_duration=1",
                                      "-pix_fmt", "yuv420p", "-c:a", "aac", "-b:a", "128k", str(folder / f"{name}.mp4")]))
    assert not any(job.wait() for job in jobs)


if __name__ == "__main__":
    import sys
    for name, tune in tones().items():
        parts = [tuple(map(int, p.split("."))) for p in tune.split()]
        print(f"{name:15} {len(parts):2} notes  {sum(d for _, d in parts) * STEP_MS / 1000:.2f} s")
    if len(sys.argv) > 1:
        preview(sys.argv[1])
