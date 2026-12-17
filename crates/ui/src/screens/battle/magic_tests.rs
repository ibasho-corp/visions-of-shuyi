//! Tests of the `Magic` menu (ticket 0410): the spell list, casting on an
//! enemy (the forecast with its affinity markers), on an ally (the heal
//! preview and popup) and on a tile (the terrain preview, the changed tile
//! and its flash), spells in the `Equip` menu and on the info screen, and
//! that cancelling at each level leaves the battle unchanged.

use crate::screens::battle::testing::{Lines as _, Values as _};
use insta::assert_snapshot;
use trpg_core::{
    Affinity, BattleSetup, BattleState, CastTarget, ClassId, Command, Element, Equipped, Objective,
    Phase, Pos, Reinforcement, SkillId, SpellDef, SpellId, StatValue, UnitAction, UnitId,
};

use super::art_list::Technique;
use super::attack::{AttackFrom, Targeting, aimed_options, attack_tile, can_hit};
use super::items::{can_equip, equip_choices, equip_menu};
use super::layout::{ABOVE_HELP_BAR, MAP_VIEW, MESSAGE_ROW, SIDE_PANEL, snap};
use super::magic::{
    CastTargeting, SpellChoice, can_cast, cast, cast_targets, changes, knows_spells,
    reaches_an_enemy, spell_choices, spell_effect_text, spell_label, spell_menu, target_pos,
};
use super::mode::{Effect, MenuEntry, Mode, Selection, entries_at, open_menu};
use super::playback::TIMINGS;
use super::sounds::step_sound;
use super::testing::{battle_with, quick_units, setup, through_ai_phases, tile_cell};
use super::testing::{p, render, step};
use super::view::{ForecastView, InfoView, LeftView, PanelPreviewView};
use super::{BattleScreen, HealPopup, PopupKind, TERRAIN_FLASH_S, TerrainFlash, quick_battle};
use crate::FrameInput;
use crate::audio::MenuSound;
use crate::color::UiColor;
use crate::console::{ConsoleSizes, ConsoleSpec};
use crate::glyph_buffer::GlyphBuffer;
use crate::harness::Harness;
use crate::input::Action;
use crate::map_view::{MapScene, range};
use crate::screen::tests::ctx;
use crate::screen::{Ctx, Screen};
use crate::widgets::menu::SuffixKind;
use crate::words::Words;
use trpg_content::TipTrigger;

/// The Quick Battle's mage.
const MAGE: UnitId = UnitId(8);

/// Its frost elemental: weak to Fire, absorbs Ice.
const ELEMENTAL: UnitId = UnitId(7);

fn sid(id: &str) -> SpellId {
    SpellId::new(id)
}

fn on_unit(id: u32) -> CastTarget {
    CastTarget::Unit(UnitId(id))
}

fn on_tile(x: i32, y: i32) -> CastTarget {
    CastTarget::Tile(p(x, y))
}

/// The Quick Battle with the mage (unit 8) at (0, 4), in reach of two
/// forests ((1, 5) and (0, 6)), a water tile (1, 3) and a sea tile (0, 2);
/// the frost elemental (unit 7) beside it at (1, 4) and a brigand (unit 4)
/// at (2, 4); the knight (unit 2) below it at (0, 5), `knight_hurt` HP
/// down; the archer out of the way at (4, 6).
fn field(c: &Ctx, knight_hurt: StatValue) -> BattleState {
    let (map, mut units) = quick_units(c);
    units[7].pos = p(0, 4);
    units[6].pos = p(1, 4);
    units[3].pos = p(2, 4);
    units[1].pos = p(0, 5);
    units[1].hp -= knight_hurt;
    units[2].pos = p(4, 6);
    battle_with(c, map, units, Objective::Rout { turn_limit: None })
}

fn wait(s: &mut BattleScreen, c: &mut Ctx, seconds: f32) {
    s.update(c, &FrameInput::new(vec![], seconds, vec![]));
}

/// Cells `x..x + w` of row `y`, trimmed on the right.
fn text(buf: &GlyphBuffer, x: i32, y: i32, w: i32) -> String {
    (x..x + w)
        .map(|x| buf.get(x, y).map_or(' ', |c| c.glyph))
        .collect::<String>()
        .trim_end()
        .to_owned()
}

/// The forecast on screen.
fn forecast_of(s: &BattleScreen, c: &Ctx) -> ForecastView {
    s.view(c).forecast.expect("a forecast")
}

/// The info screen on screen.
fn info_of(s: &BattleScreen, c: &Ctx) -> InfoView {
    s.view(c).info.expect("the info screen")
}

/// Whether some row of `buf` shows `s`.
fn shows(buf: &GlyphBuffer, s: &str) -> bool {
    (0..i32::from(ConsoleSpec::PC.rows))
        .any(|y| text(buf, 0, y, i32::from(ConsoleSpec::PC.cols)).contains(s))
}

/// The terrain the map shows on `(x, y)`: what a spell being aimed would
/// turn it into, else its own.
fn looks(c: &Ctx, scene: &MapScene, x: i32, y: i32) -> String {
    let tile = scene.tile(p(x, y)).unwrap();
    let id = tile.becomes.or(tile.terrain).unwrap();
    c.game.content.terrain.display.get(id).unwrap().id.clone()
}

/// How strongly tile `(x, y)` flashes on the map, one entry per change.
fn flashes(scene: &MapScene, x: i32, y: i32) -> Vec<f32> {
    scene.tile(p(x, y)).unwrap().flashes.clone()
}

/// The mage of `state` selected where it stands, its action menu open.
fn mage_menu(c: &mut Ctx, state: BattleState) -> BattleScreen {
    let at = state.unit(MAGE).unwrap().pos;
    let mut s = BattleScreen::new(state);
    s.cursor.jump(at);
    step(&mut s, c, &[Action::Confirm, Action::Confirm]);
    assert!(
        matches!(s.mode(), Mode::ActionMenu { .. }),
        "{:?}",
        s.mode()
    );
    s
}

/// Chooses `entry` in the open action menu.
fn choose(s: &mut BattleScreen, c: &mut Ctx, entry: MenuEntry) {
    for _ in 0..8 {
        let Mode::ActionMenu { menu, .. } = s.mode() else {
            panic!("{:?}", s.mode());
        };
        let entries = menu.values();
        if entries.get(menu.focus()) == Some(&entry) {
            step(s, c, &[Action::Confirm]);
            return;
        }
        step(s, c, &[Action::CursorUp]);
    }
    panic!("no {entry:?} to choose");
}

/// The mage's spell list of `state`, open.
fn spell_list(c: &mut Ctx, state: BattleState) -> BattleScreen {
    let mut s = mage_menu(c, state);
    choose(&mut s, c, MenuEntry::Magic);
    assert!(
        matches!(
            s.mode(),
            Mode::List { menu, .. } if !menu.spells().is_empty()
        ),
        "{:?}",
        s.mode()
    );
    s
}

/// Picking the target of spell `line` of the mage's spell list of `state`
/// (0 Fire, 1 Frost, 2 Heal), cast plainly.
fn casting(c: &mut Ctx, state: BattleState, line: usize) -> BattleScreen {
    casting_with(c, state, line, None)
}

/// [`casting`], with the spell active `active` (`Fire + Overcast`).
fn casting_with(
    c: &mut Ctx,
    state: BattleState,
    line: usize,
    active: Option<&str>,
) -> BattleScreen {
    let mut s = spell_list(c, state);
    let Mode::List { menu, .. } = s.mode() else {
        unreachable!()
    };
    let choices = menu.spells();
    let spell = &plain(choices.clone())[line].spell;
    let active = active.map(SkillId::new);
    let at = choices
        .iter()
        .position(|c| c.spell == *spell && c.active == active)
        .unwrap_or_else(|| panic!("no line {line} with {active:?}: {choices:?}"));
    // The list opens on Fire, the equipped spell; Down stops on dimmed
    // lines too (0453), so this walks the lines in order.
    for _ in 0..choices.len() {
        let Mode::List { menu, .. } = s.mode() else {
            unreachable!()
        };
        assert_ne!(
            menu.spells(),
            [] as [crate::screens::battle::magic::SpellChoice; 0]
        );
        if menu.focus() == at {
            break;
        }
        step(&mut s, c, &[Action::CursorDown]);
    }
    step(&mut s, c, &[Action::Confirm]);
    assert!(matches!(s.mode(), Mode::CastTarget(_)), "{:?}", s.mode());
    s
}

/// The lines of `choices` that cast a spell plainly (no spell active).
fn plain(choices: Vec<SpellChoice>) -> Vec<SpellChoice> {
    choices.into_iter().filter(|c| c.active.is_none()).collect()
}

/// The plain lines of the spell list of `unit` at `dest`.
fn plain_choices(state: &BattleState, unit: UnitId, dest: Pos) -> Vec<SpellChoice> {
    plain(spell_choices(state, unit, dest))
}

fn targeting(s: &BattleScreen) -> &CastTargeting {
    match s.mode() {
        Mode::CastTarget(t) => t,
        m => panic!("{m:?}"),
    }
}

fn uses(s: &BattleState, spell: &str) -> u8 {
    s.unit(MAGE).unwrap().spells.uses_left(&sid(spell))
}

fn terrain(c: &Ctx, s: &BattleState, x: i32, y: i32) -> String {
    let id = *s.map().tiles.get(p(x, y)).unwrap();
    c.game.content.terrain.display.get(id).unwrap().id.clone()
}

// ---- The spell list --------------------------------------------------------------

#[test]
fn a_spells_targets_are_what_the_core_accepts_in_reading_order() {
    let c = ctx();
    let s = field(&c, 18);
    let spell = |id: &str| c.game.content.spells.get(&sid(id)).unwrap();
    let from = |dest, id| cast_targets(&AttackFrom::new(&s, MAGE, dest), spell(id));
    // Fire: the sea and the water above (it makes steam of them), the
    // enemies in range (never the knight), then the forests.
    assert_eq!(
        from(p(0, 4), "fire"),
        [
            on_tile(0, 2),
            on_tile(1, 3),
            on_unit(7),
            on_unit(4),
            on_tile(1, 5),
            on_tile(0, 6)
        ]
    );
    // Frost: the sea and the water above, then the enemies.
    assert_eq!(
        from(p(0, 4), "frost"),
        [on_tile(0, 2), on_tile(1, 3), on_unit(7), on_unit(4)]
    );
    // Heal: the hurt knight beside it, never a tile or an enemy.
    assert_eq!(from(p(0, 4), "heal"), [on_unit(2)]);
    // From (0, 3), a step up: other tiles and only the elemental in range.
    assert_eq!(
        from(p(0, 3), "fire"),
        [
            on_tile(0, 1),
            on_tile(0, 2),
            on_tile(1, 2),
            on_tile(1, 3),
            on_tile(2, 3),
            on_unit(7)
        ]
    );
    assert_eq!(
        from(p(0, 3), "frost"),
        [
            on_tile(0, 1),
            on_tile(0, 2),
            on_tile(1, 2),
            on_tile(1, 3),
            on_tile(2, 3),
            on_unit(7)
        ]
    );
    assert_eq!(from(p(0, 3), "heal"), []);
    // A tile it can't move to, or another unit's spell: nothing.
    assert_eq!(from(p(13, 0), "fire"), []);
    assert_eq!(
        cast_targets(&AttackFrom::new(&s, UnitId(1), p(3, 5)), spell("fire")),
        []
    );
    // Where a target is: a unit's tile, or the tile.
    assert_eq!(target_pos(&s, on_unit(7)), Some(p(1, 4)));
    assert_eq!(target_pos(&s, on_tile(1, 5)), Some(p(1, 5)));
    assert_eq!(target_pos(&s, on_unit(99)), None);
    assert_eq!(
        cast(&sid("fire"), on_tile(1, 5)),
        UnitAction::Cast {
            spell: sid("fire"),
            target: on_tile(1, 5),
            active: None
        }
    );
}

