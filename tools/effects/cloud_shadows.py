"""Writes the cloud shadows' effect file (tickets 1521, 1550): code-made,
not drawn.

    python tools/effects/cloud_shadows.py [--sheet <png>]

Writes `assets/effects/cloud_shadows.ron`: the puffs of every cloud, from
which the game works out each frame while it runs (ADR-0147,
`crates/content/src/effect/clouds.rs`): 256 frames of 256 x 256 pixels, a
seamless loop at 8 frames a second (32 s) that tiles in every direction.
Needs numpy.

`--sheet <png>` also draws all 256 frames here, 16 across (4096 x 4096
pixels), to compare with the game's: the formula below is the one the
game's code follows. Never commit that picture (ADR-0146). Needs Pillow.

The look is Nick's choice in `docs/design/look-and-feel.md`, *Cloud
shadows* (round 3's style 1, "cumulus"). The cloud shadows are the one
effect the game's own code makes, by his exception to *Motion is drawn by
an artist*. Each cloud is a cluster of soft round puffs, like a cumulus seen
from above. The whole sky drifts right one pixel a frame (half a 16 px tile a
second), so it moves one frame's width a loop. Each puff swells, shrinks and
wanders a little on cycles that divide the loop, so the shapes change
slowly and the loop is seamless. The shade is one flat tone, ByteWright's
shadow colour at the darkness of its *Weather Overlays* loop. The same seed
always makes the same file.
"""
import sys
from pathlib import Path

import numpy as np

OUT = Path(__file__).resolve().parents[2] / "assets/effects/cloud_shadows.ron"

SIDE = 256  # a frame's side in pixels: 16 tiles, the tiling period
FRAMES = 256  # one period of drift at a pixel a frame
FPS = 8
COLUMNS = 16  # frames across the --sheet picture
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
    the seed in this order, so the same seed makes the same file)."""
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


FILE = """\
// Cloud shadows drifting over the battle map (tickets 1521, 1550): soft
// shade of passing clouds. The one effect the game's own code makes, not
// cut from a pack: it has no picture, and the game works each frame out
// from these puffs while it runs (ADR-0147, crates/content/src/effect/
// clouds.rs). A seamless 32 s loop.
//
// Written by `python tools/effects/cloud_shadows.py`: change the numbers
// there and run it, never here. Format: assets/effects/README.md.
(
    frame_px: ({side}, {side}),
    frames: {frames},
    fps: {fps},
    // Shade on the ground: Options can keep it off the units (1550).
    ground: true,
    // The Playdate (Reduced) and below show none (0096).
    motion: (stills: {{Reduced: (show: Nothing), Minimal: (show: Nothing)}}),
    clouds: (
        ink: {ink},
        alpha: {alpha},
        threshold: {threshold},
        // A puff: (x, y, radius, swells a loop, the swell's phase, how far
        // it wanders, wanders a loop, the wander's phase).
        puffs: [
{puffs}
        ],
    ),
)
"""


def row(p):
    """One puff as the effect file writes it: every number in full."""
    numbers = (p["x"], p["y"], p["r"], p["k"], p["ph"], p["wob"], p["wk"], p["wph"])
    return "            (" + ", ".join(repr(n.item() if hasattr(n, "item") else n) for n in numbers) + "),"


def main():
    puffs = sky()
    text = FILE.format(
        side=SIDE,
        frames=FRAMES,
        fps=FPS,
        ink=repr(INK),
        alpha=ALPHA,
        threshold=THRESHOLD,
        puffs="\n".join(row(p) for p in puffs),
    )
    OUT.write_text(text, encoding="utf-8", newline="\n")
    print(f"{OUT}: {len(puffs)} puffs")
    if "--sheet" in sys.argv:
        from PIL import Image

        out = Path(sys.argv[sys.argv.index("--sheet") + 1])
        sheet = np.zeros((SIDE * FRAMES // COLUMNS, SIDE * COLUMNS, 4), np.uint8)
        sheet[..., 0], sheet[..., 1], sheet[..., 2] = INK
        for frame in range(FRAMES):
            at, col = divmod(frame, COLUMNS)
            sheet[at * SIDE:(at + 1) * SIDE, col * SIDE:(col + 1) * SIDE, 3] = shade(puffs, frame)
        Image.fromarray(sheet, "RGBA").save(out)
        print(f"{out}: {FRAMES} frames of {SIDE} x {SIDE}")


if __name__ == "__main__":
    main()
