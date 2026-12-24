---
id: "1017"
title: "Scripting in core: a deterministic, sandboxed script runtime and script-backed skill effects"
type: feature
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: ["1011", "1013"]
nick_input: none
completed:
---

# 1017 — Scripting runtime and scripted skill effects

## Context

Nick asked for "a scripting DSL or something for easy modding support".
Data covers most mods: a new item, class or skill made from existing effect
kinds. A **new kind** of effect today needs Rust code: ADR-0021 made skill
effects a closed set of data variants, "no scripting, no per-skill code".
1011's ADR amends ADR-0021: a skill may name a script, and the script
returns data `core` already understands.

The hard rules: `core` stays pure and deterministic (ADR-0004, ADR-0019).
A script reads; it never changes battle state. It returns effects, and the
battle applies them through the same code paths as data effects, so rewind,
saves (a battle is its history, ADR-0039) and the bots keep working.

**The runtime is the engine's `shuyi-script`** (engine#2101, done and in
the pin; its `crates/script/README.md` and engine ADR-0093). It runs Rhai
with integers only, an operation limit and size limits, and no clock, luck,
files or network. Scripts compile once at load; errors name file and line;
a script reads a view the game hands it and returns plain values; a limit
or an error gives an error value, never a panic. Since engine 4322 (engine
ADR-0257, in the pin since 2026-12-24) the operation limit, 100,000 by
default, counts what a script's closures do too (`map`, `sort` and the
like), and a script has no `sleep`, `exit`, `take`, `parse_json`, value tags
or closure `name`. This ticket is the game's
half: its view types, `PassiveEffect::Script`, turning the values into
effects, and wiring it into the battle.

Three facts shape it:

- **A license exception.** Rhai always depends on `smartstring`
  (MPL-2.0), which is built but never linked: `shuyi-script` turns on the
  feature that replaces it. ADR-0013 and `deny.toml` refuse MPL-2.0 today,
  so the game may take it only with Nick's yes.
- **It needs `std`.** The Playdate builds `trpg-core` without it
  (ADR-0070), so scripting is a `trpg-core` feature the Playdate build
  leaves off.
- **Size.** It adds about 1.4 MB to a web build, and about the same to a
  Windows program (the engine's measurement). 1011's ADR says whether the
  web build leaves the feature off.

Amended 2026-12-22 (full audit): the license exception and the runtime's
finished facts.
Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)).

## Nick input

**Answer first:** ticket 0054, which asks whether the game may take the
one-crate license exception. If its answers don't cover that, ask Nick
(the `ask-nick` skill) before any code. Without his yes this ticket stops.
If he answers "no scripts", propose to him that 1017 and 1018 are dropped.

## Scope

**In:**
- Only after Nick's yes: `deny.toml` gains the two entries of the engine's
  `crates/script/README.md`, each with a comment saying why. They are the
  `smartstring` MPL-2.0 exception under `[licenses]` and the
  `RUSTSEC-2026-0249` ignore under `[advisories]`. ADR-0013 notes the
  one-crate exception (built, never linked). `about.toml` accepts the same
  license list, so check the release's `cargo about generate` command too.
- Add the engine's `shuyi-script` to the root `Cargo.toml`'s
  `[workspace.dependencies]` beside the other engine crates (same git URL
  and `rev`) and to `trpg-core` (or the crate 1011's ADR says), behind a
  feature that needs `std`. The Playdate build leaves it off; the web build
  follows 1011's ADR. Add the crate to `CRATES` in
  `crates/xtask/src/engine.rs`, so `engine-pin`, `engine-pin --check` and
  `cargo xtask engine`'s patch know it.
- A build without the feature reports a skill that names a script as a
  content error.
- The game's use of the runtime in `crates/core/src/script.rs`: the
  bundle's scripts compiled once at load, with the engine's limits
  unless 1011's ADR sets others (the engine gives no clock, no host
  randomness, no file or network access and integer maths only).
- What a script sees: a read-only view (the attacker and defender's
  stats, weapons, HP, positions, terrain, the turn number, nearby units).
  Exact fields: the ADR's list.
- What a script returns: existing `PassiveEffect` / `ActiveEffect` values
  or `CombatMods` additions (ADR-0021), nothing else.
- A new effect variant (for example `PassiveEffect::Script { script }`)
  that the battle evaluates where it gathers other passives.
- Loading `scripts/*.rhai` (or the ADR's extension) from the bundle, so
  mods can ship them; a script that fails to compile is a content error
  with file and line.
- A script that hits the operation limit or errors at run time gives no
  effect and a logged warning; it never panics or desyncs.

**Out (do not do):** the runtime itself (the engine's); scripted battle
events and objectives (1018); any
script in the shipped game's own content (scripts are for mods; the game's
skills stay data, per ADR-0021's reasoning about tests); the editor (1019).

## Implementation steps

1. Read ADR-0004, 0019, 0021, 1011's ADR, `crates/core/src/skill*` and
   where the battle gathers passives into `CombatMods`.
2. Check Nick's yes (*Nick input*), then add the license entries and the
   engine's module (Scope). Confirm that `cargo deny check`, the WASM build
   (`cargo build -p trpg-app --target wasm32-unknown-unknown`) and the
   Playdate build without the feature still pass.
3. Build the view type and the conversion from the script's return value
   into effects, with every failure turned into "no effect".
4. Wire the new variant into passive gathering. Forecast and resolution
   must still agree (ADR-0021 point 2): the script runs once per gathering,
   with the same inputs, so both see the same mods.
5. A test mod skill: "+10 hit when the defender stands in a forest", written
   as a script, compared against the same rule written as data.

## Acceptance criteria

- [ ] A scripted passive changes the forecast exactly as the equivalent
      data passive does (test with the real combat code).
- [ ] The same script on the same state always returns the same effects
      (property test).
- [ ] A script that loops forever stops at the limit and gives no effect
      (test).
- [ ] A script that fails to compile is reported as a content error with
      its file and line (test).
- [ ] Rewind and save/load of a battle that used a scripted skill give the
      same state as playing straight through (test).
- [ ] `deny.toml` has only the two entries Nick allowed, and ADR-0013 says
      so.
- [ ] The Playdate build has no `shuyi-script` in its dependency tree.
- [ ] The WASM build, `cargo deny check` and all gates in the `run-gates`
      skill pass.

## Tests required

- Unit: the view, the return conversion, limits.
- Property: determinism.
- Integration: the test mod's scripted skill in a battle, with rewind.

## Completion notes