/// A spell aims at the tiles its element reacts with even without a
/// terrain effect of its own (1091).
#[test]
fn an_element_that_reacts_aims_at_tiles_without_a_terrain_effect() {
    let c = ctx();
    let s = field(&c, 0);
    let fire = c.game.content.spells.get(&sid("fire")).unwrap();
    let bare = SpellDef {
        terrain_effect: None,
        ..fire.clone()
    };
    let tiles = |def: &SpellDef| {
        cast_targets(&AttackFrom::new(&s, MAGE, p(0, 4)), def)
            .into_iter()
            .filter(|t| matches!(t, CastTarget::Tile(_)))
            .count()
    };
    assert_eq!(tiles(&bare), tiles(fire));
    assert_eq!(tiles(&bare), 4);
}

/// The terrain effect's own change is shown only on an empty tile of its
/// terrain with no stored state; anywhere else the spell reacts (1091).
#[test]
fn only_an_empty_bare_forest_shows_fires_change() {
    let c = ctx();
    let s = field(&c, 0);
    let fire = c.game.content.spells.get(&sid("fire")).unwrap();
    let burn = fire.terrain_effect.as_ref().unwrap();
    assert!(changes(&s, burn, p(1, 5)));
    assert!(!changes(&s, burn, p(2, 4)), "not a forest");
    let mut units = s.units().to_vec();
    units[3].pos = p(1, 5);
    let rout = Objective::Rout { turn_limit: None };
    let taken = battle_with(&c, s.map().clone(), units, rout);
    assert!(!changes(&taken, burn, p(1, 5)), "a unit stands there");
    let mut map = s.map().clone();
    map.states.states.insert(
        p(1, 5),
        trpg_core::TileState {
            state: trpg_core::StateId::new("wet"),
            side: Phase::Player,
            rounds_left: None,
        },
    );
    let wet = battle_with(&c, map, s.units().to_vec(), rout);
    assert!(!changes(&wet, burn, p(1, 5)), "wet: Fire makes steam");
}

#[test]
fn the_list_has_every_learned_spell_dimmed_without_a_target() {
    let c = ctx();
    let s = field(&c, 0);
    let choices = plain_choices(&s, MAGE, p(0, 4));
    let ids: Vec<&str> = choices.iter().map(|c| c.spell.0.as_str()).collect();
    assert_eq!(ids, ["fire", "frost", "heal"]);
    assert_eq!(choices[0].targets.len(), 6);
    assert!(choices[2].targets.is_empty(), "nobody is hurt");
    let menu = spell_menu(&s, Words::ENGLISH, MAGE, &choices);
    let lines: Vec<(&str, bool)> = menu
        .items()
        .iter()
        .map(|i| (crate::widgets::menu::text_of(&i.label), i.enabled))
        .collect();
    assert_eq!(
        lines,
        [
            ("Fire   10/10  Mt5 Hit90 Rng1-2", true),
            ("Frost  10/10  Mt4 Hit95 Rng1-2", true),
            ("Heal    8/8   HP+10 Rng1", false),
        ]
    );
    // It opens on the equipped spell (Fire), if it can be cast.
    assert_eq!(menu.focus(), 0);
    let mut units = s.units().to_vec();
    units[7].loadout.equipped = Some(Equipped::Spell(sid("frost")));
    units[7].spells.uses_left.insert(sid("fire"), 0);
    let rout = Objective::Rout { turn_limit: None };
    let s2 = battle_with(&c, s.map().clone(), units, rout);
    // (A battle's start refills every spell.)
    assert_eq!(uses(&s2, "fire"), 10);
    let choices2 = spell_choices(&s2, MAGE, p(0, 4));
    // On Frost's plain line, past Fire and `Fire + Overcast`.
    let focus = spell_menu(&s2, Words::ENGLISH, MAGE, &choices2).focus();
    assert_eq!((focus, &choices2[focus].active), (2, &None));
    let choices2 = plain(choices2);
    assert_eq!(spell_menu(&s2, Words::ENGLISH, MAGE, &choices2).focus(), 1);
    // The equipped spell with nothing to be cast on: the first that has.
    let far = plain_choices(&s2, MAGE, p(0, 3));
    assert_eq!(far[1].targets.len(), 6);
    let mut none = far.clone();
    none[1].targets.clear();
    assert_eq!(spell_menu(&s2, Words::ENGLISH, MAGE, &none).focus(), 0);
    // Uses are the unit's, name padded to `name_w`.
    let heal = c.game.content.spells.get(&sid("heal")).unwrap();
    assert_eq!(
        spell_label(Words::ENGLISH, heal, &heal.name, 3, 6),
        "Heal     3/8   HP+10 Rng1"
    );
    // Who has the menu, and when it is enabled.
    assert!(knows_spells(&s, MAGE));
    assert!(!knows_spells(&s, UnitId(1)));
    assert!(!knows_spells(&s, UnitId(99)));
    assert_eq!(
        spell_choices(&s, UnitId(1), p(3, 5)),
        [] as [crate::screens::battle::magic::SpellChoice; 0]
    );
    assert_eq!(
        spell_choices(&s, UnitId(99), p(3, 5)),
        [] as [crate::screens::battle::magic::SpellChoice; 0]
    );
    assert!(can_cast(&choices));
    assert!(!can_cast(&none[1..2]));
    assert!(!can_cast(&[]));
}

#[test]
fn magic_is_listed_for_casters_and_is_the_default_only_against_an_enemy() {
    let c = ctx();
    let menu = |s: &BattleState, unit: UnitId| {
        let sel = Selection::new(s, unit).unwrap();
        match open_menu(sel, s) {
            Mode::ActionMenu { menu, .. } => {
                let entries = menu.values();
                (menu, entries)
            }
            m => panic!("{m:?}"),
        }
    };
    let magic = |s: &BattleState| {
        let (menu, entries) = menu(s, MAGE);
        let at = entries.iter().position(|&e| e == MenuEntry::Magic).unwrap();
        (menu.items()[at].enabled, entries[menu.focus()])
    };
    // An enemy in reach: Magic is where the menu opens.
    let s = field(&c, 0);
    let (_, entries) = menu(&s, MAGE);
    assert_eq!(
        entries,
        [
            MenuEntry::Attack,
            MenuEntry::Magic,
            MenuEntry::Item,
            MenuEntry::Equip,
            MenuEntry::Wait
        ]
    );
    let (menu_of_mage, _) = menu(&s, MAGE);
    let label = &menu_of_mage.items()[1].label;
    assert_eq!(crate::widgets::menu::english(label), "Magic");
    assert_eq!(magic(&s), (true, MenuEntry::Magic));
    assert!(reaches_an_enemy(&s, &spell_choices(&s, MAGE, p(0, 4))));
    // The Quick Battle's start: only a forest to burn, so Magic is enabled
    // but the menu opens on Wait.
    let quick = quick_battle(&c.game.content).unwrap();
    assert_eq!(magic(&quick), (true, MenuEntry::Wait));
    assert!(!reaches_an_enemy(
        &quick,
        &spell_choices(&quick, MAGE, p(3, 6))
    ));
    // An ally to heal is no enemy either.
    let (map, mut units) = quick_units(&c);
    units[0].hp -= 5;
    let hurt = battle_with(&c, map, units, Objective::Rout { turn_limit: None });
    let choices = plain_choices(&hurt, MAGE, p(3, 6));
    assert_eq!(choices[2].targets, [on_unit(1)]);
    assert!(!reaches_an_enemy(&hurt, &choices));
    assert_eq!(magic(&hurt), (true, MenuEntry::Wait));
    // Nothing to cast on from (5, 6): listed, dimmed.
    let mut sel = Selection::new(&quick, MAGE).unwrap();
    sel.path = vec![p(3, 6), p(4, 6), p(5, 6)];
    assert!(entries_at(&quick, &sel).contains(&MenuEntry::Magic));
    let Mode::ActionMenu { menu: m, .. } = open_menu(sel, &quick) else {
        panic!("no menu");
    };
    assert!(!m.items()[1].enabled);
    // No spells: no Magic.
    let (_, lord) = menu(&quick, UnitId(1));
    assert!(!lord.contains(&MenuEntry::Magic));
}

#[test]
fn spell_list_snapshot() {
    let mut c = ctx();
    let state = field(&c, 0);
    let s = spell_list(&mut c, state);
    assert_eq!(s.help(&c), "arrows choose · f cast · d back");
    // The mage is drawn where it stands, with no cursor on the map.
    assert_eq!(s.mode().drawn_pos(MAGE), Some(p(0, 4)));
    assert_eq!(s.mode().selection().map(|sel| sel.unit), Some(MAGE));
    assert_snapshot!(snap(&render(&s, &c), &c, MAP_VIEW));
}

/// Every spell says what its line doesn't, in a few words (0453).
#[test]
fn every_spell_says_what_it_does() {
    let c = ctx();
    let spells = &c.game.content.spells;
    let terrain = &c.game.content.terrain.rules;
    let text = |def| spell_effect_text(Words::ENGLISH, terrain, def);
    for def in spells.spells.values() {
        let said = text(def);
        assert!(!said.is_empty(), "{} has no text", def.id.0);
        assert!(said.chars().count() <= 40, "{}: {said}", def.id.0);
    }
    let of = |id: &str| text(spells.get(&sid(id)).unwrap());
    assert_eq!(of("cinder_oath"), "fire; no counter; Forest → Burning");
    assert_eq!(of("frost"), "ice; Water/Sea → Ice");
    assert_eq!(of("force"), "no element; crit 5");
    assert_eq!(of("heal"), "restores Mag+10 HP to an ally");
}

/// What the focused line of the spell list says it does.
fn focused_note(s: &BattleScreen) -> Option<String> {
    let Mode::List { menu, .. } = s.mode() else {
        panic!("{:?}", s.mode());
    };
    assert_ne!(menu.spells(), [] as [SpellChoice; 0]);
    menu.view().focused().and_then(|i| i.note.clone())
}

/// Moving down the spell list changes the description under it to the
/// next line's, onto the dimmed Heal too, where Confirm does nothing.
#[test]
fn the_spell_list_describes_the_focused_line_dimmed_ones_too() {
    let mut c = ctx();
    let state = field(&c, 0);
    let mut s = spell_list(&mut c, state);
    let mut seen = vec![];
    for _ in 0..5 {
        seen.push(focused_note(&s).unwrap());
        step(&mut s, &mut c, &[Action::CursorDown]);
    }
    assert_eq!(
        seen,
        [
            "fire; Forest → Burning",
            "Spell: +5 might",
            "ice; Water/Sea → Ice",
            "Spell: +5 might",
            "restores Mag+10 HP to an ally",
        ]
    );
    // Back up onto Heal, dimmed: Confirm leaves the list open on it.
    step(&mut s, &mut c, &[Action::CursorUp]);
    let Mode::List { menu, .. } = s.mode() else {
        panic!("{:?}", s.mode());
    };
    assert_eq!((menu.focus(), menu.items()[4].enabled), (4, false));
    let before = s.mode().clone();
    step(&mut s, &mut c, &[Action::Confirm]);
    assert_eq!(s.mode(), &before);
}

// ---- Casting at an enemy ---------------------------------------------------------

