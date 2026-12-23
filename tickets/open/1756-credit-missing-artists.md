---
id: "1756"
title: "The credits screen names every artist of the packs the game ships"
type: content
milestone: M8 Release
model: sonnet-5 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1756 — The credits screen names every artist of the packs the game ships

## Context

Found by the full audit of 2026-12-22 ([report](../../docs/research/2026-12-22-full-audit.md)).
Nick's rule is that every artist, musician and sound designer is credited,
even when the license doesn't ask for it.

- **The real miss: Inazuma.** The `tiny_tales` credit in
  `assets/data/credits.ron` names Rayane Félix, Lunatic Red and Kodots Games
  Studio. The license files of *Battlers 2: Elemental Forces* and *Battlers
  5: Faith and Evil* both say "Artist Credits: Lunatic Red, Inazuma". The
  game's `guard`, `retainer`, `cleric`, `mage`, `fire_elemental` and
  `frost_elemental` combat pictures come from those two packs.
- **Courtesy.** The Fusion Pixel credit names TakWolf alone, though the font
  combines Ark Pixel, Galmuri and Cubic 11 (`assets/NOTICES-game.txt` says
  so). Nine faces are made with Character Generator EX, whose maker,
  Mechwolf Productions, is only in the purchase record; its license asks for
  no credit.

No test catches this: they match a credit to its source link
(`every_third_party_asset_has_a_credit`) or to its files
(`every_bought_file_has_a_credit`), never to its artists.

## Nick input

None.

## Scope

**In:**
- `credits.ron`: the `author` of `tiny_tales` and `fusion_pixel`.
- `THIRD_PARTY_ASSETS.md`: the Mega Tiles purchase record's *Credits named in
  the packs*, and the last sentence of the Tiny Tales row under *Shipped
  items* ("Credited as Megatiles, with the artists the packs name: …").
- `assets/NOTICES-game.txt`'s Fusion Pixel author line, to match.
- One line in the `content-change` skill.

**Out (do not do):**
- Writing the notices and the table from one source: 0187. Either order: if
  0187 is done, edit the one place it keeps and run its command.
- Any change to a license, a `source` link or a `private` file list.
- The disclosure of machine-made work (0907).

## Implementation steps

Expected size: about 20 lines.

1. Read the "Artist Credits" lines of the packs in use, in the private
   repository's `library/tiny-tales/licences/` (`cargo shuyi private-assets
   --library`; on Nick's machine, `D:\tactical-rpg\assets-private\library\`).
   What they said on 2026-12-22, for the packs in the Tiny Tales row:

   | Packs | Artists |
   | ----- | ------- |
   | *Heroes: A New Beginning* | portraits and still battlers Rayane Félix; side-view battlers and map sprites Kodots Games Studio |
   | *Heroes 2: Rebellious Souls* | portraits and still battlers Lunatic Red, Rayane Félix; the rest Kodots Games Studio |
   | *Battlers 2*, *Battlers 5* (and 1, 3, 4) | Lunatic Red, Inazuma |
   | *Faith and Evil NPC*, *Elemental NPC* | Kodots Games Studio |
   | *Human NPC Knights*, *Human NPC Advanced* | Rayane Félix |
   | *World Map*, *Overworld*, *Dungeons*, *Battlebacks Vol.1*, the generator's base parts (its EULA file) | Rayane Félix |

   Check the row first for a pack added since.
2. `tiny_tales`'s `author` becomes "Megatiles (artists: Rayane Félix, Lunatic
   Red, Inazuma, Kodots Games Studio; Character Generator EX by Mechwolf
   Productions)".
3. `fusion_pixel`'s `author` names TakWolf, then the other makers: Ark Pixel
   is TakWolf's too, Galmuri is Lee Minseo's (its text in
   `assets/fonts/FusionPixel-LICENSE.txt`). The bundled text doesn't name
   Cubic 11's own author, only the M+ fonts it builds on: find the project
   from Fusion Pixel's page, take the name as written there, and put the
   link in the PR. If no name is given, credit "the Cubic 11 authors".
   Give `NOTICES-game.txt` the same names.
4. In `THIRD_PARTY_ASSETS.md`, write the purchase record per pack as the
   license files do. Today it gives every map sprite to Kodots Games Studio
   and puts only "*Wild Beasts* and other battler packs" under Inazuma. Add
   Inazuma to the row's last sentence.
5. In the `content-change` skill, where the bought art's credit is explained
   (`every_bought_file_has_a_credit`), add: when a pack's first file enters
   the game, copy the "Artist Credits" lines of its license file into the
   credit's `author`. Run `pwsh -File scripts/sync-agent-skills.ps1 -Check`.
6. The demo's copy: `crates/content/demo/bundle.txt` has three `swap
   data/credits.ron:` lines that match text of the `private` list, so leave
   that list's lines as they are.
7. Look at the credits screen with the bought art (`cargo shuyi frame-png`,
   built with `--features private-assets`): the entry is word-wrapped
   (`rows` in `crates/ui/src/screens/credits.rs`), so check only that no
   name is cut. The picture stays out of the public PR.

## Acceptance criteria

- [ ] `grep -n Inazuma assets/data/credits.ron THIRD_PARTY_ASSETS.md` finds
      the credit, the purchase record and the row.
- [ ] The Fusion Pixel credit names the makers of all three fonts, and the PR
      links where Cubic 11's was found.
- [ ] Every artist in the license files of the packs in the Tiny Tales row is
      in the credit (the PR lists pack and artists).
- [ ] The credits screen shows both entries whole.
- [ ] The demo's tests pass with `bundle.txt` unchanged.
- [ ] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: in `crates/content/src/credits.rs`'s
  `the_embedded_file_loads_and_merges_with_the_audio_manifest`, the
  `tiny_tales` author contains each of the four artists' names.
- Snapshot: `crates/ui/tests/it/credits.rs`'s, re-recorded only if the
  longer font credit moves a row they show.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
