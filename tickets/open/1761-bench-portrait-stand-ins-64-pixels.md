---
id: "1761"
title: "The Playdate bench draws a portrait of the real size: the public stand-in portraits become 64 x 64"
type: infra
milestone: M1 Engine
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
blocks: ["1248"] # it plans engine work on the portrait cost this one measures again
nick_input: none
completed:
---

# 1761 — The Playdate bench draws a portrait of the real size: the public stand-in portraits become 64 x 64

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)). CI's `bench` job
(`docs/targets.md`) has the scenario `dialogue-portrait` over the Playdate's
budget of 2,000,000 instructions a frame: 2,554,754 at frame 258. Of those,
839,680 draw the lead's portrait (`Columns::bits` in the engine's
`crates/ui/src/frame/onebit.rs`: 2,048 calls at 410 each).

Much of that cost comes from the bench's stand-in picture. The bench has no
bought art, so it draws the public stand-ins in `assets/portraits/`
(`lead_f`, `lead_m`), and all 10 are 32 × 32. All 120 real portraits are
64 × 64. The Playdate's build doubles every portrait (`KINDS` in
`crates/content/src/playdate_images.rs`), and its dialogue screen shows it in
a box of 128 × 128 pixels (`BUST` in
`crates/ui/src/screens/dialogue/playdate.rs`):

| Portrait | PNG | Converted | On screen | The renderer's path |
| --- | --- | --- | --- | --- |
| real | 64 × 64 | 128 × 128 | 128 × 128 | `Columns::Run`, pixel for pixel |
| stand-in | 32 × 32 | 64 × 64 | 128 × 128 | `Columns::Table`, stretched, slower |

