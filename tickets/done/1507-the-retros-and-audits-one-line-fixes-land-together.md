---
id: "1507"
title: The retro's and audit's one-line fixes land together, with no net growth of the skills
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-15
---

# 1507 — The retro's and audit's one-line fixes land together, with no net growth of the skills

## Context

Filed by the retro of PRs #958–#1026
([`docs/research/retro-2026-12-14-prs-958-1026.md`](../../docs/research/retro-2026-12-14-prs-958-1026.md),
§3 and §6, *Bundled one-line fixes*), bucket *Process one-liners*, the
only ticket in that bucket. Its siblings in the same retro are 1502
(Fix now, with the amended 0177), 1503 and 1504 (Code structure, with
the amended 0857), 1505, 1506 and 1500 (in PR #1027) (CI cost, with the amended 0176,
0185, 1207, 0175, 0134 and 1473), 1508 (Act 1 focus, with the amended
0182 and 0184) and 1509 (Tooling).

It follows the pattern of 1429 (`tickets/done/1429-…`): the one-line
process fixes of one retro (and here also of the 2026-12-13 harness
audit, 1485–1492) go in one ticket and one PR, because a one-liner parked
inside a larger ticket slips a full window. The retro measured that: all
6 new tickets of the last retro merged within about 13 hours, and 13 of
its 14 amendments are still open.

The causes behind the ten parts, all from the report's §6:

