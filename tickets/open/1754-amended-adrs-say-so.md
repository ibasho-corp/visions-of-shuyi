---
id: "1754"
title: An amended ADR says so in its own status line, and the ticket lint warns when it doesn't
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1754 — An amended ADR says so in its own status line, and the ticket lint warns when it doesn't

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)).

`work-ticket` has a session read every ADR its ticket names, and the session
opens that ADR's file, not the index. Open tickets name 0038 and 0117 most
(about 60 each), then 0040 (about 30) and 0004 (about 25). Many of those files don't say that a later ADR changed
them. Counted from the `Amends:` and `Supersedes:` headers, **30 pairs over 20
older ADRs** where the older file never names the newer one, and 27 pairs where
its row in `docs/adr/README.md` doesn't.

What a session can follow by mistake today:

- 0040 §3 and 0117 §6 still prescribe `private-assets --pin`; ADR-0135
  replaced it with a pin file per change.
- 0016 and 0018 describe the old console size (0138, itself replaced by 0145:
  160 × 45).
- 0009 lists GitHub Releases and GitHub Pages, and 0023 is about the Pages
  build; ADR-0127 ended both.
- 0005 still specifies `.portrait` text files; 0043 made portraits PNG files.

The cause: `write-adr` step 5 covers only an ADR that is superseded whole.
Changing a part of one has no rule. And some amendments are in no header at
all: 0135 (of 0117) and 0141 (of 0135 and 0052) say it in their
`Related tickets:` line, 0135 names no change of 0040, and 0043 names none of
0005.

## Nick input

`None.`

## Scope

**In:**
- The rule in `write-adr`, the ADR template and the intro of
  `docs/adr/README.md`.
- The backfill of Status lines, index rows and missing `Amends:` headers.
- A warning in `cargo xtask ticket-lint` over `docs/adr/` only.
- `docs/story/README.md`: its sentence that a change is a pull request "that
  moves `assets-private.rev`" becomes the pin file (`cargo xtask assets-pin
  --add`, ADR-0135).

**Out (do not do):**
- Rewriting an old ADR's Context, Decision or Consequences. Only its header
  changes; the old text is the record.
- Making the check fail, in the gates or in CI: it warns.
- A new ADR: this changes how ADRs are kept, not a decision.
- `Extends:`, `Follows:`, `Builds on:` and `Related ADRs:`: they change
  nothing in the older ADR and need no pointer.
- Moving the lint to the engine (1423). If 1423 landed first and
  `ticket-lint` is the engine's program, give this check a command of its own
  in xtask and a step beside `ticket-lint` in `gates.rs` and in CI's
  `tickets` job.

## Implementation steps

1. **The rule** (`write-adr` step 5). An ADR that changes part of another:
   - has its own header line, `- **Amends:** ADR-NNNN §x (what changes)`,
     never only a mention in *Related tickets* or in the text;
   - adds `; <section or topic> amended by ADR-NNNN` to the older file's
     Status line and to its index row, in the same PR.

   Put the optional `Amends:` line in `docs/adr/0000-template.md`, and one
   sentence in the index's intro. Run
   `pwsh -File scripts/sync-agent-skills.ps1`.
2. **Missing headers:** add `Amends:` to 0135 (0117 §6, and 0040 §3 on the
   pin) and to 0141 (0135 §4, 0052), taking it out of their *Related tickets*
   line. Two more amend in their text only: 0075 (0060 §4) and 0125
   (0123 §1, whose Status says so already). Give both the header.
3. **Backfill.** For each pair, read the newer ADR's amendment and the section
   it names, then write the pointer in the older file's Status line and its
   index row. The pairs, older ← newer:
   0004 ← 0081 · 0009 ← 0108, 0127 · 0011 ← 0045 · 0016 ← 0036, 0045, 0138 ·
   0017 ← 0080 · 0018 ← 0128, 0138 · 0023 ← 0127 · 0026 ← 0046 ·
   0031 ← 0053, 0068 · 0032 ← 0046 · 0034 ← 0036, 0053 · 0038 ← 0128, 0147 ·
   0040 ← 0146 · 0046 ← 0109 · 0050 ← 0072, 0080 · 0053 ← 0068 ·
   0061 ← 0144 · 0069 ← 0072, 0080 · 0107 ← 0109 · 0112 ← 0114, 0115;
   from step 2, 0040 ← 0135, 0117 ← 0135, 0060 ← 0075.
   In the index row only: 0015 ← 0078, 0031 ← 0078, 0046 ← 0107.
   Where the amender was itself replaced, name both ("the console's size by
   ADR-0138, now ADR-0145").
   By hand, as no header links them: 0005's portrait format, by ADR-0043.
4. **The check.** A new module `crates/xtask/src/adr_lint.rs`, about 120
   production lines: a pure function from the ADR files and the index's text
   to a list of warnings. It reports
   - an ADR without exactly one index row, or a row whose file doesn't exist
     (0000, the template, has none);
   - for each `ADR-NNNN` in an `Amends:`, `Supersedes:` or
     `Supersedes in part:` header, the older file's Status line, or its index
     row, that doesn't name the newer number.

   A header's value runs over its continuation lines, so join them first. Take
   only ids written `ADR-NNNN`, never a ticket number in the same line. The
   command `ticket_lint` in `main.rs` prints them with its own warnings
   (`ticket-lint: warning: …`) and its exit code doesn't change. It already
   runs in the pre-push gate and in CI's `tickets` job, docs-only PRs
   included, so there is no new step.
5. If a pair in step 3 turns out to be no amendment, correct the newer ADR's
   header instead, and say which in the PR body.

**Expected size:** about 120 production lines, 100 of tests, 120 of docs.

## Acceptance criteria

- [ ] `cargo xtask ticket-lint` prints no ADR warning on the finished branch,
      and exits 0 on a fixture that has some.
- [ ] The first lines of 0004, 0005, 0009, 0016, 0017, 0018, 0023, 0040 and
      0117 each say which part a later ADR changed, and which ADR.
- [ ] 0135 and 0141 have an `Amends:` line.
- [ ] `git diff docs/adr` changes only header lines, the index, its intro and
      the template.
- [ ] `write-adr` says what to do for a partial change, and
      `sync-agent-skills.ps1 -Check` passes.
- [ ] `docs/story/README.md` describes the pin file.
- [ ] The ticket changes no game system, so no GDD part.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`adr_lint.rs`): a missing pointer in the Status line; one missing in
  the index row; both present; an `Amends:` over two lines naming two ADRs; a
  ticket number in the header is ignored; `Extends:` asks for nothing; a
  missing, a doubled and a dead index row.
- Unit (`main.rs` or `tests/cli.rs`): ADR warnings leave the exit code at 0.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