In the same bench a fight's pictures cost about 83 instructions a call. At
that rate the portrait falls to about 170,000 and the costliest frame to
about 1.89 million, under budget. **That is an estimate**: only CI's bench
confirms it (Valgrind doesn't run on Windows). The device draws the real
portraits, so nothing gets faster for a player; the gate gets honest, and
1248 loses a cost that real portraits don't have.

A build with the bought art can show a second face, which the bench doesn't:
about 170,000 more a frame.

**Other tickets.** 1248 plans engine work partly for this portrait, so it waits
for this one (`blocks`). Either order works with the others:
- 1622 makes the bench redraw only what changed. If it is done and has taken
  the key out of `KNOWN_OVER`, step 6 has no key to remove.
- 0185 moves `KNOWN_OVER` from `ci.yml` to `bench/known-over.txt`. If it is
  done, edit that file instead.
- 1300 brings the bench's Playdate heap down (9.6 MB of 10 in the battles).
  The bigger stand-ins add about 0.1 MB to it, an estimate; see step 6.

## Nick input

None.

## Scope

**In:**
- The 10 PNGs in `assets/portraits/lead_f/` and `lead_m/` at 64 × 64, each
  pixel doubled.
- The tests, snapshots and docs that state the old size.
- `KNOWN_OVER`, `docs/targets.md` and ticket 1248, from the PR's bench.

**Out (do not do):**
- `assets-test/portraits/` (`test_lord`, `test_knight`): they stay 32 × 32, so
  a portrait that must be enlarged stays tested.
- The budget, the engine, and the scale in `KINDS`.
- The fighters' stand-ins in `assets/battlers/`.
- New art: these stay the same placeholder faces.

## Implementation steps

Expected size: about 60 lines of tests and docs, plus pictures and snapshots.
Run `cargo shuyi private-assets` first: some snapshots are private.

1. **The pictures.** Double each PNG with nearest-neighbor sampling, keeping
   RGBA and full transparency (Pillow:
   `im.resize((64, 64), Image.NEAREST)`). No tool in the repository makes
   these files; don't commit a script.
2. **Tests that state the size:**
   - `embedded_placeholders_load` (`crates/content/src/portrait/tests.rs`):
     64 × 64 for the two leads, 32 × 32 for the two test characters.
   - `a_portrait_draws_one_screen_pixel_a_picture_pixel`
     (`crates/playdate/src/pictures.rs`): source 64 × 64, destination and both
     loops 128. Fix its comment, and the "64 × 64 for a 32 × 32 image" comment
     in `the_playdates_converted_pictures_are_found_by_their_pngs_ids`.
   - `the_command_makes_what_the_playdates_build_makes`
     (`crates/tools/src/playdate_images.rs`): the lead's face is 128 × 128, its
     `.1bit` and each style's PNG.
   - `a_touched_up_picture_is_copied_not_converted` (same file): it copies
     `lead_m`'s face, so the converted `sad` is 128 × 128.
   - `the_playdate_table_is_assets_without_what_it_leaves_out`
     (`crates/content/src/bundle.rs`): `bitmap("portraits/lead_f/happy.png")`
     is `Some((128, 128, 4, true))`.
   - `crates/ui/src/portrait/tests.rs` needs no change: its 32 × 32 is
     `test_lord`'s.
3. **A guard.** In `the_command_makes_what_the_playdates_build_makes`, which
   already converts the public `assets/` folder, check that **every**
   `portraits/*/*.1bit` it wrote is 128 × 128, and that there are at least 10.
   The message says that a stand-in must be as big as a real portrait, or the
   bench measures the stretching path.
4. **Snapshots.** Those that name `portraits/lead_…` change `0,0 32x32` to
   `0,0 64x64` and nothing else; a changed position or size on screen is a
   mistake.
   - Public: 10 files, under `crates/ui/src/screens/lead_select/snapshots/` and
     `crates/ui/tests/it/snapshots/`. `cargo insta accept` takes them.
   - Private: 5 files in `assets-private/content/tests/snapshots/`
     (`it__places__…` and `it__title_cinematic__…`). `cargo insta accept` skips
     that git-ignored folder: put each `.snap.new` in place by hand. They land
     as a private pull request with its pin file (the `content-change` skill).
5. **`assets/portraits/README.md`**, *How it's drawn*: the lead's 64 × 64
   placeholders are drawn at 4×, as a bust is; the 32 × 32 test portraits of
   `assets-test/` at 8×. Where it introduces `lead_m` and `lead_f`, say they
   are kept at the real portraits' size, and why.
6. **The bench.** Push, then read `dialogue-portrait` on the Playdate in the
   PR's `bench` table.
   - At or under 2,000,000: take
     `playdate/frame-instructions/dialogue-portrait` out of `KNOWN_OVER` in
     `.github/workflows/ci.yml`.
   - Still over: keep the key, and write in 1248 the new number and what the
     frame's Callgrind dump (the `bench-report` artifact) shows as slow.
   - Check the Playdate's peak heap in every scenario too. If one goes over
     10 MB, 1300 must land first: add it to `blocked_by` and stop. Never add a
     heap key to `KNOWN_OVER`.
7. **`docs/targets.md`**: the scenario's two rows, with the date and the PR they
   were measured in; and the *Over budget* sentence that a portrait takes
   2.7 million more, with the portrait's new cost from the dump.
8. **Ticket 1248**: its table and the paragraph under it say that the portrait
   takes 2.7 million and more than the budget by itself. That is out of date
   (0.84 million before this ticket). Put in the new numbers. If the scenario
   is under budget, say that the portrait has left that ticket's scope.

## Acceptance criteria

- [ ] All 10 PNGs in `assets/portraits/` are 64 × 64, and every 2 × 2 block of
      each is one pixel of the old file (checked once; say how in the PR body).
- [ ] `assets-test/portraits/` is unchanged.
- [ ] Putting one 32 × 32 file back makes step 3's check fail with its message.
- [ ] The snapshot diffs change only the portrait's source rectangle.
- [ ] The PR body gives `dialogue-portrait`'s costliest Playdate frame before
      and after, and `KNOWN_OVER` names it only if it is still over.
- [ ] No budget in `targets/` changed, and every Playdate peak heap is under
      10 MB.
- [ ] 1248 and `docs/targets.md` give the measured numbers.
- [ ] The ticket changes no game system, so the GDD stays as it is.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: steps 2 and 3.
- Snapshot: step 4, public and private.
- CI: the `bench` job's table.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
