---
id: "0258"
title: The test language pack is made from English and keeps only its exceptions by hand
type: infra
milestone: M1 Engine
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 0258 — The test language pack is made from English and keeps only its exceptions by hand

## Context

Found by five lenses of the friction sweep of 2026-11-17
([report](../../docs/research/friction-2026-11-17.md), bucket B3
"derive hand-kept copies", with 0187 and the 1237 amendment).

The `test` language pack's screen text, `assets-test/lang/test/ui.ron`,
is 1,729 lines and 952 entries, one for each key in `assets/lang/en/ui.ron`
(1,095 lines) but `title.credits`. Each entry is
`(key, source: <English>, text: <English in capitals>)`, typed by hand.
A script check on 2026-12-22 found that 941 of the 952 entries are exactly
their `source` in capitals with `{placeholders}` kept as written. The other
11, and the exceptions kept on purpose:

- **6 plural messages.** `battle.objective.bonus` (branches `=1`, `=2`,
  `other`) is its source in capitals once the plural syntax is kept as
  written. The other five, `save.army`, `battle.end_turn_question`,
  `battle.rewind.charges`, `battle.rewind.use` and `battle.rewind.hits`, have
  also had their `one` branch removed by hand: the tag `test` has no plural
  rules, so its only category is `other` (and `=N`), and the engine refuses a
  `one` branch when the pack loads (the file's header says so).
- **Kept on purpose:** `title.continue` is stale (its `source` is "Resume",
  English says "Continue"), `title.credits` is missing, `title.crashed` is in
  Chinese (0236's wide-glyph test), and `results.exp` is "EXPERIENCE", too
  long for its `max_cells` of 3 (0237's test).
- **Hand-made:** `keys.chord_join` (`+` becomes ` PLUS `, from 1034) and
  `key_bindings.press_a_key` / `press_a_button` (`PRESS a KEY…`).

An English entry is a plain string or, for 17 of them, a struct:
`"results.exp": (text: "EXP", max_cells: 3, note: "...")`.

The cost: 69 of the 70 commits that ever touched the English file also
edited the test pack (57 at today's path, 12 at the old
`assets/lang/test/`), and 40 of the last 41 did, about 400 lines a
month. A missed copy fails the build: `the_embedded_languages_load`
(`crates/content/src/lang.rs`) asserts `status.missing ==
["title.credits"]` and `status.stale == ["title.continue"]`, and
`the_test_pack_has_stale_missing_and_orphaned_text`
(`crates/tools/src/game_tools/tests.rs`) asserts the lang-status report ends
`" missing, 2 stale, 1 orphaned"` and its missing list starts with
`title.credits`.

What governs the pack: [ADR-0045](../../docs/adr/0045-languages-text-by-key-and-line-ids.md)
(its *0233* paragraph: "a pack for tests (English in capitals, with one
stale and one missing entry kept on purpose)"; it still names the old
path `assets/lang/test/`).
[ADR-0057](../../docs/adr/0057-test-files-in-their-own-embedded-directory.md)
only says where the test files live and is not changed. The pack's
`lang.ron` already says `made_by: Machine`.

A generator half exists: `shouting()` in `crates/ui/src/words.rs` builds a
capitals pack of the data's names from `content.lang.source()` at test time,
skipping tips and lessons because plain `to_uppercase()`
would break their placeholders. The engine's language tags accept
`en-x-pseudo` (`shuyi_assets` `lang/tag.rs`), and engine#2353 ("a
generated pseudo-language and a Harness walk over every screen for cut
text") plans the engine's version; it is open and not scheduled. This
ticket is the game-side structure until then.

1170 (open) may add keys to this pack. Either order: if this ticket is done
first, 1170 adds nothing for a plain new key; if 1170 is, its entries are
deleted here as generated.

Amended 2026-12-22 (full audit, [report](../../docs/research/2026-12-22-full-audit.md)):
the plural branches the `test` tag refuses, the two newer exceptions, the
struct entries and the counts.

## Nick input

None. Tests only; no player ever sees the test pack.

## Scope

**In:**
- One capitals function in `trpg_content::lang` that keeps
  `{placeholders}`, plural and select syntax (argument names, `plural`,
  `select`, selectors such as `one`, `other`, `=1`, and `#`) and
  escapes as written, and capitalizes only the message text, nested
  branches included.
- For the test pack only, a second step that drops every plural branch that
  is neither `other` nor `=N`.
- The test pack's `ui.ron` made at load from English's `ui.ron` with
  that function, wherever the test files are embedded (ADR-0057), so
  the game, the tests, `cargo shuyi check` and `cargo shuyi
  lang-status` all read the same pack.
- An override file of the exceptions only: `title.continue` (stale),
  `title.crashed` (Chinese) and `results.exp` (too long on purpose), the
  `title.credits` key left missing, and any hand-made entry a test reads.
- `shouting()` built on the same function.
- ADR-0045 amended.
- A row in `docs/engine/friction.md` (game-side structure, follow-up
  engine#2353).

**Out (do not do):**
- `assets-test/lang/test/data.ron` and `dialogue/`: they translate only a
  few names and lines on purpose (0235), and the tests check that.
- The engine's pseudo-language (engine#2353), text stretching or
  accents, and any change to the engine's pack format or checks.
- English text, the real language packs, or what a player sees.
- What the wide-glyph and line-breaking tests check (0236, 0237, 0239).

## Implementation steps

Expected size: about 80-120 production lines (the capitals function, the
branch drop and the load hook), about 120 test lines, and about 1,700 lines
of `ui.ron` deleted. `cargo xtask pr-size` counts the deletions, so plan
about 1,950 changed lines; nothing else goes in this PR. If the estimate
passes 2,000, land `capitals()` and `shouting()` (steps 1 and 6) first, as
their own ticket.

1. **Capitals.** In `crates/content/src/lang.rs` (or a `lang/capitals.rs`
   beside it), add `pub fn capitals(text: &str) -> String`. Walk the text
   once: outside braces, `to_uppercase()`; a `{name}` placeholder stays
   as written; in `{arg, plural, ...}` and `{arg, select, ...}` the
   argument, the keyword, each selector and `#` stay as written, and
   each branch's `{...}` body is capitalized recursively (it may hold
   placeholders such as `{from}`). Escapes are already decoded by RON,
   so `\n` is a newline here. Reuse the engine's message parser if
   `shuyi_assets::lang` exposes one; otherwise write the small walk and
   note it in the friction row.
   `capitals` keeps every plural selector as written, which `shouting()`
   needs. The test pack's generator also drops each plural branch that is
   neither `other` nor `=N`, nested plurals included, because the engine
   refuses `one` for the tag `test`: a second function, or a flag, used only
   in step 3.
2. **Where the overrides live.** Keep `assets-test/lang/test/ui.ron` in
   today's format, holding only exception entries. The keys left
   missing on purpose need a list: first check what the engine's pack
   loader, `check` and `lang-status` accept beside a pack (ADR-0045
   says any other file in a language's directory is an error). If a file
   such as `assets-test/lang/test.generate.ron` with
   `(missing: ["title.credits"])` is accepted, use it; otherwise pick
   the nearest accepted place and record it in the ADR amendment.
3. **Load.** Where `trpg_content::lang::load` builds the `test` pack's
   `PackSources`, build its `ui` from `english_ui()`: for every English
   key not in the override file and not in the missing list, an entry
   `(key, source: english, text: <step 1's text, `one` branches dropped>)`,
   then the override entries as written. Read the English text from both
   entry forms: a plain string, or a struct with `text`, `max_cells` and
   `note`. Only builds that embed the test files do this; a shipping build has no test pack (ADR-0057). Keep the cost to one
   pass at load.
4. **Delete** every entry of `ui.ron` that step 3 makes the same. Keep
   `keys.chord_join` and `key_bindings.press_a_*` only if a test reads
   their hand-made text (`grep -rn "PLUS\|PRESS a" crates`); otherwise
   let them be generated and say so in the completion notes. Rewrite the
   file's header comment to say what it holds now.
5. **Tests that read the file.** `the_embedded_languages_load`
   (`lang.rs`) and `the_test_pack_has_stale_missing_and_orphaned_text`
   (`game_tools/tests.rs`) keep their asserts; add a comment that
   the missing and stale entries are the override file's. Check
   `lang/data_tests.rs`, which asserts the same missing key.
   `check_finds_a_character_the_atlas_cant_draw`
   (`game_tools/tests.rs`) edits `text: "NEW GAME"` in the file:
   make it add an override entry with the snowman instead.
6. **`shouting()`** (`crates/ui/src/words.rs`): use
   `trpg_content::lang::capitals` and drop its tips and lessons filter
   if their placeholders now survive (the tests that use it, in
   `item_tests.rs`, `magic_tests.rs`, `mode.rs` and `words.rs`, must pass
   unchanged).
7. **ADR-0045:** amend the *0233* paragraph with the `write-adr` skill:
   the test pack's screen text is made from English in capitals at load,
   an override file keeps the deliberate exceptions, its path is
   `assets-test/lang/test/`, and engine#2353 is the later replacement.
8. **Friction row** in `docs/engine/friction.md` for this game-side
   structure, follow-up engine#2353, and measure with `cargo xtask
   code-lines` and `cargo xtask pr-size`.

## Acceptance criteria

- [ ] `assets-test/lang/test/ui.ron` holds only exception entries (under
      about 30 lines); `grep -c "key:"` on it is under 10.
- [ ] A unit test adds a key to a copy of English's text and gets its
      capitals entry with no test-pack edit.
- [ ] `capitals` has unit tests for a placeholder, each of the 6 plural
      messages above, a nested placeholder in a plural branch, `#`, and
      a newline.
- [ ] A test of the generated text of the five messages that lose their `one`
      branch equals today's hand-written text (for example `{count, plural,
      other {# UNITS}}` for `save.army`), and the generated pack loads.
- [ ] `title.crashed` is still in Chinese and `results.exp` still
      "EXPERIENCE", and the tests that read them pass unchanged.
- [ ] `the_embedded_languages_load` and
      `the_test_pack_has_stale_missing_and_orphaned_text` pass with the
      same asserts.
- [ ] `cargo shuyi lang-status test` reports the same missing, stale
      and orphaned lists as before the change.
- [ ] ADR-0045 is amended and `docs/engine/friction.md` has the row.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `capitals` (the cases above); the generated pack against a
  small English map with an override and a missing key.
- Integration: the existing language tests (`crates/ui/tests/it/language.rs`,
  `lang.rs`, `game_tools/tests.rs`) unchanged in what they check.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
