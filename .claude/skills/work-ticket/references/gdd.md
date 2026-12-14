# Update the game design document

Read from `work-ticket` §3 when a ticket adds, removes or reshapes a
game system (AGENTS.md rule 11, ADR-0142).

**What counts:** a new mechanic, mode or rule set, one removed or
replaced, a rule changing shape, a new screen family or a big change to
one, a decision in `docs/design/` or `story/design/` that changes a
system, a change to the story's outline, beats or cast, a change of
direction (platforms, the look, voices, languages). The test: would the
GDD's text now be wrong about how the game works, not just out of date by
a number? Tuning a number, a fix, a refactor, engine or tooling work,
wording, one screen's layout or a color, and content inside a system (a
map, a battle, a script) leave it alone.

**Which parts:** edit every part that describes it in
`assets-private/gdd/parts/`. Its `README.md` maps systems to parts and
gives the style; `grep -l <design file> assets-private/gdd/parts/*.md`
finds every part written from a file.

**Check it builds:** `python assets-private/gdd/build.py` (python-docx
and Pillow, `PYTHONUTF8=1` on Windows).

**Land it** like any private change (`content-change`: the private pull
request and this PR's pin file).

**Without access** to the private repository: a `Harness problems:` line
in the PR body (AGENTS.md rule 12), and a ticket for the GDD update
(`write-ticket`): that ticket is the GDD work itself, not a harness fix.

The ticket's Completion notes carry one line on it (`work-ticket` §5):
`GDD: Part N, <section> updated` (and the private pull request), or
`GDD: no system change`.
