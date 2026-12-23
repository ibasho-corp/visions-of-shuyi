---
id: "1015"
title: "Mods screen on the title menu, and saves that remember their mods"
type: feature
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: ["1014", "0054"]
nick_input: none
completed:
---

# 1015 — Mods screen, and saves that remember their mods

## Context

1014 loads the enabled mods at startup from storage key `mods`. Players
need a screen to turn mods on and off and order them, and to see why a mod
didn't load. 1011's ADR says a save records the mods it was made with, and
0054 decides whether modded saves are marked or kept apart.

A save of another `SAVE_VERSION` is refused, not migrated (ADR-0039 §4,
`crates/core/src/save.rs`), so raising the version would lose every
player's saves. A field left out at its default needs no new version:
`Campaign::tutorial`, `lessons_done` and `world` were added to version 2
that way.

Amended 2026-12-22 (full audit): no save version bump, no migration.
Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)).

## Nick input

None. Verified by tests and `cargo shuyi frame-png` pictures in the PR.
What is left to judge by playing goes on 1023's list for the next playtest
after 1064: is the Mods screen clear when turning a mod on?

## Scope

**In:**
- `Mods` on the title menu (`crates/ui/src/screens/title.rs`), only when at
  least one mod is installed or a problem was found.
- A Mods screen: every installed mod (name, version, author), on or off,
  moved up and down, problems from 1014 shown under the mod; saving writes
  storage key `mods`; a line says changes apply at the next launch.
- `SaveFile` (`crates/core/src/save.rs`) gains `mods`, the ids and versions
  of the enabled mods in load order, as `Vec<ModStamp>` (engine#2147's
  `shuyi_core::made::ModStamp`), with `#[serde(default,
  skip_serializing_if = "Vec::is_empty")]`. `SAVE_VERSION` stays 2. An
  unmodded save is written byte for byte as today, and a save without the
  field loads as unmodded.
- Loading a save whose mods differ from the enabled ones asks first,
  naming what's missing or changed.
- Whatever 0054 decided for modded saves (a mark on the slot, or a separate
  list).

**Out (do not do):** reloading content without a restart; downloading
mods; Workshop (1024); the web build.

## Implementation steps

1. Read ADR-0017 (screens), ADR-0039 (saves), ADR-0045 (screen text from
   the language file: every new string goes in `assets/lang/en/ui.ron`),
   the `keyboard-input` skill (no hard-coded keys; reuse existing actions
   for move, confirm, cancel; add an Action only if one is missing), 1014's
   problem list and 0054's answers.
2. The screen in `crates/ui/src/screens/mods.rs`, following an existing
   list screen (the save slot screen in `screens/save.rs` is the closest).
3. Save changes as above. Add the field to the *Versions* note at the top
   of `save.rs`. Don't touch the golden saves
   (`crates/core/tests/fixtures/save_v2_*.ron`).
4. Snapshot the screen with two test mods, one with a problem.

## Acceptance criteria

- [ ] `Mods` appears on the title only when mods or problems exist
      (Harness test).
- [ ] Turning a mod on and moving it writes the expected `mods` value to
      `MemoryStorage` (Harness test).
- [ ] A save made with a mod records it; loading it without the mod asks
      first (Harness test).
- [ ] A version 2 save without the field loads as unmodded, and the golden
      saves are unchanged (`crates/core/tests/it/save_format.rs`).
- [ ] No hard-coded key or literal screen text (`cargo xtask check-keys`,
      `cargo xtask check-text`).
- [ ] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md
      rule 11), or the ticket changes no game system.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: save round trip with mods, and without (no `mods` in the text).
- Snapshot / integration: the Mods screen; Harness flows above.

## Completion notes
