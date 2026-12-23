---
id: "1011"
title: "ADR: how mods work — the mod folder, layering over the assets, merging data, ids, saves, scripting, the modder's tool"
type: research
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: ["0054"]
nick_input: none
completed:
---

# 1011 — ADR: how mods work

## Context

Nick said yes to modding and to dev tools for it, including "a scripting
DSL or something" ([`docs/design/replayability.md`](../../docs/design/replayability.md),
*Modding and dev tools*). What mods are allowed to change is 0054's answer.
This ticket makes the technical decisions once, in an ADR, so the
implementation tickets (1012–1024) don't each invent them.

Why this needs an ADR rather than code straight away: it touches rules that
other ADRs set.

- **All content is embedded** (ADR-0005). `trpg_content::bundle` reads only
  the tables of files `build.rs` embeds, or from the pack beside the program
  (ADR-0120), laid in **layers**, first one read first: the bought art
  (ADR-0040), the private content (ADR-0117), `assets/` or the pack, then
  the test files (ADR-0057). `content` does no file
  I/O; only `app` touches files (ADR-0004). The layering itself is Shuyi
  Engine's since the carve (1103).
- **The public data tables are stand-ins** (ADR-0117, ADR-0121): the real
  ones are in the private repository and embedded in the game. A modder who
  reads this repository doesn't see the game's own entries.
- **Skill effects are a closed set of data variants, "no scripting, no
  per-skill code"** (ADR-0021). Scripting changes that, so the new ADR
  amends ADR-0021.
- **The core is deterministic**; a battle is saved as its history and
  replayed (ADR-0019, ADR-0039). Mods and scripts must keep that, or
  rewind, suspend, replays and the bots break.
- **The bots are dev tooling, never in the game** (`CLAUDE.md`). A
  modder's balance report (1021) runs them in a separate tool, never in the
  game binary.
