---
id: "1664"
title: "Suspend warns before it replaces another battle and is checked before it is deleted, and Import and Export answer truthfully"
type: bug
milestone: M7 Chapter 1 & game flow
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1664 — Suspend warns before it replaces another battle and is checked before it is deleted, and Import and Export answer truthfully

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)), by reading the
code; nothing was played. Saves are ADR-0039 and ADR-0020; the rules are in
`docs/design/death-and-difficulty.md` (*Saving*).

1. **Suspend replaces another suspended battle without a word.** There is
   one suspend save. New Game and Load Game leave it alone, so: suspend
   battle A, start a New Game, suspend in its first battle, and A is gone.
   The question is always "Suspend the battle and return to the title?"
   (`Mode::suspend_prompt`, `crates/ui/src/screens/battle/mode.rs`).
   Continue deletes the save, so one that is there while a battle runs is
   always another battle. That a new one replaces it is decided (Nick,
   0802); only the warning is missing.
2. **A suspended battle isn't checked before its save is deleted.** The save
   holds the first state and the commands, and Continue replays them with
   today's rules and content. If an update changed a weapon in between, hits
   land differently and later commands are refused. The engine's
   `History::state_at` drops a refused command silently, and
   `FlowScreen::resume` (`flow.rs`) has already deleted the save. The player
   is put in a battle that never happened. ADR-0020 and ADR-0039 accepted
   this before release; this ticket hardens it. No real save is known to
   have gone wrong.
3. **An export's result can stay hidden.** The Load Game list
   (`screens/save.rs`, `view`) and the Profile screen (`screens/profile.rs`,
   `view`) show the last import's notice before the export's, and starting an
   export doesn't clear it. Import a save, then export it without moving the
   cursor: "Imported the save into slot 03" stays, even if the export failed.
4. **Import ignores a second drop.** `ImportScreen::arrive`
   (`screens/save_import.rs`) keeps a file only while waiting. After "That
   isn't an exported save file." the right file does nothing until the player
   backs out. `save_files::hear` also ignores two or more files dropped at
   once, with no answer.

## Nick input

`None.` before building. Two **starting rules of the agent's** go in the
design document marked as such, and in the PR text in plain words:

- *You suspend while another battle is still suspended:* the question says
  so and the cursor starts on No. (Nick asked for the overwrite mention for
  save slots; using it here is our reading.)
- *The game was updated and your suspended battle no longer plays out the
  same:* the game says so and offers to start that battle again from its
  beginning, with the same preparations, or to leave the save. The cursor
  starts on leaving it.

## Scope

**In:** the four fixes on PC, web and Playdate where the screen exists;
ADR-0020 and ADR-0039 amended; `death-and-difficulty.md` (*Saving*); the
GDD's Part 3 (*Saving*) and Part 8 (the Suspend and Continue lines), with
the `content-change` skill.

**Out (do not do):**
- More than one suspended battle, or saving a battle in other cases (0092).
  If 0092 has added an automatic suspend, it can't ask a question: say in
  the PR what it does to another battle's save. If 0092 has made `Continue`
  keep its save, a save found while a battle runs can be that same battle's:
  don't warn about that one.
- Migrating old saves, or a new `SAVE_VERSION`.
- A list of files to import picked with a controller: it needs an engine
  feature and a mockup.
- Moving the Profile screen onto the engine's (1415). If 1415 is done, check
  whether the engine's screen has fault 3; a fix there needs an engine change
  (Nick's OK first, the `engine-change` skill).

## Implementation steps

Expected size: about 170 production lines, 300 of tests. Each failing test
first.

1. **The warning.** `Mode::suspend_prompt` takes whether a save will be
   replaced. `step` has no storage, so in `BattleScreen::step_mode`, when
   the mode has just become `SuspendPrompt`, read `save::has_suspend` once
   and swap in the second question. Build it with `Ask::new` and the answers
   Yes and No, `.focused_on(false)`, `.cancelled_by(false)`; `Ask::yes_no`
   has no cursor. Its text: "Suspend the battle and return to the title?
   This replaces the battle you suspended earlier." Naming the other
   chapter isn't needed.
2. **Draw its answers.** The battle's question box (`glyph.rs`,
   `DialogView::Question`) and the Playdate's (`playdate.rs`) draw only
   `keys`. Draw the answers with the focused one lit when there are any, as
   `save_import/glyph.rs` (`paint_question`) and `playdate::ask_view` do.
   Give this question its own help line (choose, select, back), with the keys
   from the keymap. The text must fit the box on both consoles.
