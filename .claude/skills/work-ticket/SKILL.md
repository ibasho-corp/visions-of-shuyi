---
name: work-ticket
description: Pick up, implement, verify, archive and open a PR for exactly one ticket from tickets/open/. Use whenever asked to "work ticket NNNN", "do the next ticket", or start any implementation work in this repo. Not for a sonar or engine-pin issue (sonar-fix, engine-pin), a writer's mirror pull request (story-import) or for writing a new ticket (write-ticket).
metadata:
  version: "1.0"
---

# Work a ticket

One ticket = one branch = one PR. Do **only** what the ticket says. This repo's
owner (Nick) does not review code; CI and this checklist are the review, so
discipline here is the whole quality system.

## 0. Orient (every session, ~2 minutes)

1. Read `AGENTS.md`.
2. Read `tickets/README.md`.
3. Read the ticket file fully, then every ADR and design doc it links.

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
  gh api "repos/ibasho-corp/shuyi-engine/compare/<that sha>...$(cat shuyi-engine.rev)" --jq .status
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
- Follow the ticket's **Implementation steps** in order. If a step turns out to
  be wrong, deviate minimally and explain it in the Completion notes.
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
- **Scope creep rule:** if you notice something else worth doing (a bug,
  refactor, missing feature), do NOT do it. Create a new ticket with the
  `write-ticket` skill and mention it in the PR description.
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
  GDD** (AGENTS.md rule 11, ADR-0142): a new mechanic, mode or rule set,
  one removed or replaced, a rule changing shape, a new screen family or
  a big change to one, a decision in `docs/design/` or `story/design/`
  that changes a system, a change to the story's outline, beats or cast,
  a change of direction (platforms, the look, voices, languages). The test: would the GDD's text now be wrong about how the game works, not just out of date by a number?
  Edit every part that describes it in `assets-private/gdd/parts/` (its
  `README.md` maps systems to parts and gives the style; `grep -l
  <design file> assets-private/gdd/parts/*.md` finds every part written
  from a file), check it still builds (`python assets-private/gdd/build.py`;
  python-docx and Pillow, `PYTHONUTF8=1` on Windows) and reread the
  Markdown you changed, then land it like any private change
  (`content-change`: the private pull request and this PR's pin file).
  Tuning a number, a fix, a refactor, engine or tooling work, wording, one
  screen's layout or a color, and content inside a system (a map, a
  battle, a script) leave it alone. Without access to the private repository, add a
  `Harness problems:` line (rule 12) and file a ticket for the GDD
  update: that ticket is the GDD work itself, not a harness fix.
- A new architectural choice (new dependency with wide impact, new pattern,
  new file format) needs an ADR in the same PR (`write-adr` skill). Adding a
  small, well-known crate for a local need does not.

## 4. Verify

Run the `run-gates` skill. Everything must pass locally before you push.

A change a player sees can be checked through the MCP server's session
tools (`start`, `step`, `scene`, `frame_png`; `.mcp.json`) besides
`cargo shuyi frame-png`. The first `start` in a worktree builds its tool
program and holds the call for the whole build (about two minutes); no
other `shuyi` call goes out until it answers, so don't wait on a `step`
sent beside it. Claude Code doesn't take the server's tasks, so nothing
answers early (`docs/engine/README.md`, ticket 1394).
A moving picture for the PR is `cargo shuyi clip out.gif <steps>` (a
span of a headless run as a looping GIF), beside `frame-png`'s stills.

Measure the change against the estimate: `cargo xtask code-lines`, the
**added** column of `total (game)` (ADR-0092). Ratio = measured ÷
estimate:

