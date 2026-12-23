---
id: "0774"
title: "The Chapter 1 demo keeps its saves and settings in a store of its own"
type: feature
milestone: M6 Story & dialogue
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 0774 — The Chapter 1 demo keeps its saves and settings in a store of its own

## Context

The playtest page, the web demo (0914, 0915) and the writers' web preview (0767, 0771) are all served from `html-classic.itch.zone` (`docs/releasing.md`), and all three save under the storage name `tactical-rpg`: `.with_storage("tactical-rpg")` in `crates/app/src/app_info.rs`, used by `crates/app/src/main.rs` and `crates/story-preview/src/main.rs`. On the web that is one set of `localStorage` keys under `tactical-rpg/`, shared by every page in one browser. So Nick's playtest page (every chapter, debug tools) shows its saves and settings in the demo. The demo gets a store of its own.

**Do this before 0766 sends its first packet.** The new name resets each applicant's demo saves and settings once, the first time they open the demo after this ships. That costs nothing before the first packet, and is worth a line to the applicants after it.

**The name alone isn't enough on Windows.** There the saves are in `Documents\My Games\Visions of Shuyi` (`DESKTOP_FOLDER` in `main.rs`, ADR-0116), whatever the storage name is. The storage name says only which old `%APPDATA%` folder is moved there, on the first launch that finds no save in the new folder. So a Windows demo with a new name and the old folder would still share the full game's saves, and a demo opened first would leave a file there that stops the full game from ever moving its old saves in. The demo needs a desktop folder of its own too.

The full game's names never change (`shuyi.ron`: "Never change `storage`, or every player's saves are lost"). Moving a demo save into the full game goes by file (`docs/design/demo.md`, rule 5), so a separate store breaks nothing.

Amended 2026-12-22 ([full audit](../../docs/research/2026-12-22-full-audit.md)): this builds only the demo's half, which is the same whatever Nick answers in 0090, so it no longer waits. The preview's half is in 0090.

## Nick input

None. Tests verify it, and there is nothing to check after merge.

## Scope

**In:**
- A storage name and a desktop folder of its own for the `demo` edition (its web and Windows packages are both that edition).
- `docs/releasing.md`: the lines about the demo and the playtest page.
- An amendment to ADR-0119 (the demo edition) for a store chosen per edition, and one line in ADR-0116 for the demo's folder.

**Out (do not do):**
- The full game's storage name and folder, and the playtest page's own saves.
- The preview, both the `story-trial` edition and the hired writer's kit (`story-preview`): its storage name stays `APP.storage` until 0090 is answered.
- Moving or copying existing saves between stores.
- 0766's packets, 0775 (publishing both pages together: the store comes from the edition, not the workflow, so either order works) and 0931 (browsers that block a framed page's storage: either order).

## Implementation steps

Expected size: about 40 production lines.

1. Read ADR-0119 §4, ADR-0116, and `saves_stay_where_they_were` and `a_desktop_keeps_saves_in_my_games` in `crates/app/src/tests.rs`. Write the tests below first.
2. In `crates/app/src/main.rs`, add two pure functions: `fn storage_name(demo: bool) -> &'static str` (`APP.storage`, or a new name such as `tactical-rpg-demo`) and `fn desktop_folder(demo: bool) -> DesktopFolder` (today's folder, or one such as `MyGames("Visions of Shuyi Demo")`). Keep the comments that the full game's name and folder never change.
3. `config()` calls both with `trpg_content::bundle::is_demo()`. `main()` already evaluates `startup()`, which lays a packed build's files in the bundle, before `config()`. Confirm that order holds on the web, where the pack streams in (1298), and say in `config()`'s comment that it must run after `startup()`. If the edition can't be known there on the web, use a compile-time switch instead and say why in the Completion notes.
4. Check what else uses the storage name or the folder: the log's first line, crash reports, and the exports folder, which is inside the desktop folder. On Windows the demo's exported save then lands in the demo's folder: check that the text on screen names the real path.
5. `docs/releasing.md`: in *The playtest page* and *The demo's itch.io pages*, say that the demo keeps a store of its own, so the playtest page's saves never reach it, and that the script preview still uses the game's name (0090).
6. In the PR, say whether 0766's packets have gone out.

## Acceptance criteria

- [ ] `storage_name(false)` is `"tactical-rpg"` (equal to `APP.storage`), and `storage_name(true)` is another, non-empty name (unit test).
- [ ] `desktop_folder(false)` is today's folder, and `desktop_folder(true)` is another one (unit test).
- [ ] The existing tests of where the full game saves pass unchanged.
- [ ] A demo exported for the web and opened in a browser that holds the full game's `tactical-rpg/` keys shows none of its settings, and writes only under its own prefix (checked by hand or in the browser pane; say which in the Completion notes).
- [ ] `crates/story-preview/src/main.rs` still uses `APP.storage`.
- [ ] `docs/releasing.md`, ADR-0119 and ADR-0116 say what each store is.
- [ ] The ticket changes no game system (no GDD part).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit, `crates/app/src/tests.rs`: `storage_name` and `desktop_folder` for the full game and the demo (pure functions, no real bundle needed).

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations, follow-up tickets created, notes for Nick.)*