3. **The check.** Add an optional field to `SaveFile`
   (`crates/core/src/save.rs`), for example `digest: Option<u64>`, with
   `#[serde(default, skip_serializing_if = "Option::is_none")]`: version 2
   saves still read and write back the same, as with `Campaign::tutorial`.
   `SaveFile::suspended` fills it with `shuyi_core::state_hash` of
   `history.state_at(history.len())`: the same on every platform (it
   returns a `Result` of a `StateHash`; store the inner `u64`, or `None`).
   Don't touch the golden files, which have no digest and must stay so;
   note the field in the module's docs.
4. **Continue.** In `FlowScreen::resume`, restore the tables, replay and
   compare **before** `delete(SUSPEND_KEY)`. Equal, or no digest: as today. A
   content change that leaves this battle the same still continues it.
   Different: delete nothing and start no music; return a flow whose first
   screen is the question (a new `Stage`). Set its `chapter`, `fight` and
   `world_node` as `resume` does today, and keep the campaign in the `Stage`
   until the player chooses, so that leaving changes nothing in `ctx`.
   `SavePromptScreen` already takes its question and name (`export_demo`);
   give it this one, its own two answers and the cursor on the second. Add
   its name to `screens/actions.rs`. `paint_prompt` prints the question on
   one line without wrapping: it must fit the Playdate's 50 cells.
   - *Start it again:* delete the save, adopt the campaign, then
     `self.restart(ctx)`. `resume` already builds `Fight::prep` from the
     battle's first state (`prepared_as(state_at(0))`), so a battle with
     Preparations opens there, as Restart Battle does.
   - *Leave it:* the flow ends at the title; the save is untouched.
5. **Export.** Set `imported` to `None` when an export starts: in
   `answer_export` (`save.rs`), once an answer exports, and in `export`
   (`profile.rs`).
6. **Import.** `arrive` also accepts while `State::Refused`; the next update
   reads the new file as usual. With the report up it still ignores drops. In
   `hear`, two or more files dropped while the Import screen is on top give a
   refusal with a new text ("Drop one file at a time."). A drop elsewhere
   stays ignored.
7. Correct ADR-0020 and ADR-0039 (*Consequences*): a changed replay is now
   noticed and the player asked. Update the design document and the GDD.

## Acceptance criteria

- [ ] With no suspend save the question and its snapshot are unchanged.
      With one, the second text shows with the cursor on No; No and Cancel
      leave the old save byte for byte, Yes replaces it.
- [ ] After a content change that alters the replay, Continue shows the
      question and the save is still stored; each answer does what it says.
- [ ] A suspend save without a digest continues as today, and
      `cargo test -p trpg-core --test it save_format` passes with its
      fixtures untouched.
- [ ] After an import, an export shows where the file went, or that it
      failed, on both screens.
- [ ] A refused file followed by a good one shows the report; two files at
      once show the new text.
- [ ] The design document, both ADRs and the GDD say what the game does.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `SaveFile::suspended` has a digest that survives the text round
  trip; a save without one reads as `None`.
- `flow/tests.rs`: suspend, change an item's might in `ctx`'s content so an
  attack already made plays differently, `resume`: the question, the save
  still there, then each answer (with and without Preparations). A content
  change the battle never meets continues as today.
- `tests/it/save.rs`: the second suspend, from the map menu to the title,
  with No, Cancel and Yes.
- `tests/it/save_import.rs` and the screens' own tests: import then export
  with `heard` written and failed; refused then good; two files; a drop
  while the report is up changes nothing (it exists: keep it).
- Snapshot: the second question on PC (picture and glyph look) and
  Playdate, and the Continue question.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
