---
id: "1668"
title: "The game's settings are saved as one nested record, before the first public build"
type: infra
milestone: M7 Chapter 1 & game flow
model: sonnet-5 / gpt-6.1-terra
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1668 — The game's settings are saved as one nested record, before the first public build

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)), by reading the
code. This is prevention: no player can hit the problems below today.

`crates/ui/src/settings.rs` has 521 production and 495 test lines of code.
The saved form (ADR-0050) is a hand-written copy of the settings,
`SettingsFile`. Each of the game's 18 settings is written out in
`ShuyiSettings`, its `Default`, `SettingsFile`, `file()` and `from_ron`; the
last three are 165 lines that only copy. This costs:

- **Work.** A new setting touches all five places and usually gets its own
  round-trip test; eight near-identical ones exist.
- **Fields were lost.** The engine's `Settings::frame_cap` is neither
  written nor read, and no test noticed. It does no harm until a row sets it
  (1619). The same holds for the four fields the pin's move to d71b3ed3
  added: `motion`, `shake_strength`, `flashing` (0093) and `scale` (0886).
- **One bad value costs everything.** The enums are read as they are, so a
  value this build doesn't know (a look later renamed or removed) makes
  `ron::from_str` fail. The engine then loads every default (`load_settings`,
  `ctx.rs`), and the next change overwrites the file: language, volumes and
  all.

The reader also carries versions 1 to 4, and the `layout` key from before
ADR-0050. No build in use writes them, and there is no public build
(`docs/releasing.md`). Builds of the playtest page, the demo and the script
preview did write version 5.

## Nick input

None. The PR tells him what his own browser does: version 5 options load
unchanged; anything older goes back to the defaults once.

## Scope

**In:** `settings.rs`; `LAYOUT_KEY` and its readers; the tests that write
that key; `READ_VERSIONS`' other user (`save_files/import.rs`); a status note
on ADR-0050 with the new form and why the older readers went.

**Out (do not do):**
- The Options rows (1168, 1549).
- `keys_from_before_profiles`: only `LAYOUT_KEY` leaves its list.
- Any engine change, and any change to what a setting does or its default.
- A frame rate row (1619). Either order: if 1619 is done, its field is
  already in the file; if not, 1619 finds `frame_cap` saved.
- Pretty RON's line ends (1448). Either order.
- Import from the engine (1415). Either order; it deletes `SettingsFormat`.

## Implementation steps

Estimate: production goes from about 190 lines of copying to about 110, and
drops about 45 more when the version 5 reader goes; tests lose about 200.
Measure with `cargo xtask code-lines`.

1. **The new form, version 6.** Derive `Serialize` and `Deserialize` on
   `ShuyiSettings` with `#[serde(default)]`, and on `LogVoice`,
   `AutoAdvance`, `CloudShade` and `TownsOpen`, which have none yet.
   `SettingsFile` keeps `version`, the engine's fields and
   `game: ShuyiSettings`. Add `frame_cap`, `motion`, `shake_strength` (at
   most `MAX_SHAKE_STRENGTH`), `flashing` and `scale` to the engine's fields;
   `scale` is an `Option`, `None` until the player picks, so step 2's helper
   isn't used on it as it is. Every game
   setting is written out by name, `window_look` included, with no
   `Some(..)` left.
2. **Unknown values.** One helper, about 25 lines, used as
   `#[serde(deserialize_with = "known_or_default")]` on every enum field, the
   engine's `text_speed` and `theme` included, but **not** on `frame_cap`:
   `FrameCap::Fps(n)` holds a number, which a helper that reads names only
   would lose. It reads the variant's name,
   and gives `T::default()` when `T` has none of that name. In `ron` 0.12.3 a
   visitor's `visit_enum` can read the name with a seed that calls
   `deserialize_identifier`; `serde`'s `IntoDeserializer` for `&str` then
   makes the enum from it. The value is dropped silently: `from_ron` has no
   log. A value of the wrong kind (text for a flag) still refuses the record.
