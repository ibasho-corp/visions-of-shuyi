"""Copies the element marks' and the pair reactions' sheets (ticket 1536)
from ByteWright's packs into the private art.

    python tools/effects/reactions.py [<assets-private folder>]

Reads `library/bytewright/effects/` of the private repository (`cargo shuyi
private-assets --library`) and writes `game/effects/marks/<element>.png`
(the runes pack's 16 px element marks) and `game/effects/bursts/<id>.png`
(the Mega Pack's bursts), the sheets `assets/data/bursts.ron` names. The
choices are `docs/design/look-and-feel.md`'s, *A mark on a unit* and *When
a reaction fires*. The files are the artist's, only renamed; never commit
what it writes here: it is bought art (ADR-0040).
"""
import shutil
import sys
from pathlib import Path

PRIVATE = Path(sys.argv[1] if len(sys.argv) > 1 else "assets-private")
LIBRARY = PRIVATE / "library/bytewright/effects"
GAME = PRIVATE / "game/effects"

MARKS = {
    "fire": "infernal",
    "ice": "frost",
    "lightning": "storm",
    "water": "ether",
    "wind": "verdant",
    "oil": "earth",
}

# Overload's explosion is the fire spell's sheet already (`fire`).
BURSTS = {
    "melt": "4_elements/thawcrack/standard/thawcrack_standard_ice_24px",
    "vaporize": "4_elements/steam/single/steam_single_white_24px",
    "ignite": "2_explosions_and_fire/emberburst/standard/emberburst_standard_fire_32px",
    "frozen": "6_status_and_movement/freeze/small/freeze_small_ice_24px",
    "charged": "3_magic/arc/standard/arc_standard_ice_32px",
    "brittle": "4_elements/shatter/small/shatter_small_ice_16px",
    "washed_off": "4_elements/splash/small/splash_small_water_24px",
    "swirl": "4_elements/gust/standard/gust_standard_white_24px",
}


def main():
    marks = GAME / "marks"
    marks.mkdir(parents=True, exist_ok=True)
    for element, rune in MARKS.items():
        src = LIBRARY / "spell-circles-and-runes/05_spells/status_marks16" / f"{rune}.png"
        shutil.copyfile(src, marks / f"{element}.png")
    bursts = GAME / "bursts"
    bursts.mkdir(parents=True, exist_ok=True)
    for reaction, path in BURSTS.items():
        src = LIBRARY / "pixel-vfx-sfx-mega-pack/effects" / f"{path}.png"
        shutil.copyfile(src, bursts / f"{reaction}.png")


if __name__ == "__main__":
    main()
