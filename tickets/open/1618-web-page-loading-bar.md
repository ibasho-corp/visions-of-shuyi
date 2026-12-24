---
id: "1618"
title: The web page shows its download and says what went wrong, not a black screen
type: feature
milestone: M8 Release
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: decision
completed:
---

# 1618 — The web page shows its download and says what went wrong, not a black screen

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)).

The web page is a black canvas until the game's `.wasm` has arrived and
started. The `.wasm` and the pack are 15.66 MB (CI, 2026-12-21): about 5 s
of black at 25 Mbit/s and 12.5 s at 10 Mbit/s, by size alone (less where
the host compresses the `.wasm`). If the download or the start fails, the
page only writes to the browser's console and stays black for good.

The engine has this planned and written in detail: **engine#3052** (a
panel over the canvas with the game's title, a progress bar and "4.2 of
18.0 MB", then "Starting"; and a readable error with a Reload button for
each way a start can fail). It is still open and set for after the
engine's MVP. The game gets the page from `cargo shuyi web`, so once the
pin passes 3052 it needs little or no code here. This ticket asks for
its OK, so 3052 isn't in `blocked_by` until he gives it (step 2).

A first-time visitor of a public browser demo should not meet a black
screen. The full game is never on a public page for the browser, so 0901
doesn't wait for this ticket; if Nick wants a public demo there (0901's
question), its ticket does.

## Nick input

**Decision**, all three asked together, before any work:

1. **OK to work engine#3052 now**, instead of after the engine's MVP? It
   is one engine pull request in a session of its own (the
   `engine-change` skill, §6). Without the OK this ticket waits.
2. **How should the loading page look?** Show a mockup of each.
   - **A. Title, bar and size (recommended):** "Visions of Shuyi" in white
     on black, a plain bar under it, and "4.2 of 10.8 MB". The game's own
     loading card is white text on black too, so one runs into the other.
     This is what engine#3052 builds: no extra work. Downside: plain.
   - **B. The bar alone**, no title and no numbers. Quieter. Downside: a
     visitor on a slow link doesn't see what is loading or how much is
     left. Needs a small option in the engine.
   - **C. The title's picture behind the bar**, as many web games made
     with Unity show a logo over theirs. The best first impression.
     Downside: the picture must download first, so a slow link still opens
     on black, and the page needs its own copy of the picture. Needs an
     option in the engine and about a day more.
   - Or describe your own.
3. **Does the game's own loading card count the pack in?** After the page's
   panel, the card ("Visions of Shuyi", white on black) stays up while the
   rest of the pack arrives, and today it doesn't move. Show the card both
   ways, and ask 1170's question about the same bar on the Playdate's card
   with it if that is still open.
   - **A. A bar under the title** that fills as the game's folders arrive.
     The engine draws it (its `Arrivals`, in the pin since 2026-12-24); about
     15 lines here.
   - **B. The card as it is.** Quieter. Downside: on a slow link nothing on
     it moves.

## Scope

**In:**
- With his OK, engine#3052 (with the option his pick needs, if any), then
  the pin moved past it (`engine-change` §7).
- The page checked with the real game (steps below), and what the checks
  find fixed: in the game here, in the engine by its own pull request.
- If he picks the card's bar (question 3): `when_files_arrived`
  (`crates/ui/src/start.rs`, which the story preview shares) polls
  `shuyi_platform::Arrivals::whole(bundle::install())`, made when the load
  begins, in place of `bundle::arrived()` and `Progress::Wait`. It needs no
  engine step, so it can be done without his OK to question 1. A build whose
  files are all there shows no bar.
- The picks recorded in `docs/design/look-and-feel.md`.

**Out (do not do):**
- Making the wait shorter: 1616, 1617 and 1614. Either order with each.
- What the game shows when the browser keeps no saves (0932), and the
  third-party frame findings (0931). Either order: this ticket's checks
  run on whatever page is there.
- Copying or editing the engine's `index.html` in this repository.

## Implementation steps

1. Ask Nick the three questions (`ask-nick` skill) and record the looks.
   If he picks the card's bar (question 3), build it first: it waits for
   nothing.
2. With his OK, engine#3052 gets its session (`engine-change` §6). If
   this session ends before it has merged, set `status: blocked` and
   `blocked_by: ["engine#3052"]` here, with his answers written under
   *Nick input*. Once it has merged, move the pin and go on. Without the
   OK, record the look he picked, set the same two lines and stop.
3. Take the release web package CI's `export` job makes (never run
   `wasm-opt` on Nick's machine). Serve it with a throwaway Python server
   under `target/` that can limit the speed, gzip the `.wasm` and refuse a
   file. Don't commit it. CI's package has no game content, so it ends on
   a content error where the title would show; that is expected.
4. Check in a browser, looking at a screenshot of each (none is committed
   or posted, ADR-0146):
   - at 10 Mbit/s and at 25 Mbit/s: the panel within 0.5 s of the page's
     HTML arriving, a bar that keeps moving, and no black gap between the
     panel and the game's loading card;
   - the pack slower than the `.wasm`: engine#3052's bar counts the
     `.wasm` and only the pack's index, and the rest of the pack arrives
     behind the game's loading card. See that the card stays up and the
     game then starts;
   - the `.wasm` sent with `Content-Encoding: gzip`: the bar reaches 100%
     once, at the end, and never passes it;
   - the `.wasm` missing (404): the page says so in words and offers
     Reload;
   - the pack missing: engine#3052 has no page error for it. The game
     starts and shows its own error on the loading card. Check that a
     player can read it as a sentence; if not, fix the words in the game
     (`load` in `crates/ui/src/start.rs`);
   - the page inside a frame, as itch.io shows it: a key reaches the game
     once it runs.
5. Add a line to `docs/releasing.md` on what the page shows and how to
   repeat the check.

Expected size: the pin move and under 30 lines here. If a change of the
engine's API needs more, `engine-pin`'s rules apply.

## Acceptance criteria

- [ ] The answers are recorded: the OK in the Completion notes, the looks
      in `docs/design/look-and-feel.md`.
- [ ] With the card's bar picked, `crates/ui/tests/it/streamed_pack.rs` also
      asserts that the card's count grows as the pack arrives and that a
      pack already whole shows none.
- [ ] Each check of step 4 passes, with its result in the Completion notes.
- [ ] No start that fails leaves the page black: a missing `.wasm` shows
      a sentence and a Reload button, and a missing pack shows a sentence.
- [ ] No text on the page names a key (AGENTS.md rule 7).
- [ ] No game system changes, so the GDD stays as it is.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Engine: engine#3052's own tests (its page, its error codes, the size
  written into the page).
- Here: the browser checks of step 4, by hand; CI's `wasm` and `export`
  jobs build the page.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