- **The engine's parts (ADR-0063, 1157).** Four pieces of modding are
  general engine work; three are done and in the game's pin, one is open
  (in [Shuyi Engine's tickets](https://github.com/ibasho-corp/shuyi-engine/tree/main/tickets)):
  - **engine#2207** (done): bundle layers of files handed in at run time, and the
    platform shell reading a folder on disk into one (engine ADR-0004 §1:
    a mod is one more layer). 1012 and 1014 use them.
  - **engine#2101** (done): the script runtime, the engine module
    `shuyi-script`. Engine ADR-0093 chose **Rhai**, integers only, with no
    clock, no luck, no files and an operation limit. It measured
    +1,373,820 bytes of `.wasm` and +1,389,056 of `.exe` on the engine's
    Hello, Grid example. It needs `std`, so scripts **don't run on the
    Playdate**. 1017 uses it.
  - **engine#1129** (done): the engine's tool contract (engine ADR-0005);
    the modder's tool (step 2.9) is built on it, so a modder's checks are
    the same as a game developer's.
  - **engine#2147** (open, waits for this ADR): the generic manifest, load
    order, problems, and the stamp of the enabled mods in saves and
    records. **This ADR settles what it builds** (steps 2.1, 2.2, 2.5 and
    2.7); 1014 then adopts it.

  This ADR decides the game's side of each and follows the engine's
  choices.
- **The script runtime's license is Nick's call (0054).** Rhai always
  brings in `smartstring`, a crate under MPL-2.0, which ADR-0013 and
  `deny.toml` refuse. The engine allows that one crate, by Nick's decision
  of 2026-11-08, because none of its code ends up in a build (engine
  ADR-0093, *The one license exception*). The game has no such exception.

Amended 2026-12-22 (full audit, [report](../../docs/research/2026-12-22-full-audit.md)): the finished engine
tickets are stated as facts, the license question follows 0054, and two
questions were added (how a modder sees the game's entries, what the tool
checks against).

## Nick input

None (technical). If 0054 is answered differently from what this ADR
assumes, follow 0054. If 0054's record doesn't answer the script runtime's
license, or whether the tools may print the game's own data entries, stop
and say so: both are Nick's.

## Scope

**In:** one ADR (the `write-adr` skill; the next free number: check the
index and open PRs), answering every
question in step 2; the ADR index row; updates to 1012–1024 where the ADR
picks differently from the defaults they state.

**Out (do not do):** any code beyond a throwaway spike (not committed);
the Workshop's details (1024); the mod policy (0054).

## Implementation steps

1. Read ADR-0004, 0005, 0013, 0019, 0020, 0021, 0030, 0038, 0039, 0040,
   0045, 0117, 0120, 0121, engine ADR-0093 and engine#2147,
   `crates/content/src/bundle.rs`, `crates/content/src/lib.rs`
   (`load_embedded`), `crates/core/src/save.rs` and 0054's answers.
2. Decide, and write in the ADR with the reasons and the options turned
   down:
   1. **The mod package.** A folder (and the same as a zip) holding a
      `mod.ron` manifest (id, name, version, author, the game version it
      was made for, mods it needs, mods it can't run with) and files laid
      out like `assets/`. Default: yes, exactly that.
   2. **Where mods live.** Default: a `mods/` folder beside the executable
      on native builds, plus the player's data folder; a `load_order.ron`
      in the player's settings names the enabled mods in order. The web
      build: per 0054 (default: not supported yet).
   3. **How `content` reads them without file I/O.** Default: `app` reads
      the enabled mods' folders once at startup (engine#2207's
      `read_folder`) and hands `content` a list of runtime layers (path →
      bytes, engine#2207), laid in front of the game's layers: the mods
      (the last enabled one first, so it wins), the bought art, the private
      content, `assets/` or the pack, the test files. The
      engine keeps the bytes for the program's life, so `bundle`'s
      `&'static` API stays. Changing the enabled mods takes effect at the
      next launch.
   4. **Replacing a file versus merging entries.** A mod's `.map`, `.dlg`,
      image or sound file replaces the file at the same path. A mod's
      `data/*.ron` table **adds and replaces entries by id** instead of
      replacing the whole table, and may list ids to remove. Default: yes;
      say which tables are keyed by what (1013 implements it). Mods merge
      over the one copy the game reads, never over the public stand-in
      under it.
   5. **Ids.** Default: plain ids; a clash between two mods is an error
      naming both mods, unless the later one marks the entry as an
      intentional override.
   6. **Validation.** The same `load_*` checks run on the merged result;
      every error names the mod and file it came from (`display_path` must
      show `mods/<id>/data/items.ron`).
   7. **Saves.** A `SaveFile` records the enabled mods' ids and versions.
      Loading a save whose mods are missing or changed warns first. Whether
      a modded save is kept apart: 0054.
   8. **Scripting.** Whether the game takes scripts at all follows 0054's
      answer on the runtime's license. If it does: the language and the
      runtime are the engine's (Rhai, engine ADR-0093; don't compare
      languages again), and this ADR amends ADR-0013 with the one-crate
      exception (1017 adds it to `deny.toml`). If it doesn't: mods are data
      and files only, and 1017 and 1018 are proposed to Nick for dropping.
      Say whether the web build leaves scripting out: mods aren't on the
      web by default (step 2.2) and it would add about 1.4 MB. Say
      **where** scripts may run in this
      game: inside `core` as pure functions over a read-only view of the
      battle that return data `core` already understands (effects,
      events, a win or a loss), never touching state directly. Say what
      this amends in ADR-0021.
   9. **The modder's tool.** Default: a separate binary, `vos-modkit`, in a
      new `crates/modkit` crate, shipped beside the game: `check`, `new`,
      later `playtest` (with `trpg-bots`; it's never linked into the game).
   10. **What tools never do**: export, copy or re-save bought art
       (ADR-0040, 0054).
   11. **How a modder sees what they change.** 1013 replaces an entry by
       id, so a modder must start from the game's own entry, which only the
       game holds. Compare: `vos-modkit show <table> <id>` prints one entry
       of the game's tables as RON ready to paste in a mod; a mod's entry
       may name only the fields it changes; a published reference of ids.
       Within what 0054 allows; never bought art, never scripts.
   12. **What the shipped tool checks against.** The real game, not the
       public stand-ins: else `check` refuses a mod that names a real
       character and passes one that breaks the real game. Default: the
       shipped `vos-modkit` reads the pack beside it (ADR-0120), as the
       game does (1016).
3. Do a short spike to prove the riskiest default this game decides
   (where scripts run in `core`; the engine's tickets proved the runtime
   and the layers), and record what it showed. Don't commit the spike.
   Skip it if 0054 refused scripts.
4. Write the ADR, add the index row, set ADR-0021's and ADR-0013's status
   lines to "amended by ADR-NNNN" if scripting is accepted.
5. Re-read 1012–1024 and change any step the ADR contradicts.

## Acceptance criteria

- [ ] The ADR answers every point in step 2, with options turned down and
      why.
- [ ] The scripting choice follows 0054's answer; if allowed, the ADR amends
      ADR-0013 with the one-crate exception, and states Rhai, its two
      measured sizes and "not on the Playdate" from engine ADR-0093.
- [ ] The ADR says enough for engine#2147 to be built from it: the
      manifest's fields, the folders, the order, the problems and the stamp.
- [ ] The ADR index lists it; ADR-0021's and ADR-0013's status lines are
      updated if needed.
- [ ] 1012–1024 agree with the ADR; `cargo xtask ticket-lint` passes.

## Tests required

None (docs only).

## Completion notes
