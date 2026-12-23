---
id: "1644"
title: "The engine watcher reads all the engine's public crates again, and the web package check stops copying the engine's file list"
type: bug
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1644 — The engine watcher reads all the engine's public crates again, and the web package check stops copying the engine's file list

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)). Two places in
this repository read or copy a list the engine owns.

**1. The watcher sees 1 of 18 crates.** `api_dirs`
(`crates/engine-watch/src/lib.rs`) finds the engine's public crates by
taking the quoted strings between the first `[` and the first `]` after
`pub const API_CRATES =` in the engine's `crates/xtask/src/api.rs`. Since
2026-11-06 the list holds structs with a list inside:

```rust
pub const API_CRATES: &[ApiCrate] = &[
    ApiCrate {
        name: "shuyi-core",
        features: Features::Only(&["std", "schema", "toy", "bots"]),
    },
```

- **Expected:** the folders of all 18 crates.
- **Actual:** `crates/core/` and four folders that don't exist (`std`,
  `schema`, `toy`, `bots`). The answer is `Some`, so the fallback list and
  its note never show. The unit test feeds only the first form, `&[&str]`.
- **Effect:** a breaking engine PR that adds public items outside `core`
  is left out of *New for games*, and `cargo xtask engine-pin --check`
  never asks for a decision on what it adds. Of 87 engine PRs labeled
  `api: breaking` merged since 2026-11-02, 84 add public items and 75 of
  those add none in `core`. 44 of the 75 have only a `fixed:` in
  `docs/engine/pins.md`, which is what the check exists to refuse.

**2. The web package check copies the engine's file list.**
`scripts/check-release-package.sh` names the engine's web page, the wasm
and 11 scripts by hand and fails on any difference. Four pin moves had to
edit it and one miss needed ticket 0912. It runs only from
`release.yml`, so a pull request that moves the pin doesn't see the
failure. `ci.yml`'s `export` job already builds the same web package on
every code change. The "no extra file" half is also done by the export
itself since 1208: a file `shuyi.ron`'s `disclosure.allowed_files` doesn't
name is refused (`SH3012`).

## Nick input

None.

## Scope

**In:**
- `api_dirs` for every form the list has had, with the fallback when too
  little comes out.
- The package check reads the scripts from the built page and fails only
  on missing files; `ci.yml`'s `export` job runs it.

**Out (do not do):**
- Judging the 44 old ledger rows again: list them in the PR body for the
  next friction sweep (1432).
- The macOS slice check (0936), running `release.yml` on pull requests
  (0175), the `engine-pin` issue's completeness and size (1637). Either
  order works with each.
- Any change to `disclosure`'s lists, or to the engine.

## Implementation steps

Expected size: about 15 production lines and 30 test lines of Rust, about
25 lines of shell and workflow.

1. **`api_dirs`.** Read from `pub const API_CRATES` to the list's own end
   (a line `];`, or `];` on the same line for a one-line list) and keep
   only the quoted strings that are `shuyi` or start with `shuyi-`. Return
   `None` when fewer come out than `FALLBACK_API_CRATES` has.
2. Bring `FALLBACK_API_CRATES` up to the engine's 18 names at the pin, or
   keep its six and say in its doc comment that it is a floor. With 18, a
   crate the engine later drops would turn the fallback on, so the floor
   is the safer choice. The note in `fetch.rs` must match.
3. **Tests** in `crates/engine-watch/src/tests.rs`: the `&[&str]` form,
   the struct form, and the form between them (2026-11-03: a list whose
   entries are made by a helper, `defaults("shuyi-core")`, or carry
   features). Put the nested feature list on the first crate. The
   three-crate sample of today's test is now under the floor: lengthen it.
4. Run `cargo xtask engine-pin --check`. By the audit's count the newest
   section has no row that now fails; if a later pin move added one, give
   that row its decision (`engine-pin` skill, *The review of gains*).
5. **The package check, `web)` case.** Take the script names from every
   `<script src="….js">` of `$out/$folder/index.html`, and add
   `index.html` and `$bin.wasm`. Fail if the page names none.
6. **Extra files.** First prove the gate on the web target: add a stray
   file to `export.beside` in `shuyi.ron`, export, see `SH3012`, take it
   out again (in CI on a throwaway commit: a release web export runs
   `wasm-opt`, which stalls on Nick's machine). Then compare for all
   targets with "nothing expected is missing" (`comm -23`), and say in the
   script's header that the disclosure gate refuses what shouldn't be
   there. If the gate lets the file through, keep the exact comparison and
   write that in the notes.
7. **`ci.yml`, job `export`:** after the export, run
   `bash scripts/check-release-package.sh web dist/export/web`. The audit
   didn't run this; if it fails for something only a release has, fix the
   script's expectation for a build without the art and voices.
8. Remove the comment that says a script the engine adds is named there.

The page check can't notice the engine dropping a script from both the
page and the package; say so in the header.

The 44 rows with only a `fixed:`, by engine PR: 974, 970, 969, 933, 918,
858, 854, 846, 817, 771, 710, 687, 672, 666, 645, 633, 587, 572, 563, 541,
524, 494, 482, 478, 476, 468, 463, 462, 448, 445, 441, 439, 438, 346, 344,
335, 326, 318, 307, 306, 298, 295, 291, 283.

## Acceptance criteria

- [ ] `api_dirs` on the pinned engine's `api.rs` gives 18 folders, each of
      which exists there (the command and its output in the PR).
- [ ] The three forms are tested, and a list cut down to one crate gives
      `None`, so the fallback's note shows.
- [ ] `cargo xtask engine-pin --check` passes.
- [ ] `scripts/check-release-package.sh` names no `.js` file.
- [ ] CI's `export` job runs the check and passes; with a script the page
      names taken out of the package, the check fails and names it.
- [ ] The PR shows the export refusing a stray file on the web target.
- [ ] The 44 PR numbers are in the PR body for 1432.
- [ ] The ticket changes no game system.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `api_dirs`' three forms and its fallback.
- By hand, shown in the PR: the missing script and the stray file.
- CI: the `export` job; one `release.yml` dry run, since the comparison
  changes for every target.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
