# Engine boundary: what is engine, what is game

Audit of 2026-10-14 (ticket 1101, at `a852d164`) for
[ADR-0063](../adr/0063-an-engine-and-a-game-one-boundary-now-two-repositories-later.md).
Each module is one of:

- **E**: engine. Any 2D game would want it unchanged.
- **K**: tactics kit. Another grid or turn-based game would want it.
- **G**: game. Visions of Shuyi's rules, data, screens or story.
- **M**: mixed. The note says where to cut.

Keep this file current as modules move: the ticket that moves a module
changes its row. A row still E, K or M on the game's side names the
ticket that moves it ("moves with NNNN") or says why it stays. Brought
up to date by 1233 (2026-11-28), from the boundary audit of 2026-11-03.

## Summary

Production lines on 2026-11-28 (`cargo xtask code-lines --base
4b825dc642cb6eb9a060e54bf8d69288fbee4904`, the whole working tree: no
tests, blank or comment lines), the game at `7e860d28` and the engine at
its pin `230080db`. The carve (1102–1118, 1154) is done: the engine's
code is its own repository, so the game's crates below are what is left.

| Game crate | Lines | Notes |
| ---------- | ----- | ----- |
| `ui` | 35,303 | The screens, the battle, the map skins' unit painters; the rest re-exports the engine's. |
| `content` | 14,423 | The game's data and its checks over `shuyi_assets`' formats. |
| `core` | 12,478 | The rules; `BattleState` implements `TurnRules`. |
| `tools` | 10,545 | The game's tool program (`cargo shuyi`, ADR-0129). |
| `xtask` | 2,912 | The repository's process tool. |
| `bots` | 2,761 | The personas over `shuyi_core::bots`. |
| `playdate` | 2,235 | The Playdate front end (ADR-0070). |
| `engine-watch` | 1,373 | The watcher on the engine's `main` (ADR-0096). |
| `writer`, `story-preview`, `app` | 156, 108, 147 | |
| **Total** | **82,441** | |

| Engine crate | Lines | | Engine crate | Lines |
| ------------ | ----- | - | ------------ | ----- |
| `cli` | 40,688 | | `playdate` | 3,080 |
| `ui` | 26,965 | | `sound` | 2,230 |
| `xtask` | 21,264 | | `sound-out` | 830 |
| `assets` | 20,212 | | `alloc-count` | 528 |
| `app` | 8,861 | | `net` | 498 |
| `platform` | 6,672 | | `script` | 377 |
| `core` | 5,613 | | `embed`, `embed-macros`, `shuyi` | 300, 101, 28 |

The engine's crates total 138,247; its examples, tutorial, templates and
evals add 14,101.

## The couplings that block a second game

These are the things ADR-0063 §6 makes generic before moving anything.

1. **`Action` is a closed enum.** It lives at `content/src/keymap.rs:338-479`,
   along with `ALL`, `name`, `is_repeatable`, `is_required` and
   `is_rebindable`. It runs through `Keymap`, `InputState`, `FrameInput`,
   `PlayerKeys` (`ui/src/input/bindings.rs:43,113`), `HelpKeys`, tips and the
   rebinding screen's `ROWS` (`ui/src/screens/key_bindings.rs:56-77`). `Layout`
   is a closed 2-variant enum (`keymap.rs:518-548`).
   **Fix:** an `ActionSet` trait, plus engine-owned `UiAction`s for widgets.
   Layouts become named data. **Done:** 1106 made input generic over
   `ActionSet`; 1107 moved it to `shuyi_assets::keymap` and `shuyi_ui::input`.
2. **`Ctx` is wired to the game** (`ui/src/screen.rs:224-327`). It holds
   `Content`, `campaign_mode`, `mode_switch`, `map_skin` and `lead`.
   `Ctx::embedded` calls `trpg_content::load_embedded` (`:448`).
   **Fix:** `Ctx<G>`, which holds the engine services and a `game: G`.
   **Done (1109):** `shuyi_ui::Ctx<G: GameData>`; the game's part is
   `trpg_ui::screen::Shuyi` and `Ctx` its alias (ADR-0080).
3. **`Game` builds this game's screens** (`ui/src/game.rs`). `start()` builds
   `TitleScreen` (`:103-118`) and `start_on_scene` opens a dialogue
   (`:128-170`). `Game` itself opens the layout picker (`:257,:304`) and the
   debug menu (`:297-307`).
   **Fix:** the game hands `Game` its root screen and its hooks.
   **Done (1109):** `shuyi_ui::Game<G>` with `GameHooks` (`first_key`,
   `debug`); `trpg_ui::game::{start, start_on_scene}` build them.
4. **The console size is fixed:** 100×32 cells of 8×16 pixels
   (`ui/src/console.rs:4-10`). Fifteen files in `ui`, `app` and `xtask` use
   these numbers, along with `pixel_bounds` (`glyph_buffer.rs:477`) and
   `Backdrop::clip_px`.
   **Fix:** a `ConsoleSpec` that the game passes at start-up.
   **Done:** 1030 added `ConsoleSpec` in place; 1108 moved it to
   `shuyi_ui::frame::console` with no sizes of its own (only
   `ConsoleSpec::text`, 8 × 16-pixel cells). The game's two sizes are
   `ConsoleSpec::PC` and `ConsoleSpec::PLAYDATE` through its
   `trpg_ui::console::ConsoleSizes` trait.
