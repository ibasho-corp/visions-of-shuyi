---
id: "1268"
title: "The reveal kit's tooling, tried once, before the store page and its footage go public"
type: infra
milestone: M8 Release
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1268 — The reveal kit's tooling, tried once, before anything goes public

## Context

The engine pin move of 2026-11-14 passed engine PR #411 (engine ticket
2816, the engine's ADR-0116): `cargo shuyi reveal prepare` writes a kit,
from a `reveal` part of `shuyi.ron`, that keeps the evidence of what is
the game's and when, before its first public footage: the approved
captures copied whole, the builds by hash (none for a store page alone,
or a release's `SHA256SUMS`), the receipts, salted commitments, a
manifest of every file's SHA-256 sealed by its own digest, an
`EVIDENCE.md` and a `CHECKLIST.md`. `cargo shuyi reveal verify` checks a
copy anywhere, by hashes only. The `shuyi-ship` skill's step 9 says how.

The game's first deliberate reveal is its Steam store page and trailer
footage (0943, moved out of 0903 on 2026-12-21; after 0906's title check) and the itch.io page going
public (0901). The README's pictures were removed on 2026-12-16 (old commits
still show them); captures now live in the private repository's
`pictures/store/` (ADR-0146). The kit covers what is approved from here on.

**0943 waits for this ticket**, and it is 0943 that has the store page's
address and the captures of 0941 and 0942. `reveal prepare` refuses a
`reveal` part without a whole `https://` `store_url`. So this ticket sets
the tooling up and proves it with a trial kit; 0943 makes the first real
one.

Amended 2026-12-22 (full audit, [report](../../docs/research/2026-12-22-full-audit.md)):
the first real kit moved to 0943, so the two no longer wait for each other.

## Nick input

None for the work. The kit's `CHECKLIST.md` reminds about copyright
registration (about US$65 in the US); whether to register is Nick's
business decision, not a design one: tell him plainly in the PR, with
the checklist's line, and record nothing as decided.

## Scope

**In:**
- A `reveal` part in `shuyi.ron`:
  - `store_url`: a placeholder `https://` address, with a comment that says
    0943 puts the real one in;
  - no `captures` yet: 0943 lists them, from the private `pictures/store/`;
  - `salts` and `out` in the private repository's checkout
    (`assets-private/`), outside `content/`, never in this repository. Press
    and playtest copies (1272) keep their signed ledger, `recipients.ron`,
    beside the kit's folder.
- The salts file, made by `cargo shuyi reveal commit <file>` on one private
  design document. `prepare` fails while the file `salts` names is missing.
  It is a private pull request with its pin file (`content-change`).
- `docs/releasing.md`: when to run `reveal prepare` (before each store page
  or footage goes public), where the kit and its digest are kept (the digest
  in a pushed commit or tag, which dates it; the kit in the private
  repository), and `reveal verify`.
- `docs/releasing.md`, *A press or playtest copy*, says what a copy needs
  before a store page exists: `export --recipient` refuses without a kit
  that verifies, so make a real kit with the address of a page that does
  exist (the demo's or the game's itch.io page) and the captures approved so
  far, never the trial kit. `prepare` empties the older kit's folder, so
  commit that kit in the private repository before making the next.
- A trial run (step 3), deleted afterward.

**Out (do not do):**
- The first real kit for the store page: 0943 makes it, with the real
  address and 0941's and 0942's captures.
- Making the pictures, the trailer or the store page (0941, 0942, 0943,
  0901).
- Deciding copyright registration.

## Implementation steps

1. Read the `shuyi-ship` skill's step 9 and the engine's ADR-0116.
2. Add the `reveal` part and the salts file.
3. The trial: list one existing private picture as a capture (locally, not
   committed), run `cargo shuyi reveal prepare`, copy the kit to a folder
   elsewhere, and run `cargo shuyi reveal verify <copy> --digest <digest>`.
   Change one byte of the copy and see it fail. Then delete the kit and the
   copy and take the capture out again.
4. `docs/releasing.md`.

## Acceptance criteria

- [ ] A trial kit prepares from `shuyi.ron` and `reveal verify --digest`
      passes on a copy elsewhere (the output is in the PR, without the
      picture). It is not committed as the real one, here or in the private
      repository.
- [ ] `shuyi.ron`'s `store_url` is marked as a placeholder that 0943 replaces.
- [ ] The salts file is in the private repository's checkout and in no tracked file here (`git ls-files` shows none).
- [ ] `docs/releasing.md` has the steps, and what a playtest copy needs
      before a store page exists.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

None beyond the gates; the verify run's output is in the PR.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
