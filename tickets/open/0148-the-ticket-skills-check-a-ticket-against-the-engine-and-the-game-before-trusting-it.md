---
id: "0148"
title: The ticket skills check a ticket against the engine and the game before trusting it
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 0148 — The ticket skills check a ticket against the engine and the game before trusting it

## Context

The retro of game PRs #513–#580 (2026-11-08) found several slips that
need judgement rather than a lint, so they belong in the skills:

- **Engine-shaped code written in the game.** 0721's `cargo xtask voice`
  (#540) put a generic voice cast reader and clip plan (about 240 lines)
  in the game's xtask. Three days later engine 2250/2251 (engine #291,
  #303, +1,156 lines) rebuilt that logic, and game 1242 will delete the
  game's copy. The ticket never ran `engine-change` §1's row-by-row
  test. #540 reported "workaround no", and the friction ratio (1.6×)
  could not catch it because the estimate already counted the generic
  code.
- **An engine API assumed, not checked:**
  - 0859 (#563) assumed screens knew a clip's length, which brought in
    engine 2255, a workaround and engine 3210 → 3212;
  - #566 unblocked 1170 from the pin ledger alone, and starting it 37
    minutes later re-blocked it (#571) on engine 2388 and 3096.
- **A calibration tuned around a known fault.** #535 re-tuned Chapter 2
  while it knew of a bot fault, though its ticket said to fix bot faults
  first. #538's fix then pushed a band out and 0524 re-tuned.
- **Work in progress shipped beside its fix.** #563 shipped a
  0.08 s-per-character workaround on top of pin #572, which already had
  engine 2255's end-of-clip report. Its removal (0863) is now redo work.
  #563 was also opened before its engine blocker merged, and sat red
  about 10 hours without being a draft.
- **Decisions whose evidence lives outside a repository.** The test
  scripts behind ADR-0109 (#524) exist only in `D:\voice-lab\`.
- **Art waiting on Nick inside a chapter ticket's Scope In:** deferred
  three times (0848, 0849, 0850 → 0862).
- **Engine steps Nick has objected to.** `engine-change` step 3.2 says a
  change of a few lines "needs no engine ticket"; Nick on one such PR
  (engine #294): "the engine fix should have a ticket written for it and
  closed in same PR." Its steps 2, 3.6 and 7 have the game ticket's own
  session move the pin; after engine #393 he asked that a pin move be a
  session of its own, once he says both sides are ready. These two rules
  are in one harness's memory only, so other sessions follow the skill.
- **A stale PR template.** `.github/pull_request_template.md` still has
  "Sign-off", which Nick dropped, and lacks the lines `work-ticket` §6
  asks for.

The engine's twin, engine 2584, is done at the pin: its `work-ticket` and
`write-ticket` (*Check the claims against the code*) hold finished wording.

Amended 2026-12-22 (full audit,
[report](../../docs/research/2026-12-22-full-audit.md)): the engine
steps say what Nick asked for, and the picture-link rule is gone (game
pictures live in the private repository, ADR-0146). Proposal for Nick:
this ticket takes 0151's only leftover, the PR template, and 0151 closes
with it.

## Nick input

None before the work. The PR body states the two changed engine rules in
plain words, so he can veto them: every engine PR has its own engine
ticket, and the game's pin moves in a session of its own after his word.

## Scope

**In:**
- `write-ticket` and `engine-friction`: a tool or infrastructure ticket
  says, part by part, engine or game, with `engine-change` §1's test
  written in the ticket. A part another game would write the same way
  is an engine request first. Generic logic over about 100 lines is a
  signal beside the ratio.
- `write-ticket` and `work-ticket`: every engine API a ticket's steps
  call is named and checked at the pinned revision (`cargo xtask engine`
  checkout, or `gh api` at the pin, as `work-ticket` §1 reads it). A ticket is unblocked by
  starting it, or by checking its steps against the pin, never from the
  ledger alone.
- `work-ticket`:
  - a calibration or tuning ticket that meets a bot fault stops, files
    the fault, and blocks on it;
  - a PR whose engine blocker hasn't merged opens as a draft;
  - a ticket about to build a workaround first checks that the pin
    doesn't already end it; link `engine-pin` step 5 (*Workarounds the pin
    ends*) for the markers instead of restating it;
  - scripts and data behind a decision are committed (under `tools/` or
    `docs/`), never left on a local disk.
- `write-ticket`: art Nick must build or buy goes in its own blocked
  ticket, not a chapter's Scope In.
- `engine-change`, `work-ticket` and `engine-pin`:
  - every engine PR, however small, carries its own engine ticket, written
    and closed in that PR, after Nick's OK. The no-ticket escape in
    `engine-change` step 3.2 goes;
  - the game's pin moves in a session of its own (the `engine-pin` skill),
    once Nick says both sides are ready. The game ticket waits for that
    move or ships its marked workaround. Change `engine-change` steps 2,
    3.6, 3.7, 4 and 7, `work-ticket` §1 (the "`behind` or `diverged`" case)
    and §3 where it touches this, and `engine-pin`'s note that a ticket
    may move the pin itself. `AGENTS.md` rule 1's last sentence follows.
- `.github/pull_request_template.md`: deleted, since `work-ticket` §6
  describes the PR body; or, if something reads it, cut to §6's headings,
  with no Sign-off and 1507's *Harness problems* wording kept (written only
  when there is one). Say which and why.

**Out (do not do):**
- Lints for these (0143, 0144, 0147 and 0181 do the deterministic
  ones).
- The engine's skills, its `write-ticket`'s own small-change escape
  included (an engine step, with Nick's OK).
- The PR-body check (0181).

**Order:** 0189 (the rules' line budget) comes first; its `blocks` line says
so. Each new rule here replaces a line or goes in a file under
`references/`, so that its budgets hold.

## Implementation steps

1. Read the engine's `work-ticket` and `write-ticket` at the pin and copy
   the wording that fits.
2. Edit `write-ticket`, `work-ticket`, `engine-change`,
   `engine-friction` and `engine-pin` under `.claude/skills/`, each rule
   in its section with a one-line reason. Read `engine-change` whole
   afterwards: no step may still say a game ticket's session runs `cargo
   xtask engine-pin`, or that an engine PR needs no ticket.
3. Search the repository for readers of the PR template, then delete or
   cut it. If 0151 is still open, propose closing it in the PR.
4. Run `pwsh -File scripts/sync-agent-skills.ps1` and `-Check`.

## Acceptance criteria

- [ ] Each bullet of *In* is a rule or step in its skill, with its reason.
- [ ] `engine-change`, `work-ticket` and `engine-pin` agree: an engine
      ticket for every engine PR, and the pin moved only in its own
      session. The PR body says both in plain words.
- [ ] The PR template is gone, or matches `work-ticket` §6 with no
      Sign-off.
- [ ] `work-ticket` and `write-ticket` are within 0189's budgets.
- [ ] `pwsh -File scripts/sync-agent-skills.ps1 -Check` passes.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- None beyond the gates (skill text).

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