- **4 of the 5 follow-up fix PRs had one cause**: the PR checked a
  sample (one lesson, a push with "nothing pushed", the default build
  only, 4 exact phrases) instead of every place its change reached.
  The fixes cost 1,393 lines (#981 1,128, #1005 124, #1021 141) and
  about 6–8 agent-hours.
- **0935 duplicated 1320** and cost #972 (47 minutes), because the
  archive step never searched `tickets/open` for the setting it changed.
- **15 of 32 code PRs needed a mutant round** (3 of 14 after 1429, about
  the old baseline). The misses cluster in three kinds (§6, part f).
- **The audit made 9 PRs** (1485–1492 and #1022) where about 3 would do.
- **#1022's title** still says "is one entry" though the PR changed that
  premise; **#982** recorded 2.0× friction when the true ratio was about
  0.9×, because `code-lines` was read before the last code commit.
- **#992 and #995** left a post-merge criterion unticked with no ticket;
  this retro confirmed both in production by hand.

## Nick input

None.

## Scope

Each part is a sentence or two **in an existing paragraph**, not a new
paragraph or section. **A rule out for each rule in** (the retro skill,
§5): every added line replaces or shortens one in the same file, so no
touched skill grows. Line numbers below are as of 2026-12-14; find each
place by its text.

**In:**
- **(a) A check covers every instance the change reaches.**
  `work-ticket` §4, the paragraph "A grep that proves something is gone
  …": widen it to say a check covers every topic, file or battle the
  data drives; every feature set that compiles a touched public type;
  the real permission of any remote a workflow writes to; and, for a
  reversal, a grep for the concept, not for the old sentences.
  `engine-pin` *Steps*: one line, build with `--all-features` (at least
  `-p trpg-content --features private-assets --tests`) before opening
  the pin PR. If the amended 0177 has landed first with its own
  engine-pin check, this line is already there: skip it.
- **(b) The archive step greps `tickets/open`.** `work-ticket` §5, step
  1 or 3: before the `git mv`, grep `tickets/open` for the setting,
  symbol or feature the change touched, and update or close any ticket
  it makes redundant (0935/1320).
- **(c) CI-only facts go in the PR body.** `work-ticket` §6: facts only
  CI knows (a bench size, run ids, the PR's own number) go in the PR
  body, never in a commit; engine issues and follow-up tickets are filed
  before the first push.
- **(d) The retro supersedes instead of amending.** `retro` skill §5
  (the current file, after this branch's change to 20 finding agents):
  replace "Prefer amending an open ticket over a near-duplicate" with
  "supersede or close a ticket carried once"; the retro's tickets name
  the 3 oldest carried process tickets; §4's *Headline* reports the Act 1
  share (merged PRs that closed a ticket blocking 1064, of all merged PRs
  in the window). Use the same measure as 0182's amendment if it has
  landed.
- **(e) One audit, one ticket.** `write-ticket` step 5: text-only fixes
  from one audit go in one ticket and one PR (tooling changes stay
  separate).
- **(f) Mutants listed before push.** `run-gates`, *Mutation testing*,
  the paragraph "For each mutant in code this change added …": name the
  three miss kinds to check first (a size or offset term needs a fixture
  where it is non-zero; every new error variant or match arm gets a case;
  a flipped `&&`/`||` or `>`/`>=`), shortening the per-file example
  there. `work-ticket` §6's PR body list gains "Mutants listed before
  push: N" in place of words it no longer needs.
- **(g) Harness line and retitles.** `.github/pull_request_template.md`'s
  *Harness problems* section says to write it only when there is one,
  matching `work-ticket` §6. `work-ticket` §6: a PR that departs from its
  ticket's premise is retitled (#1022).
- **(h) ROADMAP's storefront-hook paragraph.** `docs/ROADMAP.md`, *After
  Chapter 1*, "Building starts after the Act 1 playtest (1064)" (about
  line 723): since #939 (11-30), 1277, 1278, 1095 and 1281 run alongside
  Act 1. Say that instead, in the same sentence.
- **(i) An unticked post-merge criterion gets a ticket.** `work-ticket`
  §4 (where criteria are ticked) or §5: a criterion that can only be
  checked after merge is either verified by a later session's ticket,
  filed before the PR opens, or dropped.
- **(j) Re-measure after the last commit.** `work-ticket` §4, "Measure
  the change against the estimate": the measure is taken after the last
  code commit, and the PR body's numbers come from that run (#982).

**Out (do not do):**
- No new section, skill, reference file, lint or xtask command.
- No change to 0182's or 0184's interim steps (their own amendments), to
  1508's Act 1 split, or to what the retro skill says about agent counts.
- Nothing in `AGENTS.md` or `tickets/README.md`.
- No re-wording of paragraphs beyond the sentences a part replaces.

## Implementation steps

1. Record each touched file's line count (`wc -l`) before editing:
   `.claude/skills/work-ticket/SKILL.md`, `.claude/skills/retro/SKILL.md`,
   `.claude/skills/write-ticket/SKILL.md`, `.claude/skills/run-gates/SKILL.md`,
   `.claude/skills/engine-pin/SKILL.md`, `.github/pull_request_template.md`.
2. Apply parts (a)–(j) in the shared sources under `.claude/skills/`,
   each replacing or shortening a sentence in the same paragraph.
3. Run `pwsh -File scripts/sync-agent-skills.ps1`, then `-Check`
   (AGENTS.md, *Shared instructions and skills*).
4. Record the line counts again; none of the skill files is longer.
5. List in the PR body each part, the file and the sentence it replaced.

## Acceptance criteria

- [x] Parts (a)–(j) are each in the file named above (or (a)'s
      engine-pin line is skipped because 0177's amendment put it there,
      said in the notes).
- [x] `wc -l` of each touched `SKILL.md` is the same or lower than
      before; the PR body lists before and after.
- [x] `pwsh -File scripts/sync-agent-skills.ps1 -Check` passes.
- [x] `docs/ROADMAP.md` no longer says the storefront hook's building
      starts after the Act 1 playtest.
- [x] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system. (It changes none.)
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit / property: none (text only).
- The gates' skill-loader check (`sync-agent-skills.ps1 -Check`) and
  `cargo xtask ticket-lint`.

## Completion notes

Parts (a)–(j) each replace or shorten a sentence in the paragraph the
ticket named. Line counts, before → after: `work-ticket` 361 → 361,
`retro` 181 → 181, `write-ticket` 156 → 156, `run-gates` 191 → 191,
`engine-pin` 247 → 247, the PR template 17 → 17.

- (a) `work-ticket` §4's grep paragraph now opens with "a check covers
  every instance the change reaches" (topics, files and battles the data
  drives; feature sets; a remote's real permission; a reversal's concept),
  its 1167 example cut to one clause. `engine-pin` step 3: the
  `--all-features` build before the pin PR, in the "So run the gates"
  sentence (0177's amendment had not landed; its engine-pin check is
  still open, so the line was added here, and 0177 now says to replace
  it rather than add a second).
- (b) `work-ticket` §5 step 3 greps `tickets/open` before the `git mv`.
- (c) and (g) `work-ticket` §6: CI-only facts in the PR body, engine
  issues and follow-ups before the first push; a PR that departs from
  its ticket's premise is retitled. The PR template's *Harness problems*
  says to write it only when there is one.
- (d) `retro` §5: "Prefer amending…" gone for "supersede or close a
  ticket carried once"; new tickets name the 3 oldest carried process
  tickets. §4's *Headline* reports the Act 1 share (0182's amendment had
  not landed, so the ticket's measure).
- (e) `write-ticket` step 5: one audit's text-only fixes, one ticket.
- (f) `run-gates` *Mutation testing*: the three usual misses replace the
  per-file battle example; `work-ticket` §6's body list gains
  `Mutants listed before push: N`.
- (h) `docs/ROADMAP.md`: the storefront hook's 1277, 1278, 1095 and 1281
  run alongside Act 1 since #939.
- (i) `work-ticket` §4: a criterion only a merge can check gets a later
  session's ticket filed before the PR, or is dropped.
- (j) `work-ticket` §4: measure after the last code commit.

Deviations: to keep `work-ticket` from growing, its §6 `@word` bullet
lost the v0.1.0 story (AGENTS.md, *Environment*, tells it) and the
*Ticket and ADR numbers* bullet was tightened; `engine-pin`'s 2503 and
3520 examples were shortened. Following part (b), 0151 (the template
rewrite) and 0177 got a dated line each; neither is redundant.

GDD: no system change.

Nothing for the playtest: text-only process change.
