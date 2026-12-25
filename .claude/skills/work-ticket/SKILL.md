---
name: work-ticket
description: Use when asked to "work ticket NNNN", "do the next ticket", or to start any implementation work in this repo. Covers picking up, implementing, verifying, archiving and the PR of one ticket from tickets/open/. Not for a sonar or engine-pin issue (sonar-fix, engine-pin), a writer's mirror pull request (story-import) or a new ticket (write-ticket).
metadata:
  version: "1.0"
---

# Work a ticket

One ticket = one branch = one PR. Do **only** what the ticket says. This repo's
owner (Nick) does not review code; CI and this checklist are the review, so
discipline here is the whole quality system.

## 0. Orient (every session, ~2 minutes)

1. Read `tickets/README.md`.
2. Read the ticket file fully, then every ADR and design doc it links.

## 1. Choose the ticket

- If the user named a ticket, use it.
- Otherwise take the oldest ready ticket (`tickets/README.md`: `status:
  todo`, every `blocked_by` in `tickets/done/`, in no open ticket's
  `blocks`) with `blocks: ["1064"]` and `nick_input: none`, oldest by when
  it became ready, until 0182's `next-tickets`. Say which and why.
- **Balance upstream first** (ticket 0532, retro 2026-11-17 T2): a
  `tuning` ticket, or any ticket that re-records the winning playthroughs
  (`crates/ui/tests/it/fixtures/*_winning.ron`), lists in its PR the open
  balance tickets upstream of the chapters it tunes (their order is in
  0876's `blocked_by` and `docs/ROADMAP.md` Lane I). Any of them that
  waits on no Nick decision goes first, or the PR says why not. Ones
  waiting on Nick don't hold it.
- **An `engine#NNNN` in `blocked_by`** is a Shuyi Engine ticket. It is done
  only when it is in the engine's `tickets/done/` **and** the game's pin is
  at or past the commit that closed it. Check both, for a ticket you picked
  or one you were given:

  ```bash
  gh api repos/ibasho-corp/shuyi-engine/contents/tickets/done --jq '.[].name' | grep '^NNNN-'
  gh api "repos/ibasho-corp/shuyi-engine/commits?path=tickets/done/<that file>" --jq '.[-1].sha'
  # The pin: the patch's commit, or the release's tag (ADR-0148).
  pin=$(cat shuyi-engine.rev 2> /dev/null || sed -nE 's/^shuyi = .*"=([0-9.]+)".*/v\1/p' Cargo.toml)
  gh api "repos/ibasho-corp/shuyi-engine/compare/<that sha>...$pin" --jq .status
  ```

  `ahead` or `identical`: the pin has it. `behind` or `diverged`: the
  engine ticket is done but the pin is not past it, so the ticket is ready
  and its first step moves the pin (`engine-change` skill, step 7, with
  the `engine-pin` skill's review and ledger section for the engine PRs
  the move passes). When a PR for an `engine-pin` issue is already open
  (`gh pr list --search "head:engine-pin/"`), the ticket may wait for it
  to merge instead of moving the pin itself. Not in `done/`: blocked. `cargo xtask ticket-lint --check-engine` reports an
  `engine#NNNN` that doesn't exist at all.
- **An engine-blocked ticket is ready only if the code it replaces still
  matches its engine ticket** (ticket 0193; 1180 waited a month on
  engine#2148 because seven game tickets had changed the bots' `order`
  since engine#2132 copied it). The code carries
  `// engine-friction: engine#NNNN, moves (game MMMM deletes it)`
  markers. List what changed in the marked files since the engine
  ticket was written:

  ```bash
  git grep -l "moves (game MMMM deletes it)" -- '*.rs'
  git log --since <engine ticket's date> --oneline -- <those files>
  ```

  Each commit that changed a marked item is either named in the ticket's
  Context (a dated line) or already covered by the engine ticket.
  Otherwise the ticket isn't ready: add the gap to the engine ticket
  (`engine-change`, with Nick's OK) first. An audit that re-checks a
  ready ticket runs this too, not only `blocked_by` and the pin.
- If the ticket's **Nick input** says *Answer first* and the design doc it needs
  doesn't exist yet in `docs/design/`, stop and tell the user which `00xx`
  ticket must be answered first. Do not guess game-design answers.

## 1b. Get the design unknowns out first (Nick asked for this)

Nick's turns are expensive; a question answered late costs a full
implement → test → gates → push cycle. Before writing code:

1. List every gameplay rule the ticket needs that `docs/design/` doesn't
   settle, and every conflict you can see between the ticket, the design
   docs and the data (e.g. a skill locked to a weapon its class can't
   wield). Check new answers against the data the same way.
2. Ask them all at once with the `ask-nick` skill, scoped to this ticket,
   before implementing. Only a rule too small to matter goes in as a
   *the agent's starting rule*.
3. When Nick's reply leaves a conflict or ambiguity, ask about it **before**
   making the rest of the changes, not after the gates have run.

## 2. Start

```bash
git switch main && git pull --ff-only
git switch -c t<NNNN>-<slug>
```

Then fetch the private repository's checkout, before the first build, so
the build and the gates read the game's content as CI does (ADR-0117):

```bash
cargo shuyi private-assets
```

Without access it fails and the game builds on the public files: a
`Harness problems:` line in the PR body (AGENTS.md rule 12). Then free
disk space:

```bash
cargo xtask clean-merged-targets
```

It deletes the `target/` build folder of every other worktree whose PR has
merged (never a worktree or a branch). If this command fails, carry on: it
never blocks the ticket (a `Harness problems:` line, rule 12).

Set `status: in-progress` in the ticket frontmatter.

## 3. Implement

- **Before the first code, write the estimate** (ADR-0092; the
  `engine-friction` skill, step 1): one sentence and a number, how many
  production lines this change *should* take with a good engine, and the
  comparable code you judged it by (another engine doing the same job, or
  a similar piece of this repository). A size the ticket states is a
  starting point to check against that reference, never the reference
  itself. A ticket with no code (docs, data, a decision) skips this.
- **Estimate the PR's size too** (ADR-0101): all the changed lines `cargo
  xtask pr-size` will count (code, tests, docs, the ticket file, hand-written
  data), not only the production lines above. Judge it by a done ticket of
  the same kind. **Past about 2,000, split the ticket first** with
  `write-ticket`, then work the first piece: a session that plans 3,000 and
  runs over runs out of context.
- **While you work:** a hook runs `pr-size` before each commit, push and PR
  and tells you when the branch passes 2,000 (note where it would split) or
  3,000 (can it split cleanly?). Take it seriously: finish the part that
  works alone, move the rest to a new ticket (`write-ticket`), and stack the
  PRs if the second needs the first, retargeting the top PR to `main`
  when the bottom one merges (`gh pr edit <top> --base main`). If it can't split cleanly, ship it and
  say why. The warning never blocks.
- **When `pr-size` names a marker** (`<path>:<line> moves to the engine
  with engine#NNNN (game MMMM deletes it)`, ticket 0193), this branch
  edits code an engine ticket is copying. Check that engine#NNNN covers
  the change (read its Scope at the engine's `main`). If it doesn't, add
  the gap to that engine ticket by the `engine-change` skill, with
  Nick's OK (ask before an engine PR). Then add a dated line to MMMM's
  Context: what this ticket changed in the marked code, and whether the
  engine ticket covers it. The warning never blocks either.
- The ticket's **Scope**, **Out** and **Acceptance criteria** are the
  contract. Its **Implementation steps** are the plan from when it was
  written: follow them where they still fit the code, and note each real
  deviation in the Completion notes.
- Respect crate boundaries (ADR-0004): no I/O, clock or macroquad outside `app`;
  rules only in `core`; state changes only via `Command`s.
- Touching input, controls, help bars, tips or any text that names a key:
  follow the `keyboard-input` skill (never hard-code a key).
- Drawing a picture, or anything on the battle map: follow ADR-0038
  (graphics are a skin). Pictures are sprite items from asset files; map
  things go in the map scene and are painted by each map skin; nothing
  about the look goes in `core`, the bots or play records; a test of what
  happened reads the scene or the state, not cells or colours.
- Write the tests the ticket lists (ADR-0007): unit + property for `core`,
  snapshot + scripted integration for screens.
- A test that checks what happened reads the scene or the state. Only a
  test of a look reads cells, colours or items, and it lives with the
  skin (`crates/ui/src/map_view/glyph*`). Harness shortcuts:
  `cursor_tile()`, `unit_at(pos)`, `tints_at(pos)`, `path()`
  (`crates/ui/README.md`).
- New integration tests go in the crate's `tests/it/` as a module listed in
  `main.rs`; never add a file directly under `tests/` (each one is a
  separate ~100 MB test program; an `xtask` test fails on a second one).
- **The ticket needs an engine change:** follow the `engine-change` skill:
  an engine PR first, in `ibasho-corp/shuyi-engine`, then this ticket's PR moves
  the pin; or, when the change is bigger than one PR, an engine ticket, a
  marked workaround here and a follow-up game ticket.
- **Scope creep rule:** something else worth doing that you notice (a
  bug, a refactor, a missing feature) stays out of this PR, because every
  change has its own ticket and each PR is one ticket (AGENTS.md rules 1
  and 2). Create a new ticket with the `write-ticket` skill and mention it
  in the PR description.
- **Adding a dependency or third-party asset** (crate, font, JS file, image,
  sound, SDK): check its license against ADR-0013 *before* using it. Only the
  allowed permissive licenses; no GPL/LGPL/MPL/copyleft, no non-commercial, no
  "GPL or buy a commercial license", nothing requiring payment. For crates,
  `cargo deny check licenses` must pass. For anything else, add a row to
  `THIRD_PARTY_ASSETS.md` and commit its license text next to it. If unsure,
  don't add it: pick another or write the small piece yourself.
- **Every third-party asset gets its credit in the same PR** (Nick:
  "credits should always update when we introduce an asset"): music and
  sounds in `assets/audio/audio.ron`, anything else in
  `assets/data/credits.ron`, with the row's source link. **Bought art**
  (ADR-0051): add the new files' path in `assets-private/game/` to its
  credit's `private` list, the pack to its row and the artist to the
  credit's `author`. The run-gates test `every_bought_file_has_a_credit`
  refuses files without a credit; don't widen an old path just to get
  past it.
- **A change to the game's private content or story documents**
  (`assets-private/content/`, `assets-private/story/`, ADR-0117): follow
  the `content-change` skill: a pull request in the private repository,
  and this PR adds its pin file (`cargo xtask assets-pin --add`); the
  game's merge lands the private one (ADR-0135).
- **A ticket that adds, removes or reshapes a game system updates the
  GDD** (AGENTS.md rule 11; the test: would the GDD's text now be wrong
  about how the game works, not just out of date by a number?); read
  `references/gdd.md` for which parts, the build check and landing it.
  Without access to the private repository, that file says what to do
  (a `Harness problems:` line, AGENTS.md rule 12, and a ticket).
- **A `tuning` ticket on a look or a number Nick judges by eye:** offer
  him a live session first (`cargo shuyi run --watch`; never required);
  read `references/live-tuning.md`.
- A new architectural choice (new dependency with wide impact, new pattern,
  new file format) needs an ADR in the same PR (`write-adr` skill). Adding a
  small, well-known crate for a local need does not.

## 4. Verify

Run the `run-gates` skill. Everything must pass locally before you push.

A change a player sees can be checked through the MCP server's session
tools (`start`, `step`, `scene`, `frame_png`; `.mcp.json`) besides
`cargo shuyi frame-png`. Wait with `step`'s `until` on the scene's own
values (`/phase` and `/outcome` on a battle, `/walking` on the world
map) and a `max_frames`, never a guessed `wait`, and read the answer's
`until.met`. The first `start` in a worktree builds its tool program and
holds the call for the whole build. A cold build (`cold_build: true`) took
4 minutes in Claude Code on 2026-12-14, showed no progress, and no other
`shuyi` call went out until it answered, so don't wait on a `step` sent
beside it. `cargo shuyi private-assets` (§2) builds the tool program, so
a `start` after it is warm (`build_seconds` 26). A call for another
worktree first builds that worktree's own server, which `build_seconds`
doesn't count: a fresh worktree's first `start` held the call 5m 45s and
answered `build_seconds` 2 (ticket 1511). In `docs/engine/README.md`, the
MCP server's entry says what was seen and *The session's scenes* has a
worked `until`.
A moving picture for the PR is `cargo shuyi clip out.gif <steps>` (a
span of a headless run as a looping GIF), beside `frame-png`'s stills.
**Never commit a picture of the game here** (ADR-0146): the PR's
pictures go in the private repository's `pictures/pr/<NNNN>/`, on the
ticket's private branch (the `content-change` skill), and the PR body
links them there. `cargo xtask check-leaks` refuses one committed here.

A change to a **shared painter** (the map skin, panels and frames,
portraits, hints and key caps, the text box) is checked where its other
callers draw too, not only on the screen the ticket is for (ticket
1516). The opening cinematic borrows them all: if its look changed,
`the_storyboard_in_the_picture_look`'s sprite snapshots
(`Harness::sprite_snapshot`) change with it, and the PR adds a
`frame-png` of the cinematic's shots it changed (the title left alone,
`wait` to the shot's time).

After the last code commit, measure the change against the estimate
(the PR body's numbers come from that run, #982): `cargo xtask
code-lines`, the **added** column of `total (game)` (ADR-0092). Ratio =
measured ÷ estimate, read by `engine-friction` step 2's table. Any signal (a workaround for an
engine assumption, the third copy of the same boilerplate, a performance
budget missed because of the engine) runs that skill at any ratio (its
step 3).

A finding never blocks the ticket: fix first, or ship and follow up.
Compare `cargo xtask pr-size` with your estimate (ADR-0101) and tick
each **Acceptance criterion** honestly, or say why not in notes and PR;
one only a merge can check gets a later session's ticket, filed before
the PR opens, or is dropped (#992, #995).
A change that decides when a sound, hint, highlight or mode starts or
stops gives each way out (it ends, Cancel, pause, mode change, a screen
over it, the trigger ending that frame) a Harness test or a PR line why not.

A check covers every instance the change reaches, not a sample: each
topic, file or battle the data drives, each feature set that compiles a
touched public type, the real permission of a remote a workflow writes
to. A grep that proves something is gone searches for what the code does,
in every spelling (`is_finite()`, not `dt.is_finite()`: 1167), and for a
reversal the concept, not the old sentences. It runs again after merging
`main` into the branch, before the PR merges (§6).

## 5. Archive the ticket (same PR)

1. Fill in the ticket's `## Completion notes`: what was done, deviations from the
   plan, follow-up tickets created, anything Nick should know when playing.
   List every **gameplay-affecting rule you had to decide** where the design
   docs were silent (mark them *the agent's starting rule*), in plain words,
   under the heading `### For the Act 1 playtest (1064)` at the end of the
   notes, with anything else left to judge by playing. A gameplay ticket
   with nothing for it says `Nothing for the playtest: <why>` instead;
   `cargo xtask ticket-lint` warns on one with neither (ticket 1256).
   Repeat that list in the PR body and in your final message to Nick, so he
   can agree or veto (Nick asked for this).
   Add one line on the GDD among the notes, above that heading (whatever
   follows it goes into 1064's checklist): `GDD: Part N, <section>
   updated` (and the private pull request), or `GDD: no system change`.
2. Set `status: done` and `completed: YYYY-MM-DD` in frontmatter.
3. Grep `tickets/open` for the setting, symbol or feature changed; update
   or close each ticket it makes redundant (0935/1320). `git mv` to `done/`.

## 5b. No checks after merge on gameplay tickets

Nick, 2026-10-21: "any tickets that say 'check after merge' aren't gonna happen -- I
will save all my checking for either design (i.e. 00 tickets) or for
the full act 1 playtest itself. I don't wanna spot verify any gameplay
tickets anymore."

- A `feature`, `bug`, `tuning` or `content` ticket is verified by its
  tests, `cargo shuyi frame-png` pictures in the PR and, where it
  touches play, the bots (`cargo xtask playtest`, `cargo shuyi autobalance`).
- Only taste (a starting rule, a feel) goes in the Completion notes'
  `### For the Act 1 playtest (1064)` (`cargo xtask playtest-notes`),
  never to Nick. A measurable layout fact gets a test first: whole on
  screen, no overlap, the subject inside its crop at every box size its
  data is used in; a new framed screen runs #982's `frames::guard_tests`.
- An older ticket's "Sign-off" after merge is treated this way (say so).
- Design questions are still asked, **before** building (§1b), with
  mockups when Nick judges pictures.

## 6. Commit and PR

- Commit messages: `[NNNN] imperative summary`. Facts only CI knows (a
  bench size, run ids, the PR's number) go in the PR body, never a commit;
  engine issues and follow-up tickets are filed before the first push.
- **Ticket and ADR numbers** (tickets 0131, 0144): CI's `tickets` job
  (and the `ids` status after a merge to `main`) fails a PR that adds a
  ticket id or ADR number `main` or an earlier open PR holds. Check each
  new one before pushing (`cargo xtask next-id ticket <its block>`, or
  `next-id adr`) and renumber yours: the file, its id, every mention.
  **After the last merge of `main`**, re-read the PR body's numbers.
- Push and open a PR:
  - Title: `[NNNN] <ticket title>`; a PR that departs from its ticket's
    premise gets a title that says what it does (#1022).
  - **No bare `@word` in a PR title, PR body, commit message or comment**
    (AGENTS.md, *Environment*): backticks (`` `@music` ``) or no `@`. If
    the ticket's title has one, change it for the PR title. CI checks the
    PR title (`cargo xtask check-mentions`); the rest is on you.
  - Body: summary bullets, list of acceptance criteria (checked), follow-up
    tickets created, an `Engine friction:` line ("Engine friction:
    estimate N, measured M (R×), <outcome or 'under 2×'>; signals:
    workaround no · third copy no · budget no", each "yes" naming the
    review's outcome; "none: no code" when there is none), a `PR size:`
    line ("PR size: estimate N, measured M", why if M passes about 3,000),
    `Mutants listed before push: N` (`run-gates`), a `Harness problems:`
    line when there is one (AGENTS.md rule 12), and a `Nick input:` line
    ("None: verified by tests and the pictures above"). Never ask Nick to
    check a gameplay ticket after merge (§5b).
- Don't run mutation testing locally before pushing: CI runs it on the PR
  (see `run-gates`). Push, open the PR, and watch CI once.
- Wait for CI. If a check fails, fix it on the same branch. Never disable a
  gate, lower a threshold, or add `#[mutants::skip]`/`#[allow]` just to pass —
  if a gate is genuinely wrong, it is a harness problem (rule 12): a
  `Harness problems:` line and a ticket.
  When the checks are green, tell Nick the PR is ready: he merges every
  PR, and you never run `gh pr merge` or turn on auto-merge.
- A PR can merge when its checks are green and GitHub reports no conflict; it
  need not contain the latest `main` (ADR-0042). Merge `main` into the branch
  (`git fetch origin && git merge origin/main`, or the ccd_host
  `sync_with_base_branch` tool in an app worktree) only for a conflict or when
  the PR needs something that landed on `main`. An acceptance grep that
  proves something is gone (§4) needs it: merge `main`, run the grep again, then
  tell Nick the PR is ready (he merges it) (and re-read the PR body's numbers, above). **Merge `main` only for a real conflict** (or those two
  needs), never to bring the branch up to date: every merge re-runs every
  check, and the PR waits on them again (the feedback-latency retro,
  2026-11-24, ticket 1352).

## Don'ts

- Don't work two tickets in one PR.
- Don't ask Nick technical questions. Decide, and write an ADR if it matters.
- Don't invent game-design answers (stats, magic, story) — those come from
  `docs/design/` and `assets-private/story/beats.md`.
- Don't edit accepted ADRs; supersede them.