3. **Version 5.** Those builds wrote the engine's fields under the same names,
   so `SettingsFile` reads that half as it is (keep `voices` as an
   `Option<bool>` for this). Read the game's half with a small read-only
   `Version5` record: `map_zoom` is a number (`MapZoom::from_factor`);
   `intro`, `towns_on_arrival`, `log_voice`, `auto_advance` and
   `cloud_shade_on_units` are `Some(bool)`; the later enums are
   `Some(Name)`; a missing `window_look` is `WindowLook::starting(map_look)`.
   Say in its doc comment that it goes once those builds are gone.
   `WindowLook::starting` stays: the default rests on it too.
4. **Delete** the readers of versions 1 to 4 (`old_volume`, the three
   `*_volume` fields, `OLD_DEFAULT_VOLUME`, `MapZoom::from_step`), both files
   in `crates/ui/src/settings/`, and `LAYOUT_KEY` with
   `old_layout_key` in `screen.rs` (the engine's default is `None`) and its places
   in `profiles.rs`, `save_files.rs` and `save_files/import.rs`.
   `READ_VERSIONS` becomes `[5, 6]`. Then add the status note to ADR-0050,
   and correct `settings.rs`'s module and version doc comments.
5. **Tests that write `"layout"`** to start with a layout picked (`game.rs`,
   and `guides`, `key_bindings`, `key_caps`, `lessons`, `options`,
   `rebind_buttons`, `save`, `side_quests` and `world_map` in
   `crates/ui/tests/it/`) go through one helper that writes
   `Settings::default().with_layout(l).to_ron()` under `SETTINGS_KEY`.
   Tests **about** the old key lose that part (`screen.rs`, `profiles.rs`,
   `save_files/tests.rs`, `save_files/import/tests.rs`);
   `a_layout_saved_before_the_settings_is_still_found` goes whole. Tests that
   write an old version by hand move to version 6, or they would check only
   the defaults: `screen.rs`, `tests/it/profiles.rs`, `tests/it/voice.rs`.
6. **The round trips.** One table test replaces the per-setting ones. Keep the
   assertions about meaning, in tests of their own: speeds, the own-elements
   cycle and who it shows, the range styles' waves and reliefs, the arrows'
   shapes, `defaults_are_how_the_game_behaved_before`. The doc comment on
   `the_threat_arrows_default_to_arcs_and_round_trip` that speaks of ticket
   1109 belongs to the split test and goes with it.
7. **An older build and a newer record.** The web pages share one store until
   0774 is done, so a demo or preview page still on version 5 refuses a
   version 6 record written by the playtest page in the same browser, and
   starts on its defaults. In the PR, say so, and that running `demo.yml` and
   `story-kit.yml` afterwards ends it.

## Acceptance criteria

- [ ] `every_setting_round_trips`: every value of every game setting, and a
      changed value of every engine field (`frame_cap`, language and layout
      included), is the same after `to_ron` and `from_ron`.
- [ ] The same test fails when the engine adds a field: it compares the
      top-level field names in `format!("{:#?}", Settings::default())` with
      the list it covers.
- [ ] `an_unknown_value_costs_only_its_own_setting`: a version 6 record with
      an unknown `range_style` and an unknown `theme` keeps the language, the
      volumes and every other setting.
- [ ] `version_5_settings_load_unchanged`: a literal version 5 text, written
      by `main` before this change with every setting changed, gives the same
      settings; so does one with no `window_look` and `map_look: Glyphs`
      (glyph windows).
- [ ] Versions 4 and 7 are refused with a reason, and an import shows them as
      incompatible.
- [ ] `grep -rn "LAYOUT_KEY\|from_step\|old_volume\|before_1109" crates` finds
      nothing.
- [ ] Adding a made-up setting for a try needs one field and one default, and
      nothing else in `settings.rs` (say in the notes that you tried).
- [ ] The notes give `cargo xtask code-lines` before and after.
- [ ] The ticket changes no game system, so no GDD part.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the four above, in `settings.rs`; the versions in
  `save_files/import/tests.rs`.
- Integration: the existing options, profiles, voice and import tests. Only
  the version numbers and the old `layout` key change in them.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