#[test]
fn fire_on_the_elemental_shows_the_forecast_and_casts() {
    let mut c = ctx();
    let state = field(&c, 0);
    let mut s = casting(&mut c, state, 0);
    // The cursor is on the first target, the elemental, with the forecast
    // (and no list beside it: Overcast is a line of the spell list, 0442).
    assert_eq!(targeting(&s).target(), on_unit(7));
    assert_eq!(s.cursor().pos, p(1, 4));
    let t = targeting(&s).forecast().expect("a forecast");
    assert_eq!(t.with, Equipped::Spell(sid("fire")));
    assert_eq!(t.target(), ELEMENTAL);
    assert!(t.preview.forecast.attacker.effective);
    assert_eq!(t.preview.forecast.attacker.affinity, Some(Affinity::Weak));
    assert_eq!(s.help(&c), "arrows next target · f cast · d back");
    assert!(!s.mode().picks_on_map(), "the forecast stays on Confirm");
    // The caster is drawn at the end of its path while it aims; nobody
    // else is moved.
    assert_eq!(s.mode().drawn_pos(MAGE), Some(p(0, 4)));
    assert_eq!(s.mode().drawn_pos(ELEMENTAL), None);
    assert_eq!(s.mode().selection().map(|sel| sel.unit), Some(MAGE));
    // The spell and its uses, where a weapon's durability goes; the strike
    // effective; no marker of its own for Weak.
    let shown = forecast_of(&s, &c);
    let mage = &shown.sides[0];
    assert_eq!(mage.weapon, "Fire");
    assert_eq!(mage.left, Some(LeftView::Count { left: 10, max: 10 }));
    assert!(shown.strikes[0].effective);
    assert_eq!(mage.affinity, None);
    assert!(!s.view(&c).shows("Overcast"));
    // Both enemies are tinted as attack targets; the forests show what
    // they would become.
    let scene = s.scene(&c);
    let plain = BattleScreen::new(s.state().clone()).scene(&c);
    for (x, y) in [(1, 4), (2, 4)] {
        assert_eq!(
            plain.tints_at(p(x, y)),
            [] as [shuyi_ui::grid::RangeName; 0]
        );
        assert_eq!(scene.tints_at(p(x, y)), [range::ATTACK]);
    }
    for (x, y) in [(1, 5), (0, 6)] {
        assert_eq!(looks(&c, &plain, x, y), "forest");
        assert_eq!(looks(&c, &scene, x, y), "burning");
    }
    // Up and down move through the targets, as left and right do.
    step(&mut s, &mut c, &[Action::CursorDown]);
    assert_eq!(targeting(&s).target(), on_unit(4));
    assert_eq!(targeting(&s).forecast().unwrap().preview.active, None);
    step(&mut s, &mut c, &[Action::CursorUp]);
    assert_eq!(targeting(&s).target(), on_unit(7));
    assert_eq!(targeting(&s).forecast().unwrap().preview.active, None);
    // Confirm casts: the combat plays, a use is spent, the mage has acted.
    step(&mut s, &mut c, &[Action::Confirm]);
    assert!(matches!(s.mode(), Mode::Combat(_)), "{:?}", s.mode());
    assert_eq!(uses(s.state(), "fire"), 9);
    assert!(s.state().unit(MAGE).unwrap().acted);
    assert!(s.state().unit(ELEMENTAL).is_none_or(|u| u.hp < u.stats.hp));
}

#[test]
fn an_active_chosen_in_the_list_is_cast_with_the_spell() {
    let mut c = ctx();
    let state = field(&c, 0);
    // `Fire + Overcast`, the line after `Fire`.
    let mut s = casting_with(&mut c, state, 0, Some("overcast"));
    let cmd = targeting(&s).command();
    assert_eq!(
        cmd,
        Command::act(
            MAGE,
            p(0, 4),
            UnitAction::Cast {
                spell: sid("fire"),
                target: on_unit(7),
                active: Some(SkillId::new("overcast")),
            }
        )
    );
    // With an active the spell is cast at enemies only: no tiles to step
    // onto, and the active stays on the next enemy.
    assert_eq!(targeting(&s).targets(), [on_unit(7), on_unit(4)]);
    assert_eq!(s.help(&c), "arrows next target · f cast · d back");
    let active = |s: &BattleScreen| targeting(s).forecast().unwrap().preview.active.clone();
    step(&mut s, &mut c, &[Action::CursorRight]);
    assert_eq!(targeting(&s).target(), on_unit(4));
    assert_eq!(active(&s), Some(SkillId::new("overcast")));
    step(&mut s, &mut c, &[Action::CursorDown]);
    assert_eq!(targeting(&s).target(), on_unit(7));
    assert_eq!(active(&s), Some(SkillId::new("overcast")));
    // The forecast names the active.
    assert!(shows(&render(&s, &c), "Overcast"));
    // Cancel goes back to the spell list, on that line.
    let mut back = casting_with(&mut c, s.state().clone(), 0, Some("overcast"));
    step(&mut back, &mut c, &[Action::Cancel]);
    let Mode::List { menu, .. } = back.mode() else {
        panic!("{:?}", back.mode());
    };
    let choices = menu.spells();
    assert_eq!(choices[menu.focus()].active, Some(SkillId::new("overcast")));
    // Overcast costs an extra use.
    step(&mut s, &mut c, &[Action::Confirm]);
    assert_eq!(uses(s.state(), "fire"), 8);
}

/// Ticket 0442 (Nick): a spell active is a line of the spell list after its
/// spell, not a list beside the forecast.
#[test]
fn each_spell_active_is_a_line_after_its_attack_spell() {
    let mut c = ctx();
    let plain = field(&c, 0);
    // The mage also knows the Mystic's Siphon.
    let mut units = plain.units().to_vec();
    units[7].learned_skills.insert(SkillId::new("siphon"));
    let rout = Objective::Rout { turn_limit: None };
    let state = battle_with(&c, plain.map().clone(), units, rout);
    let choices = spell_choices(&state, MAGE, p(0, 4));
    let lines: Vec<(&str, Option<&str>)> = choices
        .iter()
        .map(|c| (c.spell.0.as_str(), c.active.as_ref().map(|a| a.0.as_str())))
        .collect();
    // Heal is no attack: it has no line with an active.
    assert_eq!(
        lines,
        [
            ("fire", None),
            ("fire", Some("overcast")),
            ("fire", Some("siphon")),
            ("frost", None),
            ("frost", Some("overcast")),
            ("frost", Some("siphon")),
            ("heal", None),
        ]
    );
    // An active reaches the enemies its spell does, never a tile.
    assert_eq!(choices[1].targets, [on_unit(7), on_unit(4)]);
    assert!(choices[0].targets.len() > 2);
    assert!(choices.iter().all(|c| c.blocked.is_none()));
    let menu = spell_menu(&state, Words::ENGLISH, MAGE, &choices);
    let labels: Vec<&str> = menu
        .items()
        .iter()
        .map(|i| crate::widgets::menu::text_of(&i.label))
        .collect();
    assert_eq!(
        labels[..3],
        [
            "Fire   10/10  Mt5 Hit90 Rng1-2",
            "Fire + Overcast",
            "Fire + Siphon",
        ]
    );
    let cost = |i: usize| menu.items()[i].suffix.clone();
    assert_eq!(cost(0), None);
    assert_eq!(cost(1), Some((" +1 use".to_owned(), SuffixKind::Aside)));
    // It opens on the equipped spell's plain line.
    assert_eq!(menu.focus(), 0);
    // `Fire + Siphon` casts Fire with Siphon.
    let s = casting_with(&mut c, state, 0, Some("siphon"));
    let with_siphon = UnitAction::Cast {
        spell: sid("fire"),
        target: on_unit(7),
        active: Some(SkillId::new("siphon")),
    };
    assert_eq!(
        targeting(&s).command(),
        Command::act(MAGE, p(0, 4), with_siphon)
    );
}

/// Ticket 0442: a spell active that can't be paid for is dimmed, with the
/// reason after it, and can't be chosen.
#[test]
fn an_active_the_spell_cant_pay_for_is_dimmed_with_the_reason() {
    let mut c = ctx();
    // One use of Fire left: enough to cast it, not for Overcast's extra one.
    c.game
        .content
        .spells
        .spells
        .get_mut(&sid("fire"))
        .unwrap()
        .uses = 1;
    let state = field(&c, 0);
    let choices = spell_choices(&state, MAGE, p(0, 4));
    assert_eq!(choices[1].active, Some(SkillId::new("overcast")));
    assert_eq!(choices[1].targets, [] as [trpg_core::CastTarget; 0]);
    assert!(choices[1].blocked.is_some());
    assert_ne!(choices[0].targets, [] as [trpg_core::CastTarget; 0]);
    let menu = spell_menu(&state, Words::ENGLISH, MAGE, &choices);
    assert!(menu.items()[0].enabled);
    assert!(!menu.items()[1].enabled);
    assert_eq!(
        menu.items()[1].suffix,
        Some((" 1 uses left".to_owned(), SuffixKind::Warning))
    );
    // On screen; Down from Fire stops on it (0453), where Confirm does
    // nothing, and one more Down is Frost.
    let mut s = spell_list(&mut c, state);
    assert!(shows(&render(&s, &c), "1 uses left"));
    step(&mut s, &mut c, &[Action::CursorDown, Action::Confirm]);
    assert!(matches!(s.mode(), Mode::List { .. }), "{:?}", s.mode());
    step(&mut s, &mut c, &[Action::CursorDown, Action::Confirm]);
    assert_eq!(targeting(&s).spell(), &sid("frost"));
    // Chosen anyway, it has nothing to be cast on.
    let Mode::List { sel, menu } = spell_list(&mut c, s.state().clone()).mode().clone() else {
        unreachable!()
    };
    let choices = menu.spells();
    assert_eq!(
        CastTargeting::new(s.state(), sel, menu, choices[1].clone()),
        None
    );
}

/// The forecast panel's text and colours, with the affinity marker.
fn forecast_snapshot(c: &mut Ctx, state: BattleState, line: usize) -> String {
    let s = casting(c, state, line);
    assert_eq!(targeting(&s).target(), on_unit(7));
    snap(&render(&s, c), c, SIDE_PANEL)
}

/// Ticket 0489: Fire on a target Weak to it is effective, but not by a
/// weapon kind's trait: no Weapon kinds tip, no note.
#[test]
fn fire_on_a_weak_target_is_not_a_weapon_kinds_effect() {
    let mut c = ctx();
    let state = field(&c, 0);
    let s = casting(&mut c, state, 0);
    let t = targeting(&s).forecast().expect("a forecast");
    assert!(t.preview.forecast.attacker.effective);
    assert_eq!(super::forecast::kind_effects(s.state(), t), []);
    assert!(!s.triggers_now().contains(&TipTrigger::FirstEffective));
    assert!(!forecast_of(&s, &c).notes.iter().any(|n| n.contains(" vs ")));
}

#[test]
fn forecast_of_fire_on_a_weak_target_snapshot() {
    let mut c = ctx();
    let state = field(&c, 0);
    assert_snapshot!(forecast_snapshot(&mut c, state, 0));
}

#[test]
fn forecast_of_frost_on_an_absorbing_target_snapshot() {
    let mut c = ctx();
    let state = field(&c, 0);
    let s = casting(&mut c, state, 1);
    // Frost's targets list its tiles first, but aiming opens on the elemental.
    assert_eq!(targeting(&s).target(), on_unit(7));
    let t = targeting(&s).forecast().unwrap();
    let healed = t.preview.forecast.attacker.damage;
    assert_eq!(t.preview.forecast.attacker.affinity, Some(Affinity::Absorb));
    let marker = forecast_of(&s, &c).sides[0].affinity.clone();
    assert_eq!(marker, Some(format!("heals {healed}")));
    assert_snapshot!(snap(&render(&s, &c), &c, SIDE_PANEL));
}

#[test]
fn forecast_of_fire_on_a_resisting_target_snapshot() {
    let mut c = ctx();
    // No class resists yet: the elemental resists Fire here.
    let class = ClassId("frost_elemental".into());
    c.game
        .content
        .classes
        .classes
        .get_mut(&class)
        .unwrap()
        .affinities = vec![(Element::Fire, Affinity::Resist)];
    let state = field(&c, 0);
    let s = casting(&mut c, state, 0);
    let t = targeting(&s).forecast().unwrap();
    assert_eq!(t.preview.forecast.attacker.affinity, Some(Affinity::Resist));
    let shown = forecast_of(&s, &c);
    assert_eq!(shown.sides[0].affinity.as_deref(), Some("(resist)"));
    assert!(!shown.strikes[0].effective);
    assert_snapshot!(snap(&render(&s, &c), &c, SIDE_PANEL));
}