- under 2×: nothing;
- 2× to 3×: one line in the Completion notes ("friction: 2.4×, accepted
  because …") and a row in `docs/engine/friction.md`;
- 3× or more, or any signal (a workaround for an engine assumption, the
  third copy of the same boilerplate, a performance budget missed because
  of the engine): run the `engine-friction` skill before opening the PR.
  At 10× or more the fix comes first unless the review says why not.

A finding never blocks the ticket: fix first, or ship and follow up.
Compare `cargo xtask pr-size` with your estimate (ADR-0101) and tick
each **Acceptance criterion** honestly, or say why not in notes and PR.
A change that decides when a sound, hint, highlight or mode starts or
stops gives each way out (it ends, Cancel, pause, mode change, a screen
over it, the trigger ending that frame) a Harness test or a PR line why not.

A grep that proves something is gone searches for what the code does, in
every spelling (`is_finite()` on a frame time, not `dt.is_finite()`, which
missed the five sites 1167 had renamed that morning; a loader that skips a
file silently has no error message to search for). It runs again after
merging `main` into the branch, before the PR merges (§6).

## 4b. Settle a color or number live with Nick (tuning tickets)

The range colors took three tickets and three PRs (0923, 1319, 1343) to
reach a strength Nick liked, each round a full CI cycle (retro
2026-11-24, ticket 1353). For a `tuning` ticket on a look or a number
Nick judges by eye, **offer** him a live session before the PR; never
require it (he has to be at the screen, and §5b still holds: no check
after merge).

```bash
cargo shuyi run --watch
```

It runs the game's debug build (debug tools on) over the files on disk
in place of the embedded ones: `assets/`, `assets-test/` and, when it is
checked out, `assets-private/content/` (`crates/app/src/main.rs`,
`bundle::disk_folders`). The engine looks at them once a second.
What the game **reloads while it runs** (`crates/ui/src/hot.rs`,
`reloads`; checked at engine pin `7d60a21`):

- the theme palettes: `data/palette.ron` (Earthy, the default),
  `data/palettes/painterly.ron`, `parchment.ron`, `moonlit.ron`, with the
  range colors and every other UI color; the theme Options shows repaints
  on the next frame;
- the dialogue scenes, every `.dlg` under `dialogue/`.

A file that fails to load keeps the old values and shows its errors, with
file and line, over the frame until it loads. **Everything else** (the
Playdate palettes `playdate*.ron`, maps, battles, units, classes, EXP and
the other data tables, UI text) is read once at start: change it, close
the window and run the command again; no rebuild is needed, since the
debug build reads the folders on disk. A value in Rust code needs a
rebuild and is not for this session.

The session: run the command, open the screen that shows the value (the
debug Quick Battle for map colors), change the file while Nick watches,
step a notch at a time (his "more X" is one notch, not a swing), and stop
when he says it's right. Then put only the settled value in the branch,
and in the PR body the value, the values tried and a `cargo shuyi
frame-png` picture at the settled value. A value in
`assets-private/content/` still lands through the `content-change`
skill. If Nick can't sit for it, show him the values side by side
instead: `cargo shuyi compare out.gif --file data/classes.ron --field
<field> --a <x> --b <y> <steps>` plays one replay at each value into one
GIF, with the scene's numbers that differ; put it in the PR, work the
ticket as before and say so there.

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
3. `git mv tickets/open/<file>.md tickets/done/<file>.md`

## 5b. No checks after merge on gameplay tickets

Nick, 2026-10-21: "any tickets that say 'check after merge' aren't gonna happen -- I
will save all my checking for either design (i.e. 00 tickets) or for
the full act 1 playtest itself. I don't wanna spot verify any gameplay
tickets anymore."

- A `feature`, `bug`, `tuning` or `content` ticket is verified by its
  tests, `cargo shuyi frame-png` pictures in the PR and, where it
  touches play, the bots (`cargo xtask playtest`, `autobalance`).
- Only taste (a starting rule, a feel) goes in the Completion notes'
  `### For the Act 1 playtest (1064)` (`cargo xtask playtest-notes`),
  never to Nick. A measurable layout fact gets a test first: whole on
  screen, no overlap, the subject inside its crop at every box size its
  data is used in; a new framed screen runs #982's `frames::guard_tests`.
- An older ticket's "Sign-off" after merge is treated this way (say so).
- Design questions are still asked, **before** building (§1b), with
  mockups when Nick judges pictures.

## 6. Commit and PR

- Commit messages: `[NNNN] imperative summary`.
- **Ticket and ADR numbers** (tickets 0131, 0144): CI's `tickets` job
  fails a PR that adds a ticket id or ADR number an open PR opened earlier
  also adds, or that `main` already holds, naming the other (the commit
  status `ids` turns red too when a merge to `main` takes the number). To
  catch it before pushing, run `cargo xtask next-id ticket <its block>`
  (or `next-id adr`) for each new one. Either way, renumber yours on the
  branch: the file, its `id` or ADR number, and every mention of it.
  **After the last merge of `main`**, re-read the PR body and fix any
  ticket or ADR number in it that changed.
- Push and open a PR:
  - Title: `[NNNN] <ticket title>`
  - **No bare `@word` in a PR title, PR body, commit message or comment.**
    GitHub reads it as a mention of the user with that name: the release
    notes are generated from PR titles, and v0.1.0 listed the stranger
    `github.com/music` as a contributor because PR #157 was titled
    "...: @music" after the dialogue directive. Put backticks around it
    (`` `@music` ``) or leave the `@` out ("the music directive"). If the
    ticket's own title has one, change it for the PR title. `cargo xtask
    ticket-lint` checks open tickets' titles and CI checks the PR title
    (`cargo xtask check-mentions`) on each push; the rest is on you.
  - Body: summary bullets, list of acceptance criteria (checked), follow-up
    tickets created, an `Engine friction:` line ("Engine friction:
    estimate N, measured M (R×), <outcome or 'under 2×'>; signals:
    workaround no · third copy no · budget no", each "yes" naming the
    review's outcome; "none: no code" when there is none), a `PR size:` line ("PR size: estimate N,
    measured M", with the reason if M passes about 3,000), a `Harness
    problems:` line when there is one (AGENTS.md rule 12), and `Nick input:` line (e.g. "None: verified by tests and the
    pictures above; starting rules listed for the Act 1 playtest
    (1064)"). Never ask Nick to check a gameplay ticket after merge
    (§5b).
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
