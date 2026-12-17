"""Writes the Cedar Camp variants used by the website's environment showcase.

Run from the repository root: python website/capture/make-levels.py
Each variant changes only the level's environment settings. The Traveler is
swapped for a small lavender tuft with the Player role, so play mode frames
the camp the same way without a character in the shot.
"""

import json
import pathlib

ROOT = pathlib.Path(__file__).resolve().parents[2]
OUT = ROOT / "website" / "capture" / "levels"

VARIANTS = {
    "day": {"light": "Day", "beams": 1.0, "haze": 0.6},
    "sunset": {"light": "Sunset", "beams": 1.0, "haze": 0.8},
    "night": {"light": "Night", "fireflies": True},
    "rain": {"light": "Day", "rain": 1.6, "storm": 1.0, "fog": 0.4, "wind": 1.2, "beams": 0.0},
    "snow": {"light": "Day", "snowfall": 1.2, "wind": 0.5, "beams": 0.6, "snow_field": True},
    "fog": {"light": "Day", "fog": 1.6, "beams": 0.9, "haze": 1.0},
}

WATERSIDE = ["lily-pond-park", "lighthouse-point", "maple-isle"]


def snow_field():
    width, depth = 28, 19
    cols, rows = width * 4, depth * 4
    return {
        "size": [width, depth],
        "heights": [0] * ((cols + 1) * (rows + 1)),
        "tiles": ["Snow"] * (cols * rows),
    }


def main():
    base = json.loads((ROOT / "levels" / "cedar-camp.mini.json").read_text(encoding="utf-8"))
    OUT.mkdir(parents=True, exist_ok=True)
    for name, settings in VARIANTS.items():
        level = json.loads(json.dumps(base))
        settings = dict(settings)
        if settings.pop("snow_field", False):
            level["field"] = snow_field()
        level.update(settings)
        hero = next(o for o in level["objects"] if o["role"] == "Player")
        hero.update(name="Lavender 3", kind="Lavender", scale=0.7)
        path = OUT / f"cedar-{name}.mini.json"
        path.write_text(json.dumps(level, indent=2) + "\n", encoding="utf-8")
        print(path.relative_to(ROOT))
    # The waterside samples open on a start screen. Turn it off so play mode
    # shows the scene itself.
    for name in WATERSIDE:
        level = json.loads((ROOT / "levels" / f"{name}.mini.json").read_text(encoding="utf-8"))
        for screen in level.get("screens", [])[:1]:
            screen["enabled"] = False
        path = OUT / f"{name}.mini.json"
        path.write_text(json.dumps(level, indent=2) + "\n", encoding="utf-8")
        print(path.relative_to(ROOT))


if __name__ == "__main__":
    main()
