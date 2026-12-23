---
id: "1064"
title: "Nick plays Act 1 on web and Playdate; feedback becomes tickets"
type: playtest
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: [] # and every ticket whose frontmatter says blocks: ["1064"]
nick_input: sign-off
completed:
---

# 1064 — Nick plays Act 1 on web and Playdate

## Context

The one playtest left before release work: all of Act 1, Chapters 1–8
(`assets-private/story/outline.md`: Chapters 1–3 linear, 4–8 on the Act 1 world
map), on the web build and on Nick's Playdate. It replaces the Chapter 1
playtest's round 4 (0804) and the Chapter 1 play-through on the Playdate
(1050), both closed into this ticket on 2026-10-21 (ticket 0129).

Nick, 2026-10-21: "any tickets that say 'check after merge' aren't gonna
happen -- I will save all my checking for either design (i.e. 00
tickets) or for the full act 1 playtest itself. I don't wanna spot
verify any gameplay tickets anymore." So between now and this ticket,
gameplay tickets are verified by tests, `cargo shuyi frame-png` pictures
and the playtest bots (0506, 0509; the whole act by 0512), and whatever
was left to judge by playing collects here.

- **What still blocks it:** the `grep` in `tickets/README.md` (each
  blocker says `blocks: ["1064"]` in its own frontmatter).
- **What Act 1 still lacks:** `cargo xtask act1-coverage` (0877). The
  gaps Nick chooses to leave out of this playtest are recorded in 0184;
  none is decided here.

Waits on 0184's writer question: today 1073, 1083 and 1084 are blockers
and wait for the hire (0766). The Playdate half (title, build step, first
and third criteria) depends on 0184's Playdate question.

Still an open decision, not a checklist item: how the two sides'
look-alike units are told apart on the map (0091), which took over 0499's
starting rule "Red for every rider, ours and theirs".

Amended 2026-12-22 (full audit,
[report](../../docs/research/2026-12-22-full-audit.md)): the hand-kept
lists of blockers and gaps gave way to the commands that print them, the
writer hire is named as a blocker, and the checklist gained the question
about clearing the map before the boss and the play records.

## Nick input

**Playtest:** Nick plays Act 1 from New Game to "Act 1 ends" on the
full web build on the restricted itch.io playtest page (0158,
`docs/releasing.md`, "The playtest page": Pages carries no private
content), and Chapter 1 at least (all of Act 1 if he wants) on his
Playdate (sideload: Simulator, *Device → Upload Game to Device*). He
answers the checklist and reports anything else in plain words: bugs,
feel, difficulty, story, looks, controls, sounds, pauses that feel long.

## Scope

**In:**
- Cut a release the way 0804 did (bump the version in its own PR from a
  branch whose name doesn't start with `t1064`, tag, wait for the release
  and the playtest page's upload, `playtest-itch.yml`) and build the English `.pdx` (`cargo xtask playdate
  --release`).
- **The checklist**, published as a private claude.ai page that saves
  his answers (as 0804's round 3 did), with the links, the key
  cheat-sheet from `keymap.ron`, the Playdate's buttons and crank, a
  short "known to be unfinished" list (the default output of `cargo
  xtask act1-coverage`, 0877, with each gap Nick chose to leave out in
  0184), and questions in play order. Collect them from:
  - the new Chapter 1 script (0737): ask about it first, as round 4
    would have;
  - every ticket in `tickets/done/` whose *Nick input* quotes a waived
    sign-off (`grep -l "What the old sign-off asked" tickets/done`);
  - the agent's starting rules and what else is left to judge by
    playing, every done ticket's `### For the Act 1 playtest (1064)`
    section, listed by `cargo xtask playtest-notes` (1256; no grep for
    old markers, which missed some), sorted by `cargo xtask
    playtest-notes --by-area` (0183): items as questions grouped by
    area, about 30 in all; those under the one label, `Not seen in play:`,
    together under one heading, kept unless Nick picks one to discuss;
  - beside 0845's starting rules (when the boss falls the rest run, and
    give no EXP; six of the 14 battles built so far are won by defeating the
    boss): "Did you clear the map before the boss because the enemies who
    run pay nothing?" If yes, a possible fix to raise afterwards, together
    with 0046's stars: part of the EXP of those who run goes into the pool
    all units share (`share_exp_pool` in `crates/core/src/battle.rs`). It
    pays for fights not fought and raises the army's level in every later
    battle, so the bands need a rerun. Don't offer it on the page: his
    answer comes first;
  - 1050's questions: whether the enemy's pauses on the Playdate feel
    long, whether start-up feels slow (numbers from 0512's device run);
  - the new chapters' starting rules (0848–0854, 1070–1073) and the
    Act 1 battle rules (0069, 0319);
  - the volumes as straight percentages (0882): whether the places'
    sound beds sit well under the music at their starting numbers
    (ambience 90 against music 100, now about 1 dB apart where it was
    6 dB), and whether music, beds and voices sit well together;
  - at the end: he exports the play records from the F2 menu, and says
    which of Casual, Normal or Hardcore he played as (0508 uses both).
- Turn every item of his feedback into a ticket (`write-ticket` skill,
  *Turning Nick's playtest feedback into tickets*): bugs with repro
  steps, feel items as tuning with proposed values, design changes as a
  `00xx` question first. Ask at most one clarifying question per unclear
  item.
- Record his answers that settle a starting rule in the design doc that
  holds it.

**Out (do not do):**
- Fixing anything in this ticket.
- Playtesting Act 2 or anything past "Act 1 ends".

## Implementation steps

1. Check no ticket in `tickets/open/` says `blocks: ["1064"]`, `main` is green and
   the playtest page has `main`'s build (`playtest-itch.yml`'s last run).
2. Version bump PR, tag, release; build the `.pdx`.
3. Build the checklist page from the sources above (`artifact-design`
   and `artifact-capabilities` skills: the page keeps his answers).
4. Send Nick the links and the page.
5. Read his answers back; write the tickets; record settled rules.
6. Put a summary in the Completion notes: his words verbatim and the
   ticket each became (or "won't do" with the reason he agreed to), as
   0804 did.
7. Unpark every parked ticket (a `Parked:` title with `status: blocked`)
   whose blockers are now all done: take `Parked:` off its title and set
   `status: todo` (`ticket-lint` warns about them once 0181 is done).

## Acceptance criteria

- [ ] Nick played Act 1 on the web build and on his Playdate.
- [ ] Every feedback item maps to a ticket (or an explicit "won't do"
      Nick agreed to); the table is in the Completion notes.
- [ ] The release exists and the `.pdx` was handed over.
- [ ] `cargo xtask ticket-lint` passes.

## Tests required

- None (playtest).

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