// ---- Casting on a tile -----------------------------------------------------------

#[test]
fn one_cursor_steps_through_enemies_and_tiles_both_ways() {
    let mut c = ctx();
    let state = field(&c, 0);
    let mut s = casting(&mut c, state, 0);
    let mut visit = |a: Action| {
        step(&mut s, &mut c, &[a]);
        (targeting(&s).target(), s.cursor().pos)
    };
    assert_eq!(visit(Action::CursorRight), (on_unit(4), p(2, 4)));
    assert_eq!(visit(Action::NextUnit), (on_tile(1, 5), p(1, 5)));
    // On a tile, up and down step through the targets too.
    assert_eq!(visit(Action::CursorDown), (on_tile(0, 6), p(0, 6)));
    // Round to the first: the sea Fire would make steam of.
    assert_eq!(visit(Action::CursorDown), (on_tile(0, 2), p(0, 2)));
    assert_eq!(visit(Action::PrevUnit), (on_tile(0, 6), p(0, 6)));
    assert_eq!(visit(Action::CursorUp), (on_tile(1, 5), p(1, 5)));
    assert_eq!(visit(Action::CursorLeft), (on_unit(4), p(2, 4)));
    // Other keys do nothing.
    assert_eq!(visit(Action::Info), (on_unit(4), p(2, 4)));
    assert_eq!(visit(Action::EndTurn), (on_unit(4), p(2, 4)));
}

#[test]
fn a_tile_shows_what_it_becomes_and_is_picked_on_the_map() {
    let mut c = ctx();
    let state = field(&c, 0);
    let mut s = casting(&mut c, state, 0);
    step(&mut s, &mut c, &[Action::NextUnit, Action::NextUnit]);
    assert_eq!(targeting(&s).target(), on_tile(1, 5));
    let line = targeting(&s).preview(s.state(), Words::ENGLISH);
    assert_eq!(line.as_deref(), Some("Forest → Burning (1 round)"));
    assert_eq!(s.help(&c), "arrows next target · f cast · d back");
    // A pick on the map: the Select key's, once it has a key.
    assert!(s.mode().picks_on_map());
    let buf = render(&s, &c);
    assert_eq!(
        text(&buf, 1, MESSAGE_ROW.y, 40),
        "Forest → Burning (1 round)"
    );
    // The side panel is the hover panel again, on the tile.
    assert!(shows(&buf, "Forest"));
    assert!(s.view(&c).forecast.is_none());
    // The tiles it can burn are shown burning.
    let scene = s.scene(&c);
    assert_eq!(looks(&c, &scene, 1, 5), "burning");
    assert_eq!(looks(&c, &scene, 0, 6), "burning");
    let changes = targeting(&s).tile_changes(s.state());
    let burning = c.game.content.terrain.display.id_of("burning").unwrap();
    assert_eq!(changes, [(p(1, 5), burning), (p(0, 6), burning)]);
    let (map, message) = (snap(&buf, &c, MAP_VIEW), snap(&buf, &c, MESSAGE_ROW));
    assert_snapshot!(format!(
        "{map}
=== message ===
{message}"
    ));
}

#[test]
fn frost_names_the_ice_and_heal_changes_no_tile() {
    let mut c = ctx();
    let state = field(&c, 18);
    let mut s = casting(&mut c, state.clone(), 1);
    // It opens on an enemy, where the forecast says it all: no line.
    assert_eq!(targeting(&s).target(), on_unit(7));
    let preview = |s: &BattleScreen| targeting(s).preview(s.state(), Words::ENGLISH);
    assert_eq!(preview(&s), None);
    step(&mut s, &mut c, &[Action::CursorLeft, Action::CursorLeft]);
    assert_eq!(targeting(&s).target(), on_tile(0, 2));
    assert_eq!(preview(&s).as_deref(), Some("Sea → Ice"));
    let ice = c.game.content.terrain.display.id_of("ice").unwrap();
    assert_eq!(
        targeting(&s).tile_changes(s.state()),
        [(p(0, 2), ice), (p(1, 3), ice)]
    );
    let scene = s.scene(&c);
    assert_eq!(looks(&c, &scene, 0, 2), "ice");
    assert_eq!(looks(&c, &scene, 1, 3), "ice");
    step(&mut s, &mut c, &[Action::CursorRight]);
    assert_eq!(preview(&s).as_deref(), Some("Water → Ice"));
    let heal = casting(&mut c, state, 2);
    assert_eq!(
        targeting(&heal).tile_changes(heal.state()),
        [] as [(trpg_core::Pos, trpg_core::TerrainId); 0]
    );
    assert!(targeting(&heal).forecast().is_none());
}

#[test]
fn casting_fire_on_a_forest_sets_it_burning_with_a_flash() {
    let mut c = ctx();
    let state = field(&c, 0);
    let mut s = casting(&mut c, state, 0);
    step(&mut s, &mut c, &[Action::NextUnit, Action::NextUnit]);
    assert_eq!(terrain(&c, s.state(), 1, 5), "forest");
    step(&mut s, &mut c, &[Action::Confirm]);
    assert_eq!(s.mode(), &Mode::default());
    assert_eq!(terrain(&c, s.state(), 1, 5), "burning");
    assert_eq!(uses(s.state(), "fire"), 9);
    let mage = s.state().unit(MAGE).unwrap();
    assert!(mage.acted);
    assert_eq!(mage.loadout.equipped, Some(Equipped::Spell(sid("fire"))));
    // The tile flashes, fading out over the flash time.
    assert_eq!(
        s.flashes(),
        [TerrainFlash {
            pos: p(1, 5),
            t: 0.0
        }]
    );
    let scene = s.scene(&c);
    assert_eq!(looks(&c, &scene, 1, 5), "burning");
    assert_eq!(flashes(&scene, 1, 5), [1.0]);
    // The other forest is a forest again.
    assert_eq!(looks(&c, &scene, 0, 6), "forest");
    assert_eq!(flashes(&scene, 0, 6), [] as [f32; 0]);
    wait(&mut s, &mut c, TERRAIN_FLASH_S / 2.0);
    let [half] = flashes(&s.scene(&c), 1, 5)[..] else {
        panic!("{:?}", s.flashes());
    };
    assert!((half - 0.5).abs() < 1e-6, "{half}");
    wait(&mut s, &mut c, TERRAIN_FLASH_S / 2.0);
    assert_eq!(s.flashes(), []);
    let scene = s.scene(&c);
    assert_eq!(looks(&c, &scene, 1, 5), "burning");
    assert_eq!(flashes(&scene, 1, 5), [] as [f32; 0]);
}

#[test]
fn a_flash_fades_from_full_strength_to_nothing() {
    let at = |t| TerrainFlash { pos: p(0, 0), t }.strength();
    assert!((at(0.0) - 1.0).abs() < 1e-6);
    assert!((at(TERRAIN_FLASH_S / 4.0) - 0.75).abs() < 1e-6);
    assert!(at(TERRAIN_FLASH_S).abs() < 1e-6);
    assert!(at(TERRAIN_FLASH_S * 3.0).abs() < 1e-6);
    assert!((TERRAIN_FLASH_S - 0.4).abs() < f32::EPSILON);
    // A flash off the view draws nothing (and nothing breaks).
    let c = ctx();
    let mut s = BattleScreen::new(field(&c, 0));
    let before = render(&s, &c);
    s.effects.flashes.push(TerrainFlash {
        pos: p(500, 500),
        t: 0.0,
    });
    assert_eq!(
        render(&s, &c).to_snapshot(&c.palette),
        before.to_snapshot(&c.palette)
    );
}

/// Ends the phase of `s` until the player's next one starts.
fn next_turn(s: &mut BattleState) {
    for _ in 0..3 {
        s.apply(&Command::EndPhase).unwrap();
        if s.phase() == Phase::Player {
            return;
        }
    }
    panic!("the player phase never came back");
}

#[test]
fn burning_burnt_and_ice_tiles_snapshot() {
    let c = ctx();
    let mut state = field(&c, 0);
    let mut cast_on = |spell: &str, x, y| {
        let cmd = Command::act(MAGE, p(0, 4), cast(&sid(spell), on_tile(x, y)));
        state.apply(&cmd).unwrap();
        next_turn(&mut state);
    };
    // Turn 1: a forest burns, and is burnt by turn 2. Turn 2: the water
    // freezes, for good. Turn 3: the other forest burns.
    cast_on("fire", 1, 5);
    cast_on("frost", 1, 3);
    let burn = Command::act(MAGE, p(0, 4), cast(&sid("fire"), on_tile(0, 6)));
    state.apply(&burn).unwrap();
    assert_eq!(
        [(1, 5), (1, 3), (0, 6)].map(|(x, y)| terrain(&c, &state, x, y)),
        ["burnt", "ice", "burning"]
    );
    let s = BattleScreen::new(state);
    let scene = s.scene(&c);
    assert_eq!(looks(&c, &scene, 1, 5), "burnt");
    assert_eq!(looks(&c, &scene, 1, 3), "ice");
    assert_eq!(looks(&c, &scene, 0, 6), "burning");
    assert_snapshot!(snap(&render(&s, &c), &c, MAP_VIEW));
}

#[test]
fn a_fire_burning_out_flashes_too() {
    let mut c = ctx();
    let state = field(&c, 0);
    let mut s = casting(&mut c, state, 0);
    step(
        &mut s,
        &mut c,
        &[Action::NextUnit, Action::NextUnit, Action::Confirm],
    );
    wait(&mut s, &mut c, 1.0);
    assert_eq!(s.flashes(), []);
    // The enemy's phase passes; the fire burns out as the player's starts.
    s.apply(&Command::EndPhase);
    through_ai_phases(&mut s, &mut c, 0.01);
    assert_eq!(s.state().phase(), Phase::Player);
    assert_eq!(terrain(&c, s.state(), 1, 5), "burnt");
    let flashing: Vec<Pos> = s.flashes().iter().map(|f| f.pos).collect();
    assert_eq!(flashing, [p(1, 5)]);
}

/// The field with a brigand (unit 99, `hp` HP) due on turn 1 on the forest
/// at (1, 5), which the mage set burning that turn: the battle just before
/// the enemy's phase ends, when the fire burns out under it.
fn burning_arrival(c: &Ctx, hp: StatValue) -> BattleState {
    let (map, mut units) = quick_units(c);
    units[7].pos = p(0, 4);
    let mut late = units[3].clone();
    late.id = UnitId(99);
    late.pos = p(1, 5);
    late.hp = hp;
    let (mut state, _) = BattleState::new(BattleSetup {
        reinforcements: vec![Reinforcement {
            turn: 1,
            unit: late,
        }],
        ..setup(c, map, units, Objective::Rout { turn_limit: None })
    });
    let burn = Command::act(MAGE, p(0, 4), cast(&sid("fire"), on_tile(1, 5)));
    state.apply(&burn).unwrap();
    // It arrives on the fire anyway.
    state.apply(&Command::EndPhase).unwrap();
    assert_eq!(state.phase(), Phase::Enemy);
    assert_eq!(state.unit(UnitId(99)).unwrap().pos, p(1, 5));
    state
}

