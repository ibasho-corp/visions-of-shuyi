---
id: "0178"
title: The playtest's shared tool program leaves its run only encrypted
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 0178 — The playtest's shared tool program leaves its run only encrypted

## Context

A revision of an accepted risk, not a new leak. ADR-0117 §4 keeps every
build that embeds the private content out of public artifacts, with one
exception: `playtest.yml`'s `build` job builds the game's tool program
(`cargo build --release --locked -p trpg-tools`), which links `trpg-content`
and so embeds the content, and uploads `target/release/trpg-tools` as the
artifact `playtest-tools` (`retention-days: 1`). Two jobs download it:

- `play`, one job per battle or half battle;
- `merge`, which joins the two halves of a split battle (0173). It has no
  secret, no checkout and no content today, so it breaks if only `play`
  learns to decrypt.

A public repository's artifacts can be downloaded by any signed-in GitHub
user, here for a day after each run that plays (a run that reuses reports
uploads none). The retro
([T15](../../docs/research/retro-2026-11-17-prs-616-735.md)) asked for an ADR
revision.

The cheapest close: `build` encrypts the program with a key only the
repository's secrets give, and the jobs that read it decrypt it. `play`
already gets `secrets.PRIVATE_ASSETS_KEY` (it checks out the content with
it), and a fork's run has neither, so it fails at `private-assets`
(`required: "true"`) either way. Rejected: passing the program through
`actions/cache` (0171 shows a fork's pull request can restore `main`'s
caches), and building it in each `play` job (minutes and runner slots on
every play).

0171 (done) added the test that fails a job with private files that uploads
a build, `no_job_with_private_files_caches_or_uploads_a_build`, with this
artifact as an allowed one (`workflow_guard::ALLOWED_UPLOADS` in
`crates/xtask/src/workflow_guard.rs`). This ticket narrows that entry to the
encrypted file. `story-check` on the writer's mirror stays as ADR-0122's
Consequences accept it (a private repository, a hired writer).

Amended 2026-12-22 (full audit): brought up to date with `trpg-tools` and
the `merge` job ([report](../../docs/research/2026-12-22-full-audit.md)).

## Nick input

None. The key is the existing `PRIVATE_ASSETS_KEY` secret, so no new secret
is set up.

## Scope

**In:**
- One small script that encrypts and decrypts, used by `build`, `play` and
  `merge`, with a guard step that proves the uploaded file holds no content.
- 0171's workflow check: its entry names the encrypted file only.
- ADR-0117 §4 rewritten for the new rule.

**Out (do not do):**
- `story-check` on the mirror (ADR-0122 accepts it).
- Caches (0171), logs that quote a content line (ADR-0117 §4 accepts
  them), the battle reports and the parts (no build in them).
- Making the program read the content from disk at run time instead of
  embedding it: a larger change, only if encryption fails here.
- A new secret, or any repository setting (Nick's).
- What the jobs run (1747, 1404). Either order: every job that still
  downloads the program keeps the decrypt step.

**Order with other tickets:**
- **1400** (the leak check on the engine's), either order. If it is done,
  `ALLOWED_UPLOADS` is gone and step 6 edits `private_assets.leaks.uploads`
  in `shuyi.ron` instead.
- **1297** (Dependabot's runs get no key), either order. A run without the
  key has no content either, once 1297 lands. It never uploads a program
  that embeds the content: it skips playing, or, if 1297 chose to play the
  public battles, step 1's script passes the public-files program through.

## Implementation steps

Expected size: about 70 lines of workflow and script, 15 of ADR, 5 of test.

1. **The script**, `.github/playtest-seal.sh seal|open`, with the key in the
   environment variable `PASS`, never on the command line or in a log:
   - `seal` runs `openssl enc -aes-256-cbc -pbkdf2 -iter 200000 -salt -pass
     env:PASS -in target/release/trpg-tools -out
     target/release/trpg-tools.enc`;
   - `open` runs the same with `-d`, from the `.enc` file to
     `target/release/trpg-tools`, removes the `.enc` and makes the program
     executable;
   - with `PASS` empty, `seal` fails when `assets-private/content` exists.
     When it doesn't, the program holds only public files: `seal` copies it
     to the `.enc` name, and `open` renames back a file that doesn't start
     with openssl's `Salted__`.
2. **Encrypt in `build`.** After `cargo build --release --locked -p
   trpg-tools`, a step with `env: PASS: ${{ secrets.PRIVATE_ASSETS_KEY }}`
   runs `seal`.
3. **Guard it** in the same job, before the upload, when the content is
   there. Take a needle from the content at run time, never written into
   the public workflow: the first line of 40 characters or more of a file in
   `assets-private/content/battles/` (one line, because `grep -F` reads each
   line of its pattern as a pattern of its own; read it with `awk`, not
   `| head -1`, which fails under `pipefail`). Look for it with `grep -qaF`
   in the **plain** program first; if it isn't there, try the next file, and
   fail when no file's line is found, since then the guard proves nothing.
   Then fail if it is in the `.enc` file, or if that file doesn't start with
   `Salted__`. Print only the file's name and found or absent.
4. **Upload only the `.enc`.** The `upload-artifact` step gets
   `path: target/release/trpg-tools.enc`; keep the name `playtest-tools`,
   the one-day retention and `if-no-files-found: error`.
5. **Decrypt in `play` and in `merge`.** After each job's download of
   `playtest-tools`, a step with the same `env: PASS`, on that step only,
   runs `open`. `merge` has no checkout: add one of the script alone
   (`sparse-checkout`, as `ci-result` does), before the downloads, since a
   checkout empties the folder. Rewrite the comment above `build`: the
   program embeds the content, so it leaves the job only encrypted
   (ADR-0117 §4, this ticket).
6. **0171's check.** In `workflow_guard::ALLOWED_UPLOADS`, the entry for
   `playtest.yml`, `build` becomes `target/release/trpg-tools.enc`, with the
   reason: encrypted, ADR-0117 §4. The other entries stay. (If 1400 is
   done, see **Order** above.)
7. **ADR-0117 §4.** Replace the third bullet, and the words on the xtask
   upload in the 2026-11-17 amendment: no build that embeds the content
   leaves a job in the clear; `playtest.yml`'s shared program is uploaded
   encrypted with a key derived from the secret (PBKDF2), and the job checks
   that before uploading. Add 0178 to the ADR's related tickets and a dated
   amendment note in its status line.

## Acceptance criteria

- [ ] On the PR's Playtest run (a change to `playtest.yml` plays), the
      `build` job's guard step prints "found" for the plain program and
      "absent" for the `.enc`, and every `play` job passes.
- [ ] In that run, or one started by hand, a split battle (`SPLIT_BATTLES`)
      passes its `merge` job and has its report in the summary.
- [ ] `gh run download <run> -n playtest-tools` gives only
      `trpg-tools.enc`, whose first 8 bytes are `Salted__` (said in the
      Completion notes).
- [ ] `cargo test -p xtask no_job_with_private_files` passes, and fails
      when the upload's path is set back to `target/release/trpg-tools`
      (tried, and said in the notes).
- [ ] `seal` with an empty `PASS` fails when the content is checked out
      (tried, and said in the notes).
- [ ] The key is in no step's `env:` but the encrypt and decrypt ones
      (beside the `key:` input of `private-assets`), and in no log.
- [ ] ADR-0117 §4 no longer lists a content-embedding artifact in the
      clear.
- [ ] `zizmor` (`security.yml`) passes on `playtest.yml`.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: 0171's workflow check with the narrowed entry.
- Property: none.
- Snapshot / integration: the guard step and one full Playtest run on
  the PR, split battles included.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