5. **The frame imports content types.** `ImageId` and `Light` come in at
   `glyph_buffer.rs:24`, and there is `Paint::Shaded(Light)` (`:172`).
   `UiColor` is a closed list that includes tactics colors
   (`color.rs:119-144`), and content requires it (`palette.rs:65-90`,
   `REQUIRED_COLORS`).
   **Fix:** named palette colors, with the required set given by the game.
   **Partly done in 1104:** `ImageId`, `Light` and `PaletteDef` are
   `shuyi_assets` types (the frame still imports them through
   `trpg_content`), and the palette takes its required names from the game.
   **Done in 1108:** the frame imports them from `shuyi_assets`. The
   engine's `Palette` is built for a game's `ColorSet` (`UiColor` here) and
   adds six `EngineColor`s for the engine's widgets (`text`, `text_dim`,
   `panel`, `border`, `highlight`, `warning`); the game's set says which of
   its names each one is (`panel_bg`, `panel_border`, `text_highlight`,
   `hp_low`), so its palette files keep their names.
6. **The map scene carries battle units.** See `UnitView`
   (`ui/src/map_view/scene.rs:131-168`). `RangeKind` is Danger, Move, Attack
   or Heal. Skins take `trpg_core::Pos` and the whole `Ctx`. Generic code
   reaches into `screens::battle` for walk speeds (`map_view/skin.rs:11`,
   `sprite.rs:34`), unit colors (`glyph/units.rs:13`, `sprite/units.rs:27`)
   and `MAP_VIEW` (`tips.rs:13`).
   **Fix:** the kit's scene is generic over the game's piece view.
   **Done (1115, ADR-0088):** `shuyi_ui::grid::MapScene<U: MapUnit>`;
   ranges are `RangeLayer`s by name (the game's `RangeKind` names them by
   its colours); `GridSkin` paints the ground, ranges, path, cursor and
   threat with `Looks` (palette, `Terrains`, lights) and calls the game's
   `UnitPainter`; walk speeds, map colours and the cursor's foot are skin
   settings. The game's `MapSkin`s are façades over the kit's skins.
   **Since 1167 (ADR-0094, engine 2313):** `MapSkin` is a struct holding a
   kit skin and which of the game's unit painters goes with it, built each
   frame; the game's ranges are the kit's `RangeName`s (`map_view::range`).
   `tips.rs` still reads `MAP_VIEW` (the battle screen's layout, the
   game's).
7. **There is no simulation trait in `core`.** `Command` (`battle.rs:673`,
   enum), `Event` (45 variants), `CommandError` (52) and `BattleState` are
   named directly by `history.rs:30-39`, `legal.rs:61`, `ai.rs:119`,
   `save.rs:26`, the bots and the cinematic combat shot.
   **Fix:** a `TurnRules` trait that `BattleState` implements.
   History, replay, the bots and lockstep networking are then written
   against the trait.
   **Done (1114):** `shuyi_core::TurnRules` (check, apply, legal commands,
   outcome), implemented by `BattleState` with its own methods. History,
   replay and rewind are `shuyi_core::history::History` over it.
   **Done (1116):** the bots: `shuyi_core::bots` (`Bot`, `play`, a
   seeded `RandomBot`) over `TurnRules` plus `Sides` (whose move, which
   turn), which `BattleState` implements with its phase and turn.
8. **Pathfinding is not generic.** `reachable`, `path_cost`, `threat_area` and
   `danger_zone` take the game's map, tables and units
   (`core/src/movement.rs:334-515`). There is a second Dijkstra in
   `ai.rs:755`, and `movement` and `ai` import each other.
   **Fix:** the kit's Dijkstra over a cost closure, which keeps the
   `(cost, y, x)` tie-break. The game calls it.
   **Done (1114):** `shuyi_core::path` (`reachable`, `Reach::path_to`,
   `flow_field`) is the one Dijkstra; `movement.rs` and the AI's flow
   field call it with their cost closures.
9. **The bundle is global and fixed at compile time**
   (`content/src/bundle.rs:20-92`). The folders are written into
   `include_dir!` and a static `LAYERS`. Two cargo features and `build.rs`
   are tied to them. There is no runtime (disk or mod) layer.
   **Fix:** `Bundle::new(&[Layer])`. The game registers its layers once.
   Runtime layers are for mods (1011) and hot reload (engine ADR-0004).
   **Done in 1103** but for runtime layers: `shuyi_assets::Bundle::new(Vec<Layer>)`,
   installed once from `trpg_content::layers()`. Since 0123 every build
   reads the tables `build.rs` writes; `include_dir` is gone (the
   `bundle.rs` row).
10. **The `Harness` is wired to the flow, the battle and the test chapter**
    (`ui/src/harness.rs:20-28,542`). Its driver core is generic: about 750
    lines of key, pad and wait scripts, the audio and music simulation, and
    snapshots.
    **Done in 1111:** `shuyi_ui::harness::Harness<G>` drives any game; the
    game's `Harness` wraps it with its start-up and lookups.

## `core` (trpg-core)

| Module | Side | Note |
| ------ | ---- | ---- |
| `rng.rs` | E → moved | Moved to `shuyi_core::rng` (1114): own PCG32 `SimRng`, `RandomSource`, `ScriptedRng`. `trpg_core::rng` names it; the file is gone. |
| `geom.rs` | E → moved | Moved to `shuyi_core::grid` (1114) with `TileSet`: `Pos`, `Dir` (4-way), `Grid<T>`. `trpg_core::geom` names it; the file is gone. |
| `terrain.rs` | K | `TerrainId` is `shuyi_core::TerrainId` (1115), re-exported. Move costs per movement type are K in shape but typed over the game's movement types and tables, so they stay: the kit's path takes them as a cost closure (1114), and no ticket moves more. The `defense`/`avoid`/`heal_percent` fields are G. |
| `movement.rs` | G on K | Done (1114): `TileSet` moved to the kit's grid, and `reachable` is the kit's Dijkstra (`shuyi_core::path`) with this game's cost closure; its `Reach` adds where a unit may stop. `path_cost`, attack tiles, threat and the danger zone are this game's rules of units and weapons over it. |
| `map.rs` | M | `BattleMap` is a `shuyi_core::Grid` of the game's tiles (1114), so its K part is the kit's already; what stays is the game's tile (terrain, `TileFeature::{Shop,Chest}`). No ticket moves more. |
| `history.rs` | M → cut | Done (1114): replay, `state_at` and rewind are `shuyi_core::history::History` over `TurnRules`. `BattleHistory` adds the rewind charges (G) and keeps the save's format. |
| `save.rs` | M → cut | Done (1114): the version header and the refuse-don't-migrate rule are `shuyi_core::save` (`SaveHeader<F: SaveFormat>`). `SaveFile` payload is G. |
| `battle.rs` | M, stays | About 450 lines of turn skeleton (phases, turns, objectives, the validate→plan→execute pattern) are K in shape. The skeleton calls game rules inline, so it stays in the game and implements `TurnRules` (1114). The rest (2,800) is G. |
| `battle/triggers.rs` | M | Areas, `Who`, `TurnStart`, enters-area, talk and fired-once are K in shape (about 250 lines), written over the game's units and battle state, so they stay until a second game wants them; no ticket moves them. The others are G. |
| `lead.rs` | M → cut | 1105: `split_tokens` and `Part` (`{token}` text) are `shuyi_core::text`, and `CharacterId` (`unit.rs`) is `shuyi_core::CharacterId`, the dialogue's speaker id too; both re-exported. The lead (`LEAD_ID`, pronouns, gendered portraits, its tokens) is G. |
| `ai.rs`, `legal.rs`, `campaign.rs`, `prep.rs`, `unit.rs`, `class.rs`, `stats.rs`, `combat.rs`, `item.rs`, `weapon.rs`, `magic.rs`, `spell.rs`, `skill.rs`, `art.rs`, `progression*`, `shop.rs`, `support.rs`, `battle/{arts,skills,supports}.rs` | G | This game's rules. `legal.rs` is `BattleState`'s `TurnRules::legal_commands` (1114); the AI's flow field calls the kit's `flow_field`. |

## `content` (trpg-content)

Modules that do not import `trpg_core` at all are the first set to move:
`audio`, `bundle`, `credits`, `dialogue/line_id`, `error`, `font`, `image`,
`keymap`, `lang`, `lighting`, `palette`, `portrait`, `ron_loader`, `tip`,
`title`. `bundle`, `error` and `ron_loader` moved in 1103; `audio`,
`credits`, `font`, `image`, `lighting` and `palette`'s generic part
(with `ink`) in 1104; `lang`, `names`, the dialogue format, `voice` and
`tip`'s generic parts in 1105; `keymap`'s file format in 1107.

| Module | Side | Note |
| ------ | ---- | ---- |
| `bundle.rs`, `build.rs` | E → moved | 1103: the layer logic is `shuyi_assets::bundle` (`Bundle`, `Layer`, `install`). One code path on every target since 0123: `build.rs` writes each layer's table into `OUT_DIR` (with `shuyi_embed::table_source`, engine#2215, done 2026-11-22) and `bundle.rs` includes them (`layers()`, and the old free functions over the installed bundle); no `include_dir`. The folders, the two features and which files each target leaves out stay the game's. The one-bit pictures `build.rs` converts for the Playdate move with 1221 (the engine's bake). |
| `error.rs`, `ron_loader.rs` | E → moved | 1103: `shuyi_assets::{error, ron}` (`ContentError`, `parse_ron<T>`, `load_ron` over a `Bundle`). Both files are re-exports now; `ron_loader.rs` only `parse_ron` (its unused `load_ron` went in 1230). |
| `font.rs`, `image.rs`, `lighting.rs`, `audio.rs`, `credits.rs` | E → moved | 1104: `shuyi_assets::{font, image, lighting, audio, credits}`. The parsers take what names the game's files as arguments: the bundle (`ImageTable::load`), the required glyphs and atlas image's name, the default light, the audio `Files` (with the sound folder's shown names and the music folder), the credits' `Places` (audio manifest and private folder). Each content module keeps its paths, `load()` and a wrapper with its old arguments, and re-exports the rest. `credits.rs`' bought-art check (ADR-0051) moved with it. |
| `lang.rs`, `names.rs` | E → moved | 1105: `shuyi_assets::{lang, names}`: text by key, packs, stale, missing and orphaned text, the English the packs translate (`SourceText`, which the game builds) and the lookups by key. A pack is checked by the game's `PackRules` (its data text's rules, tokens, `DialogueLimits`, line variants). Content keeps `LANG_DIR`, `TEST`, `english_ui()`, `load()`, the wrappers with the old arguments and a `Lang` that derefs to the engine's and adds the game's lookups. `names.rs` keeps `NAMES_PATH` and `load()`. |
| `dialogue/parse.rs`, `dialogue/line_id.rs` | E → moved | 1105: `shuyi_assets::dialogue` (the parser, line ids, captions' keys). A game adds directives with the `Directive` trait (`Step::Directive`). Both files are gone; `dialogue.rs` re-exports the names. |
| `portrait.rs` | E → moved | 1222: a sidecar is the engine's picture set (`shuyi_assets::picture_set`, engine#2246): reading, the id, the required names, each image and its size, the order, and whether a name is one of an id's pictures (`name_problem`). `Portrait` and `Expression` are `PictureSet` and `NamedPicture`. The game keeps its rules (`EXPRESSIONS`, the 256 px `FRAME_PX`), `load_all` and the one `expression_problem` the dialogue and cinematic checks share, worded for portraits. |
| `tileset/look.rs` | E → moved | 1219: a look (tiles, corner and tile layers, `mix`, props) and how a file writes it (`TerrainTilesDef`, `LookDef`, `LayerDef`, `PropAt`), with its checks (`problems` against the game's `TileRules`, `resolve` against its terrains), are `shuyi_assets::tileset` (engine#2243). The file is gone. |
| `title.rs` | G | The title screen's logo, backdrops and Game Over art: this game's files, read for their size. |
| `palette.rs`, `ink.rs` | M → cut | 1104: `PaletteDef`, hex, `theme_problems` (a theme has the default's names) and the Playdate's `Ink`s are `shuyi_assets::{palette, ink}`; `PaletteDef::from_source` takes the required names. `Theme`, `REQUIRED_COLORS`, `load_themes` and the palette files' paths stay (G). `ink.rs` is gone. |
| `keymap.rs` | M → cut | 1107: the file format (keys, chords, buttons, named layouts, repeat, sticks, validation; `KeymapDef<A>`) and `ActionSet`/`UiAction` are `shuyi_assets::keymap`, re-exported here (`keymap::format` is the engine's module). `Action`, `KeyGroup`, `RIGHT_HANDED`/`LEFT_HANDED`, `load_keymap` and the game's `keymap.ron` stay, with the tests of this game's keys. The format's tests run on the engine's sample actions (`keymap::sample`). |
| `lang/lines.rs`, `lang/data.rs` | M → cut | 1105: per-line translation is `shuyi_assets::lang`, with `LineText::Variants` (by variant name) for the old `ByGender`; the game names its variants `m` and `f` (`lang::RULES`). `data.rs` keeps the keys of classes, items, tips, lessons, chapters and battle notes (`from_tables`, `Tables`), the tip and lesson limits, and the lookups (`class_name`…), all G. `lines.rs` is gone. |
| `dialogue.rs`, `dialogue/check.rs`, `dialogue/presence.rs` | M → cut | 1105: scenes, steps, choices, music lines, `@if` (`Present`, `Scene::resolved`) and the on-screen checks are `shuyi_assets::dialogue`, checked against a game's `SceneRules` (limits as `DialogueLimits`, its `Tokens`, cast, expressions, music). Content keeps `@place` and `@opening` (`Stage`, `PlaceLine`, `check_places`, where an opening goes), the lead's rules and tokens (`LeadTokens`), the box sizes, `Cast`/`check_presence`, `load_scripts()` and aliases (`Step = Step<Stage>`…), all G. `check.rs` is gone; `load()` went in 1230 (callers use `load_scripts`), and `parse_dlg` stays, with the game's ASCII check (engine#2289, 1408). |
| `voice.rs`, `tip.rs` | M → cut | 1105: the clip manifest, cast and staleness are `shuyi_assets::voice` over a game's `ClipVariant`; the tip schema and `{Action}` placeholders are `shuyi_assets::tip` over a game's trigger type. Content keeps `Variant` (M/F) and what a line says of the lead (`spoken_text`), the voice folders, `TipTrigger`, the tip box, the guide and `load()`. |
| `map.rs` | M → cut | Done (1116): the `.map` format (reader, printer, legend, look and light) is `shuyi_assets::grid_map`, with a `MapFeature` hook. Shop and Chest features, the tile looks, the size limit and the terrain lookup stay here. |
| `tileset.rs` | M → cut | 1115: what a sprite skin paints the ground from is `shuyi_assets::tileset` (`TerrainTiles`, `Look`, corner and tile layers, `mix`) and `ImageRect`/`Picture` are `shuyi_assets::image`, re-exported. 1219: the ground's format is the engine's: the file's `terrain`, `layers`, `props` and `looks` are read as a `TerrainTilesDef`, checked with `problems(&TILE_RULES)` (the maps' looks, `SIDE_PX`) and resolved with `resolve`. What stays is the file's coupling (its id, terrain needing `image` and `tile_px`, layers, props and looks needing `terrain`), units, walk sheets and unit pictures keyed by class or character, the moving cells (`tileset/frames.rs`) and a look's trees (`tileset/trees.rs`), all G. |
| `terrain.rs` | K → moved | Its generic `line_of` helper moved to `shuyi_assets::error` (1103); `terrain.rs` re-exports it for the 11 modules that use it. |
| `cinematic.rs` | M → cut | 1113: the file's frame (id, length from a music cue or seconds, shots at ms, their order, unknown fields refused) is `shuyi_assets::cinematic`, generic over the game's shots and the `actions` lists they share, which the game checks with a `ShotCheck`. The shot kinds and their checks stay here: `MapPan` (its picture and pan are the engine's since 1154), `Logo`, `Talk`, `Characters` and `Combat` (G). |
| `lib.rs` | G | The load graph; the `Content` struct is written by the table list in `tables.rs` (1236). Its "run every loader, collect every error" pattern: the check-if-loaded part is done (1236: `checked` and `ok_unless`); the per-table error idioms move with 1223 (the engine's error helpers); a content graph in the engine waits on Nick's yes. |
| `cinematic/{action,combat}.rs`, `battler.rs`, `chapter.rs`, `battle.rs`, `character.rs`, `class.rs`, `item.rs`, `spell.rs`, `skill*`, `art.rs`, `support.rs`, `ai.rs`, `trigger.rs` | G | The game's data. Their raw types use `trpg-core`'s enums, which derive serde (`enums.rs`'s mirrors went in 1230). |

## `ui` (trpg-ui)

| Module | Side | Note |
| ------ | ---- | ---- |
| `glyph_buffer*`, `snapshot.rs`, `console.rs`, `onebit*`, `float.rs` | E → moved | 1108: `shuyi_ui::frame::{glyph_buffer, snapshot, console, cinema, onebit}` and `shuyi_ui::float`, with their tests on the engine's own palette. The game's files re-export them under their old names (`float.rs` is gone: the crate's prelude names `Float` and `Round`); `console.rs` keeps the game's sizes (`ConsoleSizes`), `snapshot.rs` and `onebit.rs` the tests on this game's palette and font. `cinema.rs` had no user and went in 1230: import `shuyi_ui::frame::cinema`. |
| `portrait.rs` | M → cut | 1108: fitting a picture to an area of cells at a whole scale (`fit_whole_scale`, `dim_opacity`, `draw_fitted`) is `shuyi_ui::frame::portrait`. The 32 × 16-cell frame and drawing a `Portrait`'s expression stay the game's. |
| `storage.rs`, `audio.rs`, `profiles.rs` | E → moved | 1109: `shuyi_ui::{storage, audio, profiles}`; `AudioRequest` and `AudioQueue` take the game's voice variant, `profiles::load` the keys a game kept before profiles. 1112: the menu sounds by meaning (`MenuSound`) and which cues they are (`AudioConfig`, from `GameData::audio_config`, held by the queue) are the engine's; the game gives its cue ids (`audio::AUDIO`) and keeps its keys from before profiles. |
| `widgets/` | E → moved | 1112: the menu (with its view and glyph skin) and word wrap are `shuyi_ui::widgets`, re-exported. `help.rs` is the game's alias of `HelpKeys` (1107). 1164: typing a name (`name_entry`) is `shuyi_ui::widgets::name_entry`, re-exported with the game's one-bit skin. |
| `input/` (`keymap`, `state`, `frame`, `bindings`, `pad`, `fixed`, `help_keys`) | E → moved | 1107: `shuyi_ui::input`, with their tests on the sample actions. The folder is gone; `input.rs` (below) re-exports the submodules under their old names. |
| `debug/sprite_test.rs`, `screens/mod.rs` | E | 1112: `center_x`, `print_centered` and the Debug key's hint (`debug::hint`, `debug::glyph::paint_hint`) are the engine's. The sprite test draws the engine's test card (`shuyi_ui::frame::raster::test_card`, committed as `assets-test/images/test_card.png`): it moves with 1212 (the engine's sprite-test screen, engine#3202). |
| `input.rs` | G | 1107: what's left is the game's: the aliases with `Action`, `KEY_ROWS`, the text keys and `text_keys_help`. The fixed Esc→Cancel is `Action`'s `fixed_keys` and the split keys are `screens/battle/split_keys.rs` (1106). |
| `screen.rs` | M → cut | 1109: `Screen`, `Transition`, `FrameInput`, `ScreenStack` (`shuyi_ui::screen`) and `Ctx<G>` (`shuyi_ui::ctx`) are the engine's. The game's part (`Shuyi`), its aliases and `ShuyiCtx` stay. |
| `game.rs` | M → cut | 1109: the frame loop is `shuyi_ui::Game<G>`. Start-up (`start`, `start_on_scene`) and the hooks (layout picker, debug menu) stay the game's. |
| `color.rs` | M → cut | 1108: `Rgb`, `Palette`, `ColorSet` and `EngineColor` are `shuyi_ui::frame::color`. `UiColor` (this game's colors, tactics colors among them) and which of them the engine's colors are (`engine_color`) stay. |
| `settings.rs`, `words.rs`, `tips.rs` | M → cut | 1109: the engine's settings (text speed, fullscreen, theme, volumes, layout) are `shuyi_ui::settings`, text by key is `Ctx::text`, and `{name}` filling is `shuyi_ui::text`. 1112: the tips seen (`TipsSeen`, `reset_tips`) are `shuyi_ui::tips`, and `{Cursor}` and `{Action}` are filled by default (`text::key_text`). The tactics settings (`ShuyiSettings`) and their saved record, the data text (`Words`), `{Select}` and tip placement stay: they are this game's settings, words and tip box. |
| `dialogue.rs`, `screens/dialogue` | M → cut | 1112: the player is `shuyi_ui::dialogue::DialoguePlayer<H>`, with the game's `DialogueHooks` (its `@place`/`@opening` lines and what they set, and the lead's and the story's tokens); the text box (pages, typing, fast-forward, the blinking marker), its view and glyph skin are `shuyi_ui::dialogue::text_box`. The game's `DialoguePlayer` wraps the engine's with its old API. The dialogue screen (portraits, the place behind the talk, openings, the log) stays the game's: its place behind the talk is a `Place` painted by the game's map skin over the kit's scene (1115). |
| `cinematic*` | M → cut | 1113: the timeline, easing, a backdrop `Pan` and the player's skeleton (`CinematicPlayer<S>`: the blank screen, the brightness fade, a frame from the time alone) are `shuyi_ui::cinematic`; each shot kind implements its `ShotPainter`. The game's `CinematicPlayer` wraps the engine's with its old API. 1154: the map's picture (`shuyi_ui::grid::MapPicture`: a whole map painted once by a `GridSkin`, or by any painter through `MapPicture::painted`) and the pan's frame and paint (`PanFrame`, `paint_pan`) are the engine's; the game's `MapPicture` wraps it, painted by its `MapSkin`. The shots and their painting stay here: the map pan's shot kind and action, logo, talk, characters and combat (G). |
| `harness.rs` | M → cut | 1111: the scripts, audio, music player stand-in and snapshots are `shuyi_ui::harness`. The start-up (embedded content, test chapter, title) and the lookups (`flow`, `battle`, `map_scene` and its shortcuts, map skin, tips, lessons) stay the game's. See coupling 10. |
| `debug*` | M → cut | 1112: the debug menu (`shuyi_ui::debug::DebugMenuScreen`, with the game's `DebugEntry`s) and the glyph sampler (with the game's sample panels) are the engine's. The tools stay the game's: promote/reclass, the skin switch, the test scene and cinematic, the voice test, the scene preview; so does the portrait viewer (this game's portrait frame, `portrait.rs`). 1154: the scene camera is the engine's (`shuyi_ui::debug::SceneCameraScreen`, with its view and glyph paint); the game gives it the test map's `MapPicture`, its window and box, and what to say without the map. |
| `screens/{key_bindings,layout_picker,options}` | M → moved | 1112: `shuyi_ui::screens::{key_bindings, layout_picker, options}` with their glyph skins. The game gives the Key bindings rows (`KEY_ROWS`), the picker's legend (`layout_picker::LEGEND`) and the options' rows (`options::rows`: each a label key and a `Toggle`, `Choice`, `Volume` or `Action` value; ADR-0087). |
| `map_view.rs`, `map_view/scene.rs`, `map_view/glyph*`, `map_view/sprite*` | M → cut | 1115: the scene (`shuyi_ui::grid::scene`, `MapScene<U>`), the ground, ranges, path, cursor and threat painting of the glyph skin and of the sprite skin (`grid::{glyph, sprite}`, with the ground's layers and light) are the kit's. The game keeps `UnitView` and its text, its ranges' names (`range`), `TerrainLooks`, the `MapSkin` struct (a kit skin and its unit painter, 1167: `GLYPH` + `GlyphUnits`, the kit's sprite skin + `SpriteUnits`), the unit letters, HP bars, effect marks and pictures (`glyph/units.rs`, `sprite/units.rs`), `Place`, `GAME_TILESET` and the skin registry (G). The map's edge arrows (`edges.rs`) and the range outlines move with 1213 (the kit's skins). |
| `map_view/{skin,grid,corners,path,threat}.rs` | K → moved | 1115: `shuyi_ui::grid::{skin, layout, corners, path, threat}`; `layout`'s `Grid` lays tiles through a `Projection` (top-down only). Only `skin.rs` is still a file, with the game's `MapSkin` and `with_looks`; `map_view.rs` names the rest (`grid`, `threat`; the unused `corners` and `path` went in 1230). |
| `map_view/playdate*` | G | The Playdate's map skin (1037): since 1167 the kit's glyph skin in a one-bit `GlyphStyle` (`ONE_BIT`), with the game's one-bit unit painter (`OneBitUnits`: units and the danger zone's edge). |
| `screens/battle/{cursor,path,walk}.rs` | K → moved | 1115: `shuyi_ui::grid::{camera, cursor, steer, walk}`. The game imports `shuyi_ui::grid::Camera` itself (`camera.rs` went in 1230). The others re-export the kit's with `cursor::dir` (its actions), `path::steer` over its `Reach`, and its walk speeds (`GLYPH_WALK`, `SPRITE_WALK`), its skins' settings; the cursor, camera and walks move with 1217 (the kit's viewport, engine#3206). |
| `screens/battle/*` (the other files and folders, 74 on 2026-11-28) | G | The Fire Emblem loop. |
| `flow.rs`, `save.rs`, `screens/{title,save,preparations,class_change,results,lead_select,game_over,mode_select}` | G | — |
| `screens/credits` | E | Moves with 1211 (the engine's credits screen, engine#3201). |

`tests/it` in `ui` totals about 21,000 lines on 2026-12-02 (`wc -l`, its
`.rs` files). Every one runs through the game's Harness, which wraps the
engine's (`shuyi_ui::harness::Harness<G>`, 1111). The engine has its own
tests of what the game's E and K tests check of the engine, on its toy
game (`engine/crates/ui/tests/it`: key bindings and fixed keys,
controllers and help text naming the device, the first-key layout picker,
sprite items in snapshots, the scripts, audio and music clock, the grid
kit's field in both skins, and since 1112 the options, the Key bindings
screen and a scene in the engine's text box, `tests/it/screens.rs`).

The screens those tests were kept for moved in 1112 and 1164, so the
game's copies of them go:

- **The engine's screen, kit and camera tests** went in 1232 (about 1,300
  lines): the cases of `key_bindings`, `key_bindings_screen`,
  `rebind_buttons`, `layout_picker` and `profiles` that the engine's
  screens test (rebinding, Escape, leaving blocked, restarts, the picker,
  the name box and the delete question) with two of the Profile screen's
  three snapshots; the scene camera's zoom, pan, window and Cancel tests;
  and the kit's cases in `map_view/{sprite.rs,glyph/tests.rs,scene/tests.rs}`
  (the view's tiles, the zoom, the ground, the cursor, the path, the
  threat arrows, the ring, the look and the light, tints and visible
  units). What stays reaches the game's code: its unit painters (the
  units at 2× moved to `sprite/units.rs`), `UnitView` and its text, a
  highlighted unit and the Threat arrows option on the glyph skin, Nick's
  default keys, its font, its settings migration and per-profile storage.
- **The dialogue player's** go with 1218 (the dialogue tests keep only the
  game's hooks).
- `controller`, `voice`, `sprite_test`, `map_skin`, `map_zoom` and
  `threat` test the game's screens and skins and stay (G); the sprite
  test's goes with its screen in 1212.

## `app` (trpg-app)

| Module | Side | Note |
| ------ | ---- | ---- |
| `render.rs`, `keys.rs`, `pads*` | E → moved | 1110: `shuyi-app`; the files are gone. The renderer reads images with the game's file reader; the JS plugin is `shuyi_gamepad` with `shuyi_pad_*` functions. |
| `storage/` | E → moved | 1110 (the folder is gone): the storage's name is `AppConfig::storage_name` (the native folder, and the web prefix `<name>/`); the game's stays `tactical-rpg`. |
| `audio*` | E → moved | 1110 (the files are gone): sounds through the engine's audio `Files` (the music folder's name with them), voices through `AppConfig::voices` (folder, language, manifest); requests generic over the voice variant. |
| `main.rs`, `build.rs` | M → split | 1110: the loop, the window settings, the icon decoding and the error screen are `shuyi_app::{run, window_conf}`. The game's binary keeps macroquad's entry point, the window's title, size and icon, `Ctx::embedded` and its settings, the start screen, the release check on test files (a compile-time check) and `build.rs` (exe strings, the web's `--allow-undefined`). |
| `args.rs`, `app_info.rs` | G | `--scene`, `--lead`; the window's title and the exe's strings. |

macroquad APIs in use: window and loop (`Conf`, fullscreen, DPI,
`next_frame`, frame time), textured quads (`draw_texture_ex`,
`Texture2D::from_image`, `Camera2D` for the backdrop viewport), keyboard
(`get_keys_pressed`/`released`, `is_key_down`, `get_char_pressed`), files
(`load_file`), coroutines, and logging. Sound is the engine's own output
(CPAL on the desktops, a Web Audio worklet in the browser; ticket 1241), and
macroquad's `audio` feature is off. Controllers use gilrs plus a web JS plugin.

**What is missing for other kinds of games:** mouse and touch input, and
analog sticks (today they are four digital directions).

## `xtask` and `tools`

Since ADR-0129 the game's tool commands are `trpg-tools` (`cargo shuyi`,
and the old `cargo xtask` names still run them); `xtask` keeps the
repository's process checks.

| Command | Side | Ship with the engine? |
| ------- | ---- | --------------------- |
| `frame-png` | E → moved | **Done (1117):** `shuyi-cli`, with the game's Harness from its tool program (`GameTools`). |
| `font-atlas`, `check-keys`, `check-text`, `lang-status`, `web`, `private-assets` | E → moved | **Done (1117):** `shuyi-cli`; paths and settings in the game's `shuyi.ron`. The old `cargo xtask` names forward to it. |
| `test-card` | E → moved | **Done (1117):** the card's pixels are the engine's (`shuyi_ui::frame::raster::test_card`, re-exported as `shuyi_cli::test_card`); 0191 deleted the game's command, and `assets-test/images/test_card.png` is the game's copy. |
| `lines`, `check-script` | G | No: thin over `trpg_content`'s rules (the game's directives, cast and lead), and there is no engine command to move to. |
| `voice-test-clips` | G | No: tone clips for the game's voice tests, with `sfx`. |
| `ticket-lint`, `clean-merged-targets`, `code-lines`, `pr-size`, `engine-pin`, `check-leaks` | G | No. These are our repository's workflow (`xtask`). |
| `test-tileset` | K | Moves with 1226 (the engine stamps the test tileset's glyphs). |
| `tileset-import` | M | **Corner layers done (1405):** the engine's corner recipes (`Make::Tiled`, `Patch`, `Quarters`) make them; the game keeps its `.tsx` reader for a sheet's image, size and loops, which the engine's private reader doesn't give. Its picture edits move with 1406; the bought-pack table is G. |
| `sfx` | G | No: the game's own sounds and their synth. engine#2225 (integer `.sfx.ron` sounds) is a different design and says this game doesn't need it. |
| `icon` | M | Moves with 1229 (the exe's icon and version from the engine). |
| `playtest` | G on K | Moves with 1207 (the engine's playtest command, history and workflow); the personas and battles stay. |
| `test-units`, `effect-marks` (deleted, 0191), `title-art`, `map-sprite-import`, `battler-import`, `portrait-import`, `ui-import`, `lettering`, `bot-wins`, `skirmish`, `story-import`, `voice`, `playdate`, `playdate-images`, `skill-pack` | G | — |

## `bots`

Done (1116, engine#2125, engine#2126, engine#2128, game 0506): the bot
trait, the play loop, the rollout bot, the turn planner and the playtest
runner are the kit's (`shuyi_core::bots`: `Bot<R>`, `play` and
`play_observed`, `RandomBot`; `Determinize`, `Evaluate`, `Order`,
`Playout`, `Rollout`; `TurnPlan`, `PlanSettings`; `Entrant`,
`Measure`, `Check`, `play_tries`, `judge`, `run` and the report's
table), over `TurnRules` and `Sides`. The game keeps `Determinize` for
`BattleState` and `threat_forecast` (in `trpg-core`), and in
`trpg-bots` its bots
(`BaselineBot`, `PersonaBot`; `PlayerBot` is any `Bot<BattleState>`), the
battle's `Measure` and `Entrant`s.

Done (1180, engine#2129, engine#2130, engine#2131, engine#2132,
engine#2148): the personas' score is the engine's `Weighted` over
`Weights` and `Persona` (`personas.ron` is a map of the engine's
personas), the danger zone and the danger at a tile are `Threats`, the
walks to the goals are `GoalDistance` (the persona's, the record
search's seize and the enemy AI's walk to its targets), the candidate
order is `TacticsOrder`, and `targets.ron` is the engine's
`Targets<Difficulty>` with the kinds `skirmish` and `hold`.
`trpg_core::movement`'s threat areas (`attack_tiles`, `threat_area`,
`threat_tiles`, `danger_zone`, `threats_at`) answer through
`strike_area`, `strike_area_from` and `Threats`. The game keeps the
hooks: what is counted (`Tally`), the forecasts and caps, what each
command is to the order (`PersonaHooks`), the AI's pick, the talk rule,
the memo of walks and areas (0537), the stop tiles and the ranges.

## What other game styles would break (for engine ADR-0003)

- **Integer tile positions everywhere.** Units, triggers, objectives,
  cinematic walks and `TilePoint` all use them. Only one unit may stand on
  a tile. Movement is 4-way with Manhattan ranges.
- **No time step.** Turns and phases only. Replay works only as a command
  log. Real time needs a fixed-step input log.
- **The frame.**
  - Items sit on integer console pixels. Only the backdrop pans by
    fractions.
  - There are two layers (Under, Over) and no sort key. Y-sorting is done
    by the caller.
  - Items are cut where cells are replaced.
  - There is one backdrop, with whole zoom 1–4.
  - There is no world/screen coordinate split, no parallax layers, no
    isometric grid, and no fixed-step loop (`Game::frame` uses variable
    `dt`).
- **Square, orthogonal tiles.** Corner autotiles, `Grid` and the row sort
  all assume them.
