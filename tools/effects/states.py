"""Cuts and recolours the element states' sheets (ticket 1535) from
ByteWright's Pixel VFX & SFX Mega Pack into the private art.

    python tools/effects/states.py [<assets-private folder>]

Reads `library/bytewright/effects/pixel-vfx-sfx-mega-pack/effects/` of the
private repository (`cargo shuyi private-assets --library`) and writes
`game/effects/states/<id>.png` there, the sheets `assets/data/states.ron`
names. Each recolour is `docs/design/look-and-feel.md`'s, *The states on a
tile*: the ripples soft water blues, the ice sheet pale, the steam white,
the oil black. The game draws none of these pixels; this only cuts the
artist's frames and swaps their colours. Never commit what it writes here:
it is bought art (ADR-0040).
"""
import json
import sys
from pathlib import Path

from PIL import Image

PRIVATE = Path(sys.argv[1] if len(sys.argv) > 1 else "assets-private")
PACK = PRIVATE / "library/bytewright/effects/pixel-vfx-sfx-mega-pack/effects"
OUT = PRIVATE / "game/effects/states"


def sheet(path):
    """A pack sheet and its numbers (frame size, rows, ms, anchor)."""
    meta = json.loads((PACK / f"{path}.json").read_text())
    return Image.open(PACK / f"{path}.png").convert("RGBA"), meta


def frame(img, meta, row, i):
    w, h = meta["frame_w"], meta["frame_h"]
    return img.crop((i * w, row * h, (i + 1) * w, (row + 1) * h))


def recolour(img, fn):
    out = img.copy()
    px = out.load()
    for y in range(out.height):
        for x in range(out.width):
            if px[x, y][3]:
                px[x, y] = fn(px[x, y])
    return out


def strip(frames, size):
    """Frames side by side in one row, each centred in a `size` square."""
    out = Image.new("RGBA", (size * len(frames), size))
    for i, f in enumerate(frames):
        out.alpha_composite(f, (i * size + (size - f.width) // 2, (size - f.height) // 2))
    return out


def rows(*strips):
    out = Image.new("RGBA", (max(s.width for s in strips), sum(s.height for s in strips)))
    y = 0
    for s in strips:
        out.alpha_composite(s, (0, y))
        y += s.height
    return out


def lum(px):
    r, g, b, _ = px
    return (r * 3 + g * 6 + b) // 10


# The ripple's rings, lighter than the puddle (1440's round 6).
SOFT = {(255, 255, 255): (176, 216, 244), (205, 245, 255): (150, 200, 240),
        (134, 214, 245): (118, 186, 238), (68, 150, 216): (62, 138, 210)}
# The puddle's blue, as pale ice (round 3).
ICE = {(76, 155, 230): (176, 222, 246)}
# The calm pool's rim, which the flat inside leaves out (round 4).
RIM = {(34, 12, 48), (90, 24, 104), (240, 90, 208)}
# The pool's moving sheen, in its two tones (round 4, B).
SHEEN = {(255, 208, 244), (255, 255, 255), (164, 42, 160)}
DEEP = (44, 36, 50)


def swap(table):
    return lambda px: table.get(px[:3], px[:3]) + (px[3],)


def white(px):
    v = lum(px)
    return ((250, 250, 250) if v > 150 else (214, 218, 224) if v > 100 else (168, 174, 186)) + (px[3],)


def oil(px):
    v = lum(px)
    c = (150, 140, 170) if v > 200 else (78, 66, 86) if v > 140 else (44, 36, 50) if v > 80 else (24, 19, 28)
    return c + (px[3],)


def keep(img, colours, inside):
    """`img` with only the pixels whose colour is (`inside`) or isn't in `colours`."""
    out = img.copy()
    px = out.load()
    for y in range(out.height):
        for x in range(out.width):
            if px[x, y][3] and (px[x, y][:3] in colours) != inside:
                px[x, y] = (0, 0, 0, 0)
    return out


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    # Wet: the thaw puddle's first frame. Frozen: the same, pale, and its
    # white crack (the third frame).
    thaw, tm = sheet("4_elements/thawcrack/standard/thawcrack_standard_ice_32px")
    frame(thaw, tm, 0, 0).save(OUT / "puddle.png")
    pale = [recolour(frame(thaw, tm, 0, i), swap(ICE)) for i in (0, 2)]
    strip(pale, 32).save(OUT / "ice.png")
    # The ripple's rings, small to large, no drop or splash, each centred in
    # 64 px: 16, 24, 32 and 48 px (small), then 64 (standard).
    rings = []
    for var, size, frames in [("small", 16, range(9, 12)), ("small", 24, range(9, 12)),
                              ("small", 32, range(9, 13)), ("small", 48, range(7, 12)),
                              ("standard", 64, range(8, 13))]:
        img, meta = sheet(f"4_elements/ripple/{var}/ripple_{var}_water_{size}px")
        rings += [recolour(frame(img, meta, 0, i), swap(SOFT)) for i in frames]
    strip(rings, 64).save(OUT / "ripple.png")
    # Frozen's cold mist, as it is.
    mist, _ = sheet("4_elements/coldmist/standard/coldmist_standard_ice_24px")
    mist.save(OUT / "mist.png")
    # Steam: the smoke cloud, white.
    smoke, _ = sheet("2_explosions_and_fire/smoke/standard/smoke_standard_smoke_32px")
    recolour(smoke, white).save(OUT / "steam.png")
    # Charged: the big static field and its crackling ring, as they are.
    field, _ = sheet("3_magic/staticfield/standard/staticfield_standard_storm_24px")
    field.save(OUT / "static.png")
    ring, _ = sheet("3_magic/electric/sparse/electric_sparse_ice_24px")
    ring.save(OUT / "crackle.png")
    # Oil: the calm pool black, in three rows: the whole pool (its rim),
    # its inside flat and dark, and its moving sheen.
    pool, _ = sheet("4_elements/lava/calm/lava_calm_void_32px")
    flat = recolour(keep(pool, RIM, False), lambda px: DEEP + (px[3],))
    sheen = recolour(keep(pool, SHEEN, True), oil)
    rows(recolour(pool, oil), flat, sheen).save(OUT / "oil.png")


if __name__ == "__main__":
    main()
