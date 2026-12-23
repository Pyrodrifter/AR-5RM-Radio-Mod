"""Paste into Blender's Text Editor or call from outside: load(folder) returns the functions in scenes.py."""
import json


def load(folder):
    g = {"__name__": "scenes"}
    with open(folder + "/scenes.py", encoding="utf8") as f:
        exec(compile(f.read(), "scenes.py", "exec"), g)
    with open(folder + "/letters.json", encoding="utf8") as f:
        g["LOGO"].update(json.load(f))
    return g
