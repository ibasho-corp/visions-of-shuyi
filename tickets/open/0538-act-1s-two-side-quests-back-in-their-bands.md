---
id: "0538"
title: "Act 1's two side quests back in their bands"
type: tuning
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: ["0528", "1633", "1634"]
blocks: ["1064"]
nick_input: none
completed:
---

# 0538 — Act 1's two side quests back in their bands

## Context

Ticket 1072 built Act 1's two side quests, *The Company Ledger*
(`side_company_ledger`) and *Letters Home* (`side_letters_home`), and
autobalanced them. Neither ended inside every band: the Ledger's
Hardcore was one point under (Casual / Normal / Hardcore 46 / 51 / 49),
and Letters Home's Casual and Normal pulled opposite ways (76 too easy,
43 too hard; 1072's Completion notes). Since then the Ledger's Normal
has fallen far. `main`'s CI run 50548287518 (2026-12-19, seeds 1–100, with
0528's rule in) gives

| Battle | Casual | Normal | Hardcore | Bands |
| --- | --- | --- | --- | --- |
| side_company_ledger | 34 | 11 ✗ | 55 | 30–55 / 50–75 / 50–75 |
| side_letters_home | 73 ⚠ | 53 | 64 | 30–55 / 50–75 / 50–75 |

So two things are left: the Ledger's Normal is far too low, and in Letters
Home **only Casual** is off (too easy); its Normal and Hardcore are in band.
These numbers are from before 1633 and 1634, below, which move them again.

**The likely cause of the Ledger's drop is the bot, not the battle.** When
1072 tuned it, `ch04` had no file yet, so the reference army's pack was
empty. Since `ch04` was built the army carries 4 Potions, and Normal
drinks the fourth, which fails its own rule of at most 3 items: in CI run
50604723422 (seeds 1–100) Normal won 56 tries with nobody dead and only 11
counted. Letters Home's army still has an empty pack, because `ch06` isn't
built and a missing chapter shops as Chapter 1. **1634 fixes both in the
bots.** 1633 gives two more army members slots in both battles, which
moves the numbers again. So the first step here is to measure after both,
before touching any battle number.

Amended 2026-12-22 (full audit, [report](../../docs/research/2026-12-22-full-audit.md)): the cause
above, waiting for 1633 and 1634, the table of 2026-12-19, and the order
with 1444 and 0333.

**Order with 1444** (the elements in Act 1's battles, and their balance).
It gives these two battles' bosses (`paymaster`, `privateer`) an element,
and may change enemy templates they share with the story battles (the
Ledger's `hound_*` and `red_*` enemies, in the private `characters.ron`).
Either order works: if 1444 is done, tune on what it left; if not, it plays
both side quests again after its changes and puts the numbers in this
ticket. If a session is on 1444 now, let it land first.

**Order with 0333** (every bow and spear hit gets a minimum damage, on both
sides, which moves these two battles as well). If 0333 is ready when this
ticket is picked up, work it first. If not, go on: 0333 runs both side quests
again when it lands.

Each side quest fields the reference army of its `bots_army` line
(`docs/playtesting.md`, *The army*; the Ledger `(chapter: "ch04", level:
10)`, Letters Home `(chapter: "ch06", level: 12)`), so no other battle's
recording moves them, and tuning them in their own files moves no other
battle. A changed shared template moves them all: don't change one here.

## Nick input

None. Verified by the bots' bands; what is left to judge by playing goes
on the Act 1 playtest's checklist (1064), under `### For the Act 1
playtest (1064)` in the Completion notes.

## Scope

**In:**
- Measure both battles again, after 1633 and 1634. One already inside its
  bands isn't tuned.
- If the Ledger's Normal still fails, find why (the `try` lines of `cargo run
  --release -q -p xtask -- playtest side_company_ledger --bot normal`:
  who falls, on which turn, to whom; the items used), as 0529 did for
  Chapter 5. A bot fault is fixed in the bots (with a test in
  `crates/bots`), never by changing the bands.
- Bring both side quests inside their bands on seeds 1–100 and 101–200
  by the battles' own numbers: `cargo shuyi autobalance --stage <id>`,
  or by hand (levels, placements, `ai`: `Hold` keeps a unit in place
  wherever it stands, ticket 0528).
- Record their replay fixtures again if the change breaks them
  (`side_quests::record_letters_home`,
  `side_quests::record_the_company_ledger`).
- The numbers in `docs/playtesting.md`.

**Out (do not do):**
- The bands or the success rules (`targets.ron`).
- The player's units, classes or the reference army (`bots_army`).
- The story battles and their guards, and the shared enemy templates
  (1444, 0876).
- How fast the bots run: 0537 is done, so measure first.
- The bots' item limit and the reference army's pack (1634), and the two
  battles' slots (1633): both done first.

## Implementation steps

1. Read 1072's Completion notes (its autobalance passes), 0528's (the
   `Guard` rule and `Hold`), 1633's and 1634's (the before and after
   table) and `docs/playtesting.md` (*Reading the report*,
   *Autobalancing*).
2. Before changing any number, run both battles with `--bot all --threads
   16`, seeds 1 and 101, and write the results in the Completion notes.
   Inside every band on both ranges: the ticket is done but for the docs.
   Else read the failing tries.
3. Fix a bot fault if there is one; then tune the Ledger, then Letters
   Home (Casual down, without pushing Normal under its band). Screen a
   change with one bot and fewer tries first (`--bot normal --runs 50`),
   and run all three bots on both seed ranges only for the change you keep.
4. Record the fixtures again if needed; run
   `cargo test -p trpg-ui --test it --no-fail-fast -- side_quests`.

## Acceptance criteria

- [ ] The Completion notes have both battles' numbers from before any
      change to them, taken with 1633 and 1634 in.
- [ ] `side_company_ledger` and `side_letters_home` show no ✗ or ⚠ on
      seeds 1–100 and 101–200, or the Completion notes say which lever was
      tried and why it stops short.
- [ ] `side_quests` tests pass.
- [ ] The GDD needs no change: the ticket changes no game system.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: a test in `crates/bots` for a bot fault, if one is fixed.
- Integration: the `side_quests` replay tests; the bots' runs.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
