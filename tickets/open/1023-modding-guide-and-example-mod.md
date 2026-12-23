---
id: "1023"
title: "Modding guide and an example mod, checked in CI"
type: infra
milestone: Post–Chapter 1
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["1016"]
nick_input: none
completed:
---

# 1023 — Modding guide and example mod

## Context

The modding tickets (1012–1022) build the machinery; modders need one place
that tells them how to use it, written for someone who has never seen the
repository, and a small working mod to copy. The format references already
exist per folder (`assets/maps/README.md`, `assets/battles/README.md`,
`assets/chapters/README.md`, `assets/dialogue/README.md`, and others); the
guide links them rather than copying them.

The game's real content is private
([ADR-0117](../../docs/adr/0117-the-games-content-from-the-private-repository-in-every-build-that-has-it.md)),
and the tables in the public `assets/data/` are stand-ins with fewer
entries
([ADR-0121](../../docs/adr/0121-the-public-files-after-the-contents-move-stand-ins-and-the-test-chapter.md)).
So a modder can't learn what the game ships from the repository, and the
guide must not send them there: 1011's ADR says how they see an entry they
want to change.

Amended 2026-12-22 (full audit, [report](../../docs/research/2026-12-22-full-audit.md)): the
guide and the CI check take the private content into account, and this
ticket holds the modding tickets' playtest list.

## Nick input

None. What only playing can judge is in the list below; nobody is asked to
check it when this ticket merges.

### For the next playtest after 1064

The modding tickets all land after the Act 1 playtest (0054 waits for
1064), so their hands-on questions are kept here, in one list. Copy it into
the Completion notes, and into the next playtest's ticket when there is one:

- With the example mod installed, is the Mods screen clear (1015)?
- Does painting a map in the editor feel like the battle map (1019)?
- Is building a small battle in the editor manageable (1020)?
- Does a mod's campaign, started from the title, play through (1022)?

## Scope

**In:**
- `docs/modding/README.md`: what a mod is; installing one; `vos-modkit new`
  and `check`; the manifest; replacing files versus adding entries by id
  (1013); a worked example for each common change (a new item, a stronger
  class, a new map and battle), each starting from 1011's chosen way to see
  the game's own entry; what the rules forbid (0054's policy and
  `LICENSE` section 4, quoted, not paraphrased); never ship copies of the
  game's art.
- Sections for scripting (1017, 1018), the map editor (1019, 1020, 1085),
  `playtest` (1021) and campaigns (1022), each written when its ticket is
  done; a ticket that lands after this one adds its own section (add that
  line to each of those tickets' acceptance criteria when you finish this
  one, if they're still open).
- `examples/mods/example_mod/`: a mod that adds one item, changes one
  class's growth and adds one small battle, with a README. It names only ids
  that are in both the private content and the public stand-ins.
- CI: a step that runs `vos-modkit check examples/mods/example_mod` so the
  example never rots, in a job that checks out the private content. On a
  fork, which has no key, it checks against the stand-ins.

**Out (do not do):** a website or wiki; translating the guide; video
tutorials; copying the game's real entries into the guide beyond what 0054
and 1011's ADR allow.

## Implementation steps

1. Read 1011's ADR, 0054's answers, `LICENSE` section 4 and every
   `assets/*/README.md`.
2. Write the guide and the example mod; run `vos-modkit check` on it.
3. Add the CI step to a job of `ci.yml` that already runs
   `./.github/actions/private-assets` with `content: "true"` (not a new
   workflow).

## Acceptance criteria

- [ ] `vos-modkit check examples/mods/example_mod` exits 0 locally and in
      CI, with the private content laid over `assets/` and on the public
      stand-ins alone.
- [ ] Each worked example in the guide starts by showing the entry with
      1011's chosen way, never by opening a file of the public `assets/data/`.
- [ ] The playtest list above is in the Completion notes.
- [ ] The guide links every format README it relies on, and quotes
      `LICENSE` section 4.
- [ ] The still-open modding tickets each have a criterion to add their
      section to the guide.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Integration: the CI check of the example mod.

## Completion notes
