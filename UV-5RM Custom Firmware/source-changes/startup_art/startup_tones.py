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


ANIMATIONS = {"liftoff": liftoff, "campfire": campfire, "visitors": visitors, "lighthouse": lighthouse}
PICTURES = {"sunset-tower": sunset, "carrier": carrier, "radar": radar, "night-pass": night_pass, "beacon": beacon,
            "city-lights": city, "aurora": aurora, "ground-station": ground, "terminal": terminal, "operator": operator}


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