#[test]
fn a_fire_burning_out_under_a_unit_shows_the_damage() {
    let mut c = ctx();
    let mut s = BattleScreen::new(burning_arrival(&c, 12));
    assert_eq!(s.popups(), []);
    // Nobody acts: the fire burns out as the player's phase starts.
    s.apply(&Command::EndPhase);
    assert_eq!(s.state().phase(), Phase::Player);
    assert_eq!(terrain(&c, s.state(), 1, 5), "burnt");
    assert_eq!(s.state().unit(UnitId(99)).unwrap().hp, 7);
    let [popup] = s.popups() else {
        panic!("{:?}", s.popups());
    };
    assert_eq!((popup.pos, popup.amount), (p(1, 5), 5));
    assert_eq!((popup.kind, popup.t), (PopupKind::Burn, 0.0));
    assert_eq!(popup.text(), "-5");
    // It waits while the phase banner is up (which covers it here).
    assert!(s.banner().is_some());
    wait(&mut s, &mut c, TIMINGS.heal_popup);
    assert!(s.banner().is_some());
    let waiting = HealPopup {
        pos: p(1, 5),
        amount: 5,
        kind: PopupKind::Burn,
        t: 0.0,
    };
    assert_eq!(s.popups(), [waiting]);
    step(&mut s, &mut c, &[Action::Confirm]);
    assert!(s.banner().is_none());
    // A `-5` in the low-HP colour, over the unit.
    let (x, y) = tile_cell(&s, &c, p(1, 5)).expect("in view");
    let buf = render(&s, &c);
    assert_eq!(text(&buf, x, y - 1, 2), "-5");
    assert_eq!(buf.get(x, y - 1).unwrap().fg, c.palette.get(UiColor::HpLow));
    // It goes after the same time as a heal's.
    wait(&mut s, &mut c, TIMINGS.heal_popup / 2.0);
    assert_eq!(s.popups().len(), 1, "still up after half its time");
    wait(&mut s, &mut c, TIMINGS.heal_popup / 2.0);
    assert!(s.popups().is_empty(), "gone once its time is up");
    assert_ne!(text(&render(&s, &c), x, y - 1, 2), "-5");
}

#[test]
fn a_fire_that_burns_nothing_off_shows_no_popup() {
    // At 1 HP the fire takes nothing (never below 1).
    let c = ctx();
    let mut s = BattleScreen::new(burning_arrival(&c, 1));
    s.apply(&Command::EndPhase);
    assert_eq!(terrain(&c, s.state(), 1, 5), "burnt");
    assert_eq!(s.state().unit(UnitId(99)).unwrap().hp, 1);
    assert_eq!(s.popups(), []);
}

#[test]
fn a_heal_popup_reads_plus_in_the_high_hp_colour() {
    let heal = HealPopup {
        pos: p(0, 0),
        amount: 10,
        kind: PopupKind::Heal,
        t: 0.0,
    };
    assert_eq!(heal.text(), "+10");
}

// ---- Healing ---------------------------------------------------------------------

#[test]
fn heal_previews_the_hp_and_restores_it_with_a_popup() {
    let mut c = ctx();
    let state = field(&c, 18);
    let mut s = casting(&mut c, state, 2);
    assert_eq!(targeting(&s).target(), on_unit(2));
    assert_eq!(s.cursor().pos, p(0, 5));
    assert!(targeting(&s).forecast().is_none());
    // Heal 10 + Mag 6 (`magic.md`): 2 → 18.
    let line = targeting(&s).preview(s.state(), Words::ENGLISH);
    assert_eq!(line.as_deref(), Some("Heal on Test Knight: HP 2 → 18"));
    assert_eq!(s.help(&c), "arrows next target · f cast · d back");
    assert!(s.mode().picks_on_map());
    let buf = render(&s, &c);
    assert_eq!(
        text(&buf, 1, MESSAGE_ROW.y, 40),
        "Heal on Test Knight: HP 2 → 18"
    );
    // The ally is tinted as a heal target.
    let plain = BattleScreen::new(s.state().clone()).scene(&c);
    assert_eq!(
        plain.tints_at(p(0, 5)),
        [] as [shuyi_ui::grid::RangeName; 0]
    );
    assert_eq!(s.scene(&c).tints_at(p(0, 5)), [range::HEAL]);
    step(&mut s, &mut c, &[Action::Confirm]);
    let state = s.state();
    assert_eq!(state.unit(UnitId(2)).unwrap().hp, 18);
    assert_eq!(uses(state, "heal"), 7);
    assert!(state.unit(MAGE).unwrap().acted);
    assert!(!state.unit(UnitId(2)).unwrap().acted);
    assert_eq!(
        s.popups(),
        [HealPopup {
            pos: p(0, 5),
            amount: 16,
            kind: PopupKind::Heal,
            t: 0.0
        }]
    );
    // Capped at what is missing.
    let state = field(&c, 3);
    let capped = casting(&mut c, state, 2);
    let line = targeting(&capped).preview(capped.state(), Words::ENGLISH);
    assert_eq!(line.as_deref(), Some("Heal on Test Knight: HP 17 → 20"));
}

// ---- Cancelling ------------------------------------------------------------------

#[test]
fn cancelling_at_each_level_leaves_the_battle_unchanged() {
    let mut c = ctx();
    let before = field(&c, 18);
    for line in 0..3 {
        let mut s = casting(&mut c, before.clone(), line);
        step(&mut s, &mut c, &[Action::NextUnit]);
        // Back to the spell list, on the spell, the cursor on the mage.
        step(&mut s, &mut c, &[Action::Cancel]);
        let Mode::List { menu, .. } = s.mode() else {
            panic!("{:?}", s.mode());
        };
        let choices = menu.spells();
        assert_eq!(choices[menu.focus()], plain(choices.clone())[line]);
        assert_eq!(s.cursor().pos, p(0, 4));
        // Back to the action menu, on Magic.
        step(&mut s, &mut c, &[Action::Cancel]);
        let Mode::ActionMenu { menu, .. } = s.mode() else {
            panic!("{:?}", s.mode());
        };
        let entries = menu.values();
        assert_eq!(entries[menu.focus()], MenuEntry::Magic);
        // Back to the selection, then to browsing.
        step(&mut s, &mut c, &[Action::Cancel]);
        assert!(matches!(s.mode(), Mode::Selected(_)), "{:?}", s.mode());
        step(&mut s, &mut c, &[Action::Cancel]);
        assert_eq!(s.mode(), &Mode::default());
        assert_eq!(s.state(), &before);
        assert_eq!(s.history().len(), 0);
        assert_eq!(s.flashes(), []);
    }
}

#[test]
fn the_menus_sound_like_the_others() {
    let c = ctx();
    let s = field(&c, 0);
    let sel = Selection::new(&s, MAGE).unwrap();
    let action_menu = open_menu(sel.clone(), &s);
    let choices = spell_choices(&s, MAGE, p(0, 4));
    let menu = spell_menu(&s, Words::ENGLISH, MAGE, &choices);
    let list = Mode::List {
        sel: sel.clone(),
        menu: menu.clone(),
    };
    let t = CastTargeting::new(&s, sel.clone(), menu.clone(), choices[0].clone()).unwrap();
    let aim = Mode::CastTarget(Box::new(t));
    // Any key that goes deeper sounds as Select, back out as Cancel.
    let sound = |from: &Mode, to: &Mode| step_sound(Action::Info, from, to, &Effect::None);
    assert_eq!(sound(&action_menu, &list), Some(MenuSound::Select));
    assert_eq!(sound(&list, &aim), Some(MenuSound::Select));
    assert_eq!(sound(&aim, &list), Some(MenuSound::Cancel));
    assert_eq!(sound(&list, &action_menu), Some(MenuSound::Cancel));
    // A list without targets can't be aimed.
    let mut none = choices[0].clone();
    none.targets.clear();
    assert_eq!(CastTargeting::new(&s, sel, menu, none), None);
}

#[test]
fn aiming_a_spell_starts_on_an_enemy_not_a_tile() {
    let c = ctx();
    let s = field(&c, 18);
    let sel = Selection::new(&s, MAGE).unwrap();
    let choices = spell_choices(&s, MAGE, p(0, 4));
    let menu = spell_menu(&s, Words::ENGLISH, MAGE, &choices);
    let frost = choices
        .iter()
        .find(|c| c.spell == sid("frost") && c.active.is_none())
        .unwrap()
        .clone();
    // Frost lists the sea and the water before the enemies.
    assert_eq!(
        frost.targets,
        [on_tile(0, 2), on_tile(1, 3), on_unit(7), on_unit(4)]
    );
    let open = |sel: Selection, choice: SpellChoice| {
        CastTargeting::new(&s, sel, menu.clone(), choice).unwrap()
    };
    // The first enemy in reading order, not the first tile.
    let t = open(sel.clone(), frost.clone());
    assert_eq!((t.index, t.target()), (2, on_unit(7)));
    // The enemy the path was aimed at, if the spell reaches it.
    let mut aimed = sel.clone();
    aimed.target = Some(UnitId(4));
    let t = open(aimed, frost.clone());
    assert_eq!((t.index, t.target()), (3, on_unit(4)));
    // Up/down still step through every target, tiles too.
    let mut t = open(sel.clone(), frost.clone());
    t.cycle(true, &s);
    t.cycle(true, &s);
    assert_eq!(t.target(), on_tile(0, 2));
    // No enemy in reach: the first tile.
    let mut tiles = frost;
    tiles.targets.retain(|t| matches!(t, CastTarget::Tile(_)));
    let t = open(sel, tiles);
    assert_eq!((t.index, t.target()), (0, on_tile(0, 2)));
}

// ---- Equip and the info screen ---------------------------------------------------

#[test]
fn the_equip_menu_lists_attack_spells_after_the_weapons() {
    let mut c = ctx();
    let state = field(&c, 0);
    let choices = equip_choices(&state, MAGE);
    let listed: Vec<(Equipped, bool)> =
        choices.iter().map(|c| (c.what.clone(), c.usable)).collect();
    // Fire and Frost; Heal is no attack.
    assert_eq!(
        listed,
        [
            (Equipped::Spell(sid("fire")), true),
            (Equipped::Spell(sid("frost")), true)
        ]
    );
    assert!(can_equip(&choices));
    let menu = equip_menu(&state, Words::ENGLISH, MAGE, &choices);
    let lines: Vec<&str> = menu
        .items()
        .iter()
        .map(|i| crate::widgets::menu::text_of(&i.label))
        .collect();
    assert_eq!(
        lines,
        [
            "* Fire   Mt 5 Hit 90 Crit 0 Wt 0 Rng1-2 10/10",
            "  Frost  Mt 4 Hit 95 Crit 0 Wt 0 Rng1-2 10/10",
        ]
    );
    assert_eq!(menu.focus(), 0);
    assert!(menu.items().iter().all(|i| i.suffix.is_none()));
    // Choosing Frost equips it, for free: the action menu is back on Equip.
    let mut s = mage_menu(&mut c, state);
    choose(&mut s, &mut c, MenuEntry::Equip);
    step(&mut s, &mut c, &[Action::CursorDown, Action::Confirm]);
    let mage = s.state().unit(MAGE).unwrap();
    assert_eq!(mage.loadout.equipped, Some(Equipped::Spell(sid("frost"))));
    assert!(!mage.acted);
    let Mode::ActionMenu { menu, .. } = s.mode() else {
        panic!("{:?}", s.mode());
    };
    let entries = menu.values();
    assert_eq!(entries[menu.focus()], MenuEntry::Equip);
    // Now Frost is marked and focused.
    let again = equip_choices(s.state(), MAGE);
    let menu = equip_menu(s.state(), Words::ENGLISH, MAGE, &again);
    assert_eq!(menu.focus(), 1);
    assert!(crate::widgets::menu::text_of(&menu.items()[1].label).starts_with("* Frost"));
    assert!(crate::widgets::menu::text_of(&menu.items()[0].label).starts_with("  Fire"));
}

