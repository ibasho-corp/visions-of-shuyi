"""Makes the cloud shadows' frame sheet (ticket 1521): code-made, not drawn.

    python tools/effects/cloud_shadows.py [<assets-private folder>]

Writes `game/effects/cloud_shadows.png` in the private repository: 256
frames of 256 x 256 pixels, 16 across, a seamless loop at 8 frames a
second (32 s) that tiles in every direction. Needs numpy and Pillow.

The look is Nick's choice in `docs/design/look-and-feel.md`, *Cloud
shadows* (round 3's style 1, "cumulus"). The cloud shadows are the one
effect the game's own code makes, by his exception to *Motion is drawn by
an artist*. Each cloud is a cluster of soft round puffs, like a cumulus seen
from above. The whole sky drifts right one pixel a frame (half a 16 px tile a
second), so it moves one frame's width a loop. Each puff swells, shrinks and
wanders a little on cycles that divide the loop, so the shapes change
slowly and the loop is seamless. The shade is one flat tone, ByteWright's
shadow colour at the darkness of its *Weather Overlays* loop. The same seed
always makes the same sheet.
"""
import sys
from pathlib import Path

import numpy as np
from PIL import Image

PRIVATE = Path(sys.argv[1] if len(sys.argv) > 1 else "assets-private")
OUT = PRIVATE / "game/effects/cloud_shadows.png"

SIDE = 256  # a frame's side in pixels: 16 tiles, the tiling period
FRAMES = 256  # one period of drift at a pixel a frame
COLUMNS = 16
INK = (20, 24, 38)  # the shadow's colour, #141826
ALPHA = 62  # its darkness, of 255
THRESHOLD = 0.55  # where a puff field counts as shade
SEED = 1521

CLOUDS = 11  # clouds in a frame
PUFFS = (7, 12)  # puffs a cloud, at least and at most
SPREAD = 24  # how far a cloud's puffs lie from its middle, in pixels
RADIUS = (7, 17)  # a puff's radius, in pixels
FRINGE = 6  # small puffs at each cloud's edge: a ragged outline
FRINGE_RADIUS = (5, 9)
FRINGE_SPREAD = (0.55, 0.95)  # times SPREAD


def puff(rng, x, y, radius, swells, wander=(2, 6)):
    """One puff: where it sits, how big, and its slow cycles (drawn from
    the seed in this order, so the same seed makes the same sheet)."""
    return {
        "x": x,
        "y": y,
        "r": radius,
        "k": int(rng.integers(1, swells)),  # swell cycles a loop
        "ph": rng.random() * 2 * np.pi,
        "wob": rng.uniform(*wander),
        "wk": int(rng.integers(1, 3)),  # wander cycles a loop
        "wph": rng.random() * 2 * np.pi,
    }


def sky():
    """Every puff of every cloud, from the seed."""
    rng = np.random.default_rng(SEED)
    puffs = []
    for _ in range(CLOUDS):
        cx, cy = rng.random(2) * SIDE
        for _ in range(rng.integers(*PUFFS, endpoint=True)):
            ang = rng.random() * 2 * np.pi
            dist = rng.random() ** 0.7 * SPREAD
            radius = rng.uniform(*RADIUS)
            puffs.append(puff(rng, cx + np.cos(ang) * dist, cy + np.sin(ang) * dist, radius, 3))
        for _ in range(FRINGE):
            ang = rng.random() * 2 * np.pi
            dist = SPREAD * rng.uniform(*FRINGE_SPREAD)
            radius = rng.uniform(*FRINGE_RADIUS)
            puffs.append(puff(rng, cx + np.cos(ang) * dist, cy + np.sin(ang) * dist, radius, 4, (2, 5)))
    return puffs


def shade(puffs, frame):
    """The frame's shade: ALPHA where the puffs' field passes THRESHOLD."""
    yy, xx = np.mgrid[0:SIDE, 0:SIDE].astype(np.float32)
    field = np.zeros((SIDE, SIDE), np.float32)
    t = 2 * np.pi * frame / FRAMES
    for p in puffs:
        r = p["r"] * (1 + 0.22 * np.sin(p["k"] * t + p["ph"]))
        px = p["x"] + frame + p["wob"] * np.cos(p["wk"] * t + p["wph"])
        py = p["y"] + p["wob"] * 0.6 * np.sin(p["wk"] * t + p["wph"])
        dx = (xx - px + SIDE / 2) % SIDE - SIDE / 2  # wrapped: the frame tiles
        dy = (yy - py + SIDE / 2) % SIDE - SIDE / 2
        field += np.exp(-(dx**2 + dy**2) / (r * r))
    return np.where(field >= THRESHOLD, ALPHA, 0).astype(np.uint8)


def main():
    puffs = sky()
    sheet = np.zeros((SIDE * FRAMES // COLUMNS, SIDE * COLUMNS, 4), np.uint8)
    sheet[..., 0], sheet[..., 1], sheet[..., 2] = INK
    for frame in range(FRAMES):
        row, col = divmod(frame, COLUMNS)
        sheet[row * SIDE:(row + 1) * SIDE, col * SIDE:(col + 1) * SIDE, 3] = shade(puffs, frame)
    OUT.parent.mkdir(parents=True, exist_ok=True)
    Image.fromarray(sheet, "RGBA").save(OUT)
    print(f"{OUT}: {FRAMES} frames of {SIDE} x {SIDE}")


if __name__ == "__main__":
    main()