#[test]
fn the_equip_menu_pads_names_and_dims_a_spell_out_of_uses() {
    let c = ctx();
    let (map, mut units) = quick_units(&c);
    // The mage with the lord's iron sword in its first slot.
    units[7].loadout.weapons[0] = units[0].loadout.weapons[0].clone();
    units[7]
        .weapon_ranks
        .insert(trpg_core::WeaponKind::Sword, trpg_core::WeaponRank::E);
    let rout = Objective::Rout { turn_limit: None };
    let state = battle_with(&c, map, units, rout);
    let choices = equip_choices(&state, MAGE);
    let listed: Vec<Equipped> = choices.iter().map(|c| c.what.clone()).collect();
    assert_eq!(
        listed,
        [
            Equipped::Weapon(0),
            Equipped::Spell(sid("fire")),
            Equipped::Spell(sid("frost"))
        ]
    );
    let menu = equip_menu(&state, Words::ENGLISH, MAGE, &choices);
    let lines: Vec<&str> = menu
        .items()
        .iter()
        .map(|i| crate::widgets::menu::text_of(&i.label))
        .collect();
    // Names are padded to the longest, the sword's; Fire is still what it
    // has equipped, so the list opens there.
    assert_eq!(
        lines,
        [
            "  Iron Sword  Mt 5 Hit 90 Crit 0 Wt 2 Rng1 20/20",
            "* Fire        Mt 5 Hit 90 Crit 0 Wt 0 Rng1-2 10/10",
            "  Frost       Mt 4 Hit 95 Crit 0 Wt 0 Rng1-2 10/10",
        ]
    );
    assert_eq!(menu.focus(), 1);
    // A unit that isn't there has no lines to show.
    let ghost = equip_menu(&state, Words::ENGLISH, UnitId(99), &choices);
    assert!(
        ghost
            .items()
            .iter()
            .all(|i| crate::widgets::menu::text_of(&i.label).is_empty())
    );
    assert_eq!(
        equip_choices(&state, UnitId(99)),
        [] as [crate::screens::battle::items::EquipChoice; 0]
    );
    // Fire with a single use, spent on the forest: dimmed in both lists,
    // and with Frost alone there is nothing to choose in Equip.
    let mut c = ctx();
    c.game
        .content
        .spells
        .spells
        .get_mut(&sid("fire"))
        .unwrap()
        .uses = 1;
    let mut state = field(&c, 0);
    assert!(can_equip(&equip_choices(&state, MAGE)));
    let burn = Command::act(MAGE, p(0, 4), cast(&sid("fire"), on_tile(1, 5)));
    state.apply(&burn).unwrap();
    next_turn(&mut state);
    assert_eq!(uses(&state, "fire"), 0);
    let choices = equip_choices(&state, MAGE);
    let usable: Vec<bool> = choices.iter().map(|c| c.usable).collect();
    assert_eq!(usable, [false, true]);
    assert!(!can_equip(&choices));
    let menu = equip_menu(&state, Words::ENGLISH, MAGE, &choices);
    assert_eq!(
        crate::widgets::menu::text_of(&menu.items()[0].label),
        "* Fire   Mt 5 Hit 90 Crit 0 Wt 0 Rng1-2  0/1"
    );
    assert!(!menu.items()[0].enabled);
    let spells = plain_choices(&state, MAGE, p(0, 4));
    assert_eq!(spells[0].targets, [] as [trpg_core::CastTarget; 0]);
    let list = spell_menu(&state, Words::ENGLISH, MAGE, &spells);
    assert_eq!(
        crate::widgets::menu::text_of(&list.items()[0].label),
        "Fire    0/1   Mt5 Hit90 Rng1-2"
    );
    assert!(!list.items()[0].enabled);
    assert_eq!(list.focus(), 1, "the equipped spell can't be cast");
}

#[test]
fn the_info_screen_marks_the_equipped_spell_and_lists_affinities() {
    let mut c = ctx();
    let mut s = BattleScreen::new(field(&c, 0));
    s.cursor.jump(p(0, 4));
    step(&mut s, &mut c, &[Action::Info]);
    let spells = |v: &InfoView| -> Vec<(String, bool, u8, u8)> {
        let spells = v.spells.iter();
        spells
            .map(|s| (s.name.clone(), s.equipped, s.left, s.uses))
            .collect()
    };
    // Fire is equipped; every spell shows its uses.
    let shown = spells(&info_of(&s, &c));
    assert!(shown.contains(&("Fire".into(), true, 10, 10)), "{shown:?}");
    assert!(shown.iter().any(|s| s.0 == "Frost" && !s.1), "{shown:?}");
    assert!(
        shown.iter().any(|s| s.0 == "Heal" && (s.2, s.3) == (8, 8)),
        "{shown:?}"
    );
    // A mage has no affinities: no heading.
    assert_eq!(
        info_of(&s, &c).affinities,
        [] as [(std::string::String, std::string::String); 0]
    );
    // The elemental: its affinities, under its (empty) weapon ranks.
    s.cursor.jump(p(1, 4));
    step(&mut s, &mut c, &[Action::Cancel]);
    s.cursor.jump(p(1, 4));
    step(&mut s, &mut c, &[Action::Info]);
    let elemental = info_of(&s, &c);
    assert!(
        elemental.class_level.starts_with("Frost Elemental"),
        "{elemental:?}"
    );
    assert_eq!(elemental.affinities_title, "Affinities");
    let pair = |a: &str, b: &str| (a.to_owned(), b.to_owned());
    assert!(elemental.affinities.contains(&pair("Ice", "Absorb")));
    assert!(elemental.affinities.contains(&pair("Fire", "Weak")));
    let frost = spells(&elemental);
    assert!(frost.iter().any(|s| s.0 == "Frost" && s.1), "{frost:?}");
    // The info screen covers the screen: all of it but the help bar (1290).
    assert_snapshot!(snap(&render(&s, &c), &c, ABOVE_HELP_BAR));
}

// ---- Harness: the whole flow with the default keys --------------------------------

/// The terrain the harness's battle map shows on `(x, y)`.
fn shown_tile(h: &Harness, x: i32, y: i32) -> String {
    let c = h.game().ctx();
    looks(c, &h.map_scene().unwrap(), x, y)
}

#[test]
fn harness_fire_on_a_forest_burns_it_and_it_is_burnt_next_turn() {
    let c = ctx();
    let quick = quick_battle(&c.game.content).unwrap();
    let mut h = Harness::with_screen(Box::new(BattleScreen::new(quick)));
    // The cursor starts on the lord: down to the mage, select it, stay.
    h.keys("Down f f");
    // Up from Wait past Equip to Magic (Item is dimmed: nobody is hurt);
    // Fire; the forest at (1, 6) is its one target.
    h.keys("Up Up f f");
    assert!(shows(h.game().buffer(), "Forest → Burning (1 round)"));
    assert_eq!(shown_tile(&h, 1, 6), "burning");
    h.keys("f");
    // (The EXP bar of the cast plays out.)
    h.wait(3.0);
    assert_eq!(shown_tile(&h, 1, 6), "burning");
    assert_eq!(shown_tile(&h, 0, 6), "forest");
    // End the turn (three units are still ready); the enemy plays.
    h.keys("Space f");
    let mut waited = 0;
    while shown_tile(&h, 1, 6) != "burnt" {
        h.wait(0.5);
        waited += 1;
        assert!(waited < 400, "the fire never burnt out");
    }
    // Burnt for good: the other forest is untouched.
    assert_eq!(shown_tile(&h, 0, 6), "forest");
}

#[test]
fn harness_fire_on_a_frozen_tile_melts_it() {
    // The Quick Battle with ice at (5, 6), two tiles right of the mage.
    let c = ctx();
    let (mut map, units) = quick_units(&c);
    let ice = c.game.content.terrain.display.id_of("ice").unwrap();
    *map.tiles.get_mut(p(5, 6)).unwrap() = ice;
    let state = battle_with(&c, map, units, Objective::Rout { turn_limit: None });
    let mut h = Harness::with_screen(Box::new(BattleScreen::new(state)));
    // The mage, Magic, Fire: the forest at (1, 6), then the ice.
    h.keys("Down f f Up Up f f");
    assert_eq!(h.cursor_tile(), Some(p(1, 6)));
    h.keys("Down");
    assert_eq!(h.cursor_tile(), Some(p(5, 6)));
    // Aimed, the tile shows what the cast would leave (1440): it melts.
    assert_eq!(shown_tile(&h, 5, 6), "water");
    assert!(shows(h.game().buffer(), "Ice → Water"));
    h.keys("f");
    h.wait(3.0);
    // The ice melts back to the water a map's own ice lies over.
    assert_eq!(shown_tile(&h, 5, 6), "water");
    let state = h.battle().unwrap().state();
    assert_eq!(state.tile_state(p(5, 6)).map(|s| s.0.as_str()), Some("wet"));
    assert_eq!(state.unit(MAGE).unwrap().spells.uses_left(&sid("fire")), 9);
}

/// Ticket 1440: aiming Frost at wet ground shows it frozen, ahead, and
/// the preview line says so; casting makes it so.
#[test]
fn harness_aiming_ice_at_a_wet_tile_shows_it_frozen() {
    use crate::map_view::scene::states;
    // The Quick Battle with wet ground at (5, 6), two tiles right of the mage.
    let c = ctx();
    let (mut map, units) = quick_units(&c);
    let wet = trpg_core::TileState {
        state: trpg_core::StateId::new("wet"),
        side: Phase::Player,
        rounds_left: None,
    };
    map.states.states.insert(p(5, 6), wet);
    let state = battle_with(&c, map, units, Objective::Rout { turn_limit: None });
    let mut h = Harness::with_screen(Box::new(BattleScreen::new(state)));
    // The mage, Magic, Frost (below Fire and Fire + Overcast); then on to
    // the wet tile.
    h.keys("Down f f Up Up f Down Down f");
    let mut presses = 0;
    while h.cursor_tile() != Some(p(5, 6)) {
        h.keys("Down");
        presses += 1;
        assert!(presses < 20, "Frost can't reach (5, 6)");
    }
    let shown = |h: &Harness| states::at(&h.map_scene().unwrap(), p(5, 6));
    assert_eq!(shown(&h), Some("frozen"));
    assert!(shows(h.game().buffer(), "Wet ground → Frozen ground"));
    // Still wet until it is cast.
    let state = h.battle().unwrap().state();
    assert_eq!(state.tile_state(p(5, 6)).map(|s| s.0.as_str()), Some("wet"));
    h.keys("f");
    h.wait(3.0);
    assert_eq!(shown(&h), Some("frozen"));
    let state = h.battle().unwrap().state();
    assert_eq!(
        state.tile_state(p(5, 6)).map(|s| s.0.as_str()),
        Some("frozen")
    );
}

#[test]
fn harness_heal_on_the_ally_beside_raises_its_hp_and_spends_a_use() {
    let c = ctx();
    let (map, mut units) = quick_units(&c);
    // The knight, right of the mage, 18 HP down.
    units[1].hp -= 18;
    let rout = Objective::Rout { turn_limit: None };
    let state = battle_with(&c, map, units, rout);
    let mut h = Harness::with_screen(Box::new(BattleScreen::new(state)));
    h.keys("Down f f");
    // Magic (past Equip; the pack is empty, so Item is dimmed), then up
    // from Fire round to Heal, the last line.
    h.keys("Up Up f Up f");
    assert!(shows(h.game().buffer(), "Heal on Test Knight: HP 2 → 18"));
    h.keys("f");
    assert!(shows(h.game().buffer(), "+16"));
    h.wait(3.0);
    // The cursor is still on the knight: its HP in the side panel. Then
    // the mage's uses, on its info screen.
    assert!(shows(h.game().buffer(), "HP 18/20"));
    h.keys("Left e");
    let info = h.game().buffer();
    assert!(shows(info, "Test Mage"));
    assert!(shows(info, "7/8"));
    assert!(shows(info, "10/10"));
}

/// The map scene (ADR-0038) while a spell's target is picked: the units it
/// can hit are an attack range (the ones it can heal, a heal range), each
/// tile it can change is marked with what it would become, and a tile
/// whose terrain changed flashes.
#[test]
fn the_scene_marks_a_spells_targets_its_tile_changes_and_the_flash() {
    let mut c = ctx();
    let state = field(&c, 18);
    // The spell list: no cursor.
    assert_eq!(spell_list(&mut c, state.clone()).scene(&c).cursor, None);
    // The units a spell can be cast on, row by row.
    let units = |s: &BattleScreen| {
        let targets = targeting(s).targets().iter();
        let mut at: Vec<Pos> = targets
            .filter_map(|t| match t {
                CastTarget::Unit(id) => s.state().unit(*id).map(|u| u.pos),
                CastTarget::Tile(_) => None,
            })
            .collect();
        at.sort_by_key(|p| (p.y, p.x));
        at
    };
    let changing = |scene: &crate::map_view::MapScene| {
        let tiles = scene.tiles.iter();
        tiles.filter(|t| t.becomes.is_some()).count()
    };
    // Fire: the elemental and the brigand, and the two forests burning.
    let mut s = casting(&mut c, state.clone(), 0);
    let scene = s.scene(&c);
    assert_eq!(units(&s), [p(1, 4), p(2, 4)]);
    assert_eq!(scene.tinted(range::ATTACK), units(&s));
    assert_eq!(scene.tinted(range::HEAL), [] as [trpg_core::Pos; 0]);
    let burning = c.game.content.terrain.display.id_of("burning");
    assert!(burning.is_some());
    assert_eq!(scene.tile(p(1, 5)).unwrap().becomes, burning);
    assert_eq!(scene.tile(p(0, 6)).unwrap().becomes, burning);
    assert_eq!(changing(&scene), 2);
    assert!(scene.tiles.iter().all(|t| t.flashes.is_empty()));
    let on = target_pos(s.state(), targeting(&s).target());
    assert_eq!(scene.cursor.map(|c| Some(c.pos)), Some(on));
    // Heal: the hurt knight, and no tile.
    let heal = casting(&mut c, state, 2);
    let scene = heal.scene(&c);
    assert_eq!(units(&heal), [p(0, 5)]);
    assert_eq!(scene.tinted(range::HEAL), units(&heal));
    assert_eq!(scene.tinted(range::ATTACK), [] as [trpg_core::Pos; 0]);
    assert_eq!(changing(&scene), 0);
    // Fire cast on the forest at (1, 5): it burns, and flashes for a while.
    step(&mut s, &mut c, &[Action::NextUnit, Action::NextUnit]);
    step(&mut s, &mut c, &[Action::Confirm]);
    let flashing = |s: &BattleScreen, c: &Ctx| {
        let scene = s.scene(c);
        let lit = scene.tiles.iter().filter(|t| !t.flashes.is_empty());
        assert!(lit.count() <= 1);
        assert_eq!(changing(&scene), 0);
        let tile = scene.tile(p(1, 5)).unwrap().clone();
        assert_eq!(tile.terrain, burning);
        tile.flashes
    };
    let strengths = flashing(&s, &c);
    assert_eq!(strengths.len(), 1);
    assert!((strengths[0] - 1.0).abs() < 1e-6, "{strengths:?}");
    wait(&mut s, &mut c, TERRAIN_FLASH_S / 2.0);
    let strengths = flashing(&s, &c);
    assert_eq!(strengths.len(), 1);
    assert!((strengths[0] - 0.5).abs() < 1e-6, "{strengths:?}");
    wait(&mut s, &mut c, TERRAIN_FLASH_S / 2.0);
    assert_eq!(flashing(&s, &c), [] as [f32; 0]);
}

// ---- Pointing at an enemy to cast at it (0430) ------------------------------------

fn spell(id: &str) -> Equipped {
    Equipped::Spell(sid(id))
}

#[test]
fn a_spell_reaches_an_enemy_pointed_at_in_range_with_a_use_left() {
    let c = ctx();
    let s = quick_battle(&c.game.content).unwrap();
    let sel = Selection::new(&s, MAGE).unwrap();
    let elemental = s.unit(ELEMENTAL).unwrap().pos;
    // The mage has no weapon: Fire and Frost, from two tiles away (the
    // cheapest walk), never three.
    let tile = attack_tile(&s, &sel, ELEMENTAL).unwrap();
    assert_eq!(Pos::manhattan(tile, elemental), 2);
    assert_eq!(
        aimed_options(&s, MAGE, tile, ELEMENTAL),
        [spell("fire"), spell("frost")]
    );
    assert!(can_hit(&s, MAGE, tile, ELEMENTAL));
    for from in sel.reach.stoppable().iter() {
        let near = (1..=2).contains(&Pos::manhattan(from, elemental));
        assert_eq!(can_hit(&s, MAGE, from, ELEMENTAL), near, "{from:?}");
    }
    // The raider across the map is out of every spell's range.
    assert_eq!(attack_tile(&s, &sel, UnitId(6)), None);
    // A heal isn't an attack: the hurt knight beside the mage is no target.
    let f = field(&c, 18);
    assert_eq!(
        cast_targets(
            &AttackFrom::new(&f, MAGE, p(0, 4)),
            c.game.content.spells.get(&sid("heal")).unwrap()
        ),
        [on_unit(2)]
    );
    assert!(!can_hit(&f, MAGE, p(0, 4), UnitId(2)));
    // Fire with no use left: only Frost. Frost neither: nothing to point
    // with.
    let mut c = ctx();
    let mut no_uses = |id: &str| {
        c.game.content.spells.spells.get_mut(&sid(id)).unwrap().uses = 0;
        quick_battle(&c.game.content).unwrap()
    };
    let spent = no_uses("fire");
    assert_eq!(uses(&spent, "fire"), 0);
    assert_eq!(
        aimed_options(&spent, MAGE, tile, ELEMENTAL),
        [spell("frost")]
    );
    assert_eq!(attack_tile(&spent, &sel, ELEMENTAL), Some(tile));
    let spent = no_uses("frost");
    assert!(!can_hit(&spent, MAGE, tile, ELEMENTAL));
    assert_eq!(attack_tile(&spent, &sel, ELEMENTAL), None);
}

/// [`field`] with the lord's iron sword in the mage's first slot, and
/// `equipped` equipped.
fn armed(c: &Ctx, equipped: Equipped) -> BattleState {
    let f = field(c, 0);
    let mut units = f.units().to_vec();
    units[7].loadout.weapons[0] = units[0].loadout.weapons[0].clone();
    units[7]
        .weapon_ranks
        .insert(trpg_core::WeaponKind::Sword, trpg_core::WeaponRank::E);
    units[7].loadout.equipped = Some(equipped);
    battle_with(
        c,
        f.map().clone(),
        units,
        Objective::Rout { turn_limit: None },
    )
}

/// The forecast of the mage of `state`, where it stands, pointed at
/// `target`.
fn pointed(state: &BattleState, target: UnitId) -> Targeting {
    let mut sel = Selection::new(state, MAGE).unwrap();
    sel.target = Some(target);
    Targeting::aimed(state, sel).unwrap()
}

#[test]
fn the_pointed_forecast_opens_with_what_is_equipped_and_swaps_through_sword_and_spells() {
    let c = ctx();
    // The elemental beside the mage, the brigand two tiles away.
    let s = armed(&c, spell("frost"));
    let mut t = pointed(&s, ELEMENTAL);
    let all = [Equipped::Weapon(0), spell("fire"), spell("frost")];
    assert_eq!(t.options, all);
    assert!(t.can_swap());
    assert_eq!((&t.with, t.target()), (&spell("frost"), ELEMENTAL));
    assert_eq!(t.targets, [ELEMENTAL, UnitId(4)]);
    // Forward wraps to the sword, which reaches only the elemental.
    t.swap(true, &s);
    assert_eq!((&t.with, &t.targets), (&all[0], &vec![ELEMENTAL]));
    assert_eq!(t.options, all);
    let cmd = |action| Command::act(MAGE, p(0, 4), action);
    let stab = UnitAction::Attack {
        target: ELEMENTAL,
        slot: 0,
        active: None,
        art: None,
    };
    assert_eq!(t.command(), cmd(stab));
    assert_eq!(
        Ok(&t.preview),
        s.preview_attack(MAGE, p(0, 4), &t.technique.action(ELEMENTAL, &all[0]))
            .as_ref()
    );
    t.swap(true, &s);
    assert_eq!(t.with, all[1]);
    assert_eq!(t.command(), cmd(cast(&sid("fire"), on_unit(7))));
    // On the brigand, a swap keeps it while the spell reaches it...
    t.cycle(true, &s);
    assert_eq!(t.target(), UnitId(4));
    t.swap(true, &s);
    assert_eq!((&t.with, t.target()), (&all[2], UnitId(4)));
    assert_eq!(t.targets, [UnitId(4), ELEMENTAL]);
    // ...and goes back to the enemy pointed at when the sword doesn't.
    t.swap(true, &s);
    assert_eq!((&t.with, t.target()), (&all[0], ELEMENTAL));
    // The keys: right swaps forward (Frost, then round to the sword), left
    // back.
    let key = |t: &Targeting, action| {
        let mode = Mode::Targeting(Box::new(t.clone()));
        match super::mode::step(mode, action, p(1, 4), &s) {
            (Mode::Targeting(t), Effect::Cursor(at)) => (t.with.clone(), at),
            other => panic!("{other:?}"),
        }
    };
    let on_fire = pointed(&s, ELEMENTAL);
    let on_fire = {
        let mut t = on_fire;
        t.swap(false, &s);
        t
    };
    assert_eq!(on_fire.with, all[1]);
    assert_eq!(
        key(&on_fire, Action::CursorRight),
        (all[2].clone(), p(1, 4))
    );
    assert_eq!(key(&on_fire, Action::CursorLeft), (all[0].clone(), p(1, 4)));
    // Backward from the sword wraps to Frost.
    t.swap(false, &s);
    assert_eq!(t.with, all[2]);
    t.swap(false, &s);
    assert_eq!(t.with, all[1]);
    // The sword equipped: it opens with the sword. Pointed at the brigand,
    // which the equipped sword doesn't reach: the first that does, Fire.
    let s = armed(&c, Equipped::Weapon(0));
    assert_eq!(pointed(&s, ELEMENTAL).with, all[0]);
    let far = pointed(&s, UnitId(4));
    assert_eq!((&far.with, far.target()), (&all[1], UnitId(4)));
    assert_eq!(far.options, all[1..]);
    // With the spells out of uses only the sword reaches: nothing to swap.
    let mut c = ctx();
    for id in ["fire", "frost"] {
        c.game.content.spells.spells.get_mut(&sid(id)).unwrap().uses = 0;
    }
    let dry = armed(&c, Equipped::Weapon(0));
    let only = pointed(&dry, ELEMENTAL);
    assert_eq!(only.options, all[..1]);
    assert!(!only.can_swap());
    // Nothing aimed at, or nothing that reaches: no forecast.
    let sel = Selection::new(&s, MAGE).unwrap();
    assert_eq!(Targeting::aimed(&s, sel.clone()), None);
    let mut sel = sel;
    sel.target = Some(UnitId(6));
    assert_eq!(Targeting::aimed(&s, sel), None);
    // A forecast opened from a menu has nothing to swap, and stays put.
    let enemies = vec![ELEMENTAL];
    let sel = Selection::new(&s, MAGE).unwrap();
    let mut plain = Targeting::with(&s, sel, all[1].clone(), Technique::Attack, enemies).unwrap();
    assert!(!plain.can_swap());
    let before = plain.clone();
    plain.swap(true, &s);
    assert_eq!(plain, before);
}

#[test]
fn harness_pointing_at_the_elemental_walks_there_and_opens_fires_forecast() {
    let c = ctx();
    let quick = quick_battle(&c.game.content).unwrap();
    let elemental = quick.unit(ELEMENTAL).unwrap().pos;
    let mut h = Harness::with_screen(Box::new(BattleScreen::new(quick.clone())));
    // Select the mage and move the cursor round onto the elemental, over
    // tiles from which no spell reaches it: the path jumps to the nearest
    // one from which one does.
    h.keys("Down f Up Right Right Right Right Right Right Down Down Left");
    assert_eq!(h.cursor_tile(), Some(elemental));
    let path = h.path();
    let end = *path.last().unwrap();
    assert_eq!(Pos::manhattan(end, elemental), 2);
    let help = |h: &Harness| h.battle().unwrap().view(h.game().ctx()).help.plain();
    assert_eq!(
        help(&h),
        "arrows move · f cast · d cancel · e Frost Elemental's info"
    );
    // Confirm walks there and opens the forecast of Fire, the equipped
    // spell, on it.
    h.keys("f").wait(0.5);
    let with = |h: &Harness| match h.battle().unwrap().mode() {
        Mode::Targeting(t) => (t.with.clone(), t.target(), t.sel.dest()),
        m => panic!("{m:?}"),
    };
    assert_eq!(with(&h), (spell("fire"), ELEMENTAL, end));
    assert_eq!(h.cursor_tile(), Some(elemental));
    assert_eq!(
        help(&h),
        "Left/Right swap · Up/Down target · f cast · d back"
    );
    // Right and left swap to Frost and back.
    h.keys("Right");
    assert_eq!(with(&h).0, spell("frost"));
    h.keys("Right");
    assert_eq!(with(&h).0, spell("fire"));
    h.keys("Left");
    assert_eq!(with(&h).0, spell("frost"));
    // Cancel: the action menu on Magic, then the selection; nothing cast.
    h.keys("d");
    let Mode::ActionMenu { menu, .. } = h.battle().unwrap().mode() else {
        panic!("{:?}", h.battle().unwrap().mode());
    };
    let entries = menu.values();
    assert_eq!(entries[menu.focus()], MenuEntry::Magic);
    h.keys("d");
    let Mode::Selected(sel) = h.battle().unwrap().mode() else {
        panic!("{:?}", h.battle().unwrap().mode());
    };
    assert_eq!((sel.target, sel.dest()), (None, end));
    assert_eq!(h.battle().unwrap().state(), &quick);
}

/// The spell list, with its lines of spell actives, is painted in
/// the player's language (ticket 0235); the mode itself is played in
/// English.
#[test]
fn the_spell_lists_are_told_in_the_players_language() {
    use crate::words::testing::{shout, shouting};

    let mut c = ctx();
    let (lang, code) = (shouting(&c.game.content), shout());
    let words = Words::new(&lang, &code);
    let labels = |menu: &crate::widgets::menu::Menu<super::mode::Line>| -> Vec<String> {
        let labels = menu
            .items()
            .iter()
            .map(|i| crate::widgets::menu::text_of(&i.label));
        labels.map(str::to_owned).collect()
    };
    let state = field(&c, 0);
    let mut s = spell_list(&mut c, state);
    step(&mut s, &mut c, &[Action::CursorDown]);
    let Mode::List { menu, .. } = s.mode() else {
        panic!("{:?}", s.mode());
    };
    // The same list, opened in the player's language.
    let theirs = &spell_menu(s.state(), words, MAGE, &menu.spells()).focused(menu.focus());
    assert_eq!(theirs.values(), menu.values());
    assert!(labels(menu)[0].starts_with("Fire "), "{:?}", labels(menu));
    assert!(
        labels(theirs)[0].starts_with("FIRE "),
        "{:?}",
        labels(theirs)
    );
    assert!(labels(theirs)[2].starts_with("FROST "));
    assert_eq!(theirs.focus(), menu.focus());
    assert_eq!(theirs.focus(), 1);
    // The line of the Mage's Overcast, and what it costs.
    assert_eq!(labels(menu)[1], "Fire + Overcast");
    assert_eq!(labels(theirs)[1], "FIRE + OVERCAST");
    let cost = |menu: &crate::widgets::menu::Menu<super::mode::Line>| {
        menu.items()[1].suffix.clone().unwrap().0
    };
    assert_eq!(cost(menu), " +1 use");
    assert_eq!(cost(theirs), cost(menu));
    // The forecast names the fighters and the spell in the language.
    let state = field(&c, 0);
    let s = casting(&mut c, state, 0);
    c.lang = crate::words::testing::shout();
    let english = render(&s, &c);
    assert!(shows(&english, "Fire"));
    let t = targeting(&s).forecast().expect("a forecast");
    let told = super::forecast::view((s.state(), words), t).expect("a forecast");
    let texts = told.texts();
    assert!(texts.iter().any(|t| t.contains("FIRE")), "{texts:?}");
    assert!(texts.iter().any(|t| t.contains("TEST MAGE")), "{texts:?}");
    assert!(!texts.iter().any(|t| t.contains("Test Mage")), "{texts:?}");
}

// ---- A spell the defender can't counter (0317) ---------------------------

/// [`field`] with a brigand (unit 4) moved beside the mage, above it at
/// (0, 3), where its axe could strike back, and the mage's Fire the target
/// of its list.
fn fire_on_the_brigand(c: &mut Ctx) -> ForecastView {
    let (map, mut units) = quick_units(c);
    units[7].pos = p(0, 4);
    units[6].pos = p(1, 4);
    units[3].pos = p(0, 3);
    units[1].pos = p(0, 5);
    units[2].pos = p(4, 6);
    let state = battle_with(c, map, units, Objective::Rout { turn_limit: None });
    let s = casting(c, state, 0);
    assert_eq!(targeting(&s).target(), on_unit(4));
    forecast_of(&s, c)
}

/// An attack spell marked `no_counter` (Cinder Oath's rule): the
/// forecast's enemy side says `no counter`, where the same spell without
/// it shows the brigand's counter. Fire is given the mark here, so the
/// test needs no spell of the game's.
#[test]
fn a_spell_the_defender_cant_counter_shows_no_counter() {
    let mut c = ctx();
    let plain = fire_on_the_brigand(&mut c);
    assert_eq!(plain.sides[0].weapon, "Fire");
    assert_eq!(plain.no_counter, None);
    let fire = c.game.content.spells.spells.get_mut(&sid("fire"));
    fire.expect("the test files' Fire").no_counter = true;
    let shown = fire_on_the_brigand(&mut c);
    assert_eq!(shown.sides[0].weapon, "Fire");
    assert_eq!(shown.no_counter.as_deref(), Some("no counter"));
}

/// The side panel of `s`.
fn side_panel(s: &BattleScreen, c: &Ctx) -> super::view::PanelView {
    s.view(c).panel.expect("the side panel")
}

#[test]
fn a_spell_aimed_at_a_tile_tops_the_side_panel_with_its_preview() {
    let mut c = ctx();
    let state = field(&c, 0);
    let mut s = casting(&mut c, state, 0);
    step(&mut s, &mut c, &[Action::NextUnit, Action::NextUnit]);
    let panel = side_panel(&s, &c);
    // Fire, then the line over the help bar too (1286).
    assert_eq!(
        panel.preview,
        Some(PanelPreviewView {
            title: "Fire".to_owned(),
            text: "Forest → Burning (1 round)".to_owned(),
        })
    );
    assert_eq!(panel.terrain.map(|t| t.name).as_deref(), Some("Forest"));
    let buf = render(&s, &c);
    assert_eq!(
        text(&buf, 1, MESSAGE_ROW.y, 40),
        "Forest → Burning (1 round)"
    );
}

#[test]
fn a_heal_aimed_at_an_ally_shows_on_its_hp_line_in_the_side_panel() {
    let mut c = ctx();
    let state = field(&c, 18);
    let s = casting(&mut c, state, 2);
    let panel = side_panel(&s, &c);
    // Nick (1286): the HP line says it, with no block over it.
    assert_eq!(panel.preview, None);
    let knight = panel.unit.expect("the knight");
    assert_eq!((knight.hp, knight.hp_then), (2, Some(18)));
    let buf = render(&s, &c);
    assert!(shows(&buf, "HP 2 → 18/20"));
    assert_eq!(
        text(&buf, 1, MESSAGE_ROW.y, 40),
        "Heal on Test Knight: HP 2 → 18"
    );
}

/// A wide spell name (two cells a character) pads the spell and equip
/// lists' name column in cells: the next column lines up with the English
/// names' (ticket 0263).
#[test]
fn a_wide_spell_name_keeps_the_spell_and_equip_columns_in_line() {
    let mut c = ctx();
    let fire = c.game.content.spells.spells.get_mut(&sid("fire")).unwrap();
    fire.name = "姝怡".into();
    let s = field(&c, 0);
    let wide = shuyi_assets::font::CellWidths::wide("姝怡".chars());
    let words = Words::ENGLISH.with_widths(&wide);
    let texts = |menu: &crate::widgets::Menu<super::mode::Line>| -> Vec<String> {
        menu.items()
            .iter()
            .map(|i| crate::widgets::menu::text_of(&i.label).to_owned())
            .collect()
    };
    let column = |lines: &[String], marker| -> Vec<usize> {
        lines
            .iter()
            .map(|l| crate::screens::cells_before(l, marker, &wide))
            .collect()
    };
    let spells = texts(&spell_menu(
        &s,
        words,
        MAGE,
        &plain_choices(&s, MAGE, p(0, 4)),
    ));
    assert!(spells[0].starts_with("姝怡"), "{spells:?}");
    // `Frost` is the widest name: the uses' `/` sits in one column.
    assert_eq!(column(&spells, "/"), [9, 9, 9], "{spells:?}");
    let equip = texts(&equip_menu(&s, words, MAGE, &equip_choices(&s, MAGE)));
    assert!(equip[0].starts_with("* 姝怡"), "{equip:?}");
    assert_eq!(column(&equip, "Mt"), [9, 9], "{equip:?}");
}

// ---- Reactions in the forecast and the aim (1440) ---------------------------------

/// [`field`], with `states` on its tiles from the start.
fn field_with(c: &Ctx, states: &[(Pos, &str)]) -> BattleState {
    let (mut map, mut units) = quick_units(c);
    for &(pos, id) in states {
        let state = trpg_core::TileState {
            state: trpg_core::StateId::new(id),
            side: Phase::Player,
            rounds_left: None,
        };
        map.states.states.insert(pos, state);
    }
    units[7].pos = p(0, 4);
    units[6].pos = p(1, 4);
    units[3].pos = p(2, 4);
    units[1].pos = p(0, 5);
    units[2].pos = p(4, 6);
    battle_with(c, map, units, Objective::Rout { turn_limit: None })
}

/// Fire on the frost elemental standing on wet ground: it counts as marked
/// with Water, so Fire vaporizes it, and the wet ground steams; the
/// forecast says so first.
#[test]
fn forecast_of_fire_on_a_unit_on_wet_ground_shows_the_reaction_snapshot() {
    let mut c = ctx();
    let state = field_with(&c, &[(p(1, 4), "wet")]);
    let s = casting(&mut c, state, 0);
    assert_eq!(targeting(&s).target(), on_unit(7));
    let notes = forecast_of(&s, &c).notes;
    assert_eq!(notes[..2], ["Vaporize ×1.5", "· wet ground steams"]);
    assert_snapshot!(snap(&render(&s, &c), &c, SIDE_PANEL));
}

/// No state, no mark: no reaction line.
#[test]
fn a_forecast_with_no_reaction_has_no_reaction_line() {
    let mut c = ctx();
    let state = field(&c, 0);
    let s = casting(&mut c, state, 0);
    let notes = forecast_of(&s, &c).notes;
    let reaction = |n: &String| n.starts_with('·') || n.starts_with("Counter");
    assert!(!notes.iter().any(reaction), "{notes:?}");
}
