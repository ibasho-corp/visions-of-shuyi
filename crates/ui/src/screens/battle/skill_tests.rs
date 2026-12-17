//! Tests of skills in the battle UI (ticket 0412): the skills block and the
//! timed effects on the info screen, the `Skill` menu with its target mode,
//! and the marker on a unit under an effect (combat actives in the attack
//! flow: `art_tests.rs`). The numbers are always `core`'s. Non-attack
//! actives show their uses left this battle (ticket 0316).

use crate::screens::battle::testing::{Lines as _, Values as _};
use insta::assert_snapshot;
use trpg_core::{BattleState, Command, Objective, Phase, Pos, SkillId, UnitAction, UnitId};

use super::BattleScreen;
use super::layout::{ABOVE_HELP_BAR, MAP_VIEW, snap};
use super::mode::{MenuEntry, Mode};
use super::testing::{battle_with, quick_units};
use super::testing::{p, render, step};
use crate::FrameInput;
use crate::glyph_buffer::GlyphBuffer;
use crate::input::Action;
use crate::map_view::{UnitView, range};
use crate::screen::tests::ctx;
use crate::screen::{Ctx, Screen};
use crate::screens::battle::glyph::info::INFO;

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

/// [`text`] from the info box's cell `(x, y)` ([`INFO`]'s own).
fn info_text(buf: &GlyphBuffer, x: i32, y: i32, w: i32) -> String {
    text(buf, INFO.x + x, INFO.y + y, w)
}

/// The Quick Battle's units on a rout battle, `edit` applied to them first.
fn battle(c: &Ctx, edit: impl FnOnce(&mut Vec<trpg_core::Unit>)) -> BattleState {
    let (map, mut units) = quick_units(c);
    edit(&mut units);
    battle_with(c, map, units, Objective::Rout { turn_limit: None })
}

/// `unit` learns `skill`.
fn learn(c: &Ctx, unit: &mut trpg_core::Unit, skill: &str) {
    assert!(unit.learn_skill(&SkillId::new(skill), &c.game.content.skills));
}

/// The skirmish, with the lord knowing Keen Edge and Sword Focus 1: the
/// lord at (6, 2) beside the raider (7, 1) and the brigand (8, 2).
fn keen_skirmish(c: &Ctx) -> BattleState {
    battle(c, |units| {
        units[0].pos = p(6, 2);
        units[2].pos = p(8, 4);
        learn(c, &mut units[0], "keen_edge");
        learn(c, &mut units[0], "sword_focus_1");
    })
}

/// The lord selected, moved to (7, 2) and its action menu open.
fn lord_menu(c: &mut Ctx, state: BattleState) -> BattleScreen {
    let mut s = BattleScreen::new(state);
    step(
        &mut s,
        c,
        &[Action::Confirm, Action::CursorRight, Action::Confirm],
    );
    wait(&mut s, c, 0.5);
    assert!(
        matches!(s.mode(), Mode::ActionMenu { .. }),
        "{:?}",
        s.mode()
    );
    s
}

/// The left cell of the two-letter label `label` (any case) on the map.
fn shown_unit(s: &BattleScreen, c: &Ctx, label: &str) -> UnitView {
    let scene = s.scene(c);
    let unit = scene
        .units
        .iter()
        .find(|u| u.label.eq_ignore_ascii_case(label));
    unit.expect("the unit is on the map").clone()
}

/// The action menu's focus moved to `entry`.
fn focus_entry(s: &mut BattleScreen, c: &mut Ctx, entry: MenuEntry) {
    for _ in 0..8 {
        let Mode::ActionMenu { menu, .. } = s.mode() else {
            panic!("{:?}", s.mode());
        };
        let entries = menu.values();
        if entries.get(menu.focus()) == Some(&entry) {
            return;
        }
        step(s, c, &[Action::CursorUp]);
    }
    panic!("no {entry:?} in the menu");
}

/// The `Skill` menu's focus moved down to line `i`.
fn focus_line(s: &mut BattleScreen, c: &mut Ctx, i: usize) {
    for _ in 0..8 {
        let Mode::List { menu, .. } = s.mode() else {
            panic!("{:?}", s.mode());
        };
        assert_ne!(
            menu.skills(),
            [] as [crate::screens::battle::skills::SkillChoice; 0]
        );
        if menu.focus() == i {
            return;
        }
        step(s, c, &[Action::CursorDown]);
    }
    panic!("no line {i} in the skill menu");
}

/// The knight (unit 2, a Guard, knowing Brace) selected and its action menu
/// open where it stands, with its weapon's durability set to `durability`.
fn knight_menu(c: &mut Ctx, durability: u32) -> BattleScreen {
    let state = battle(c, |units| {
        let slot = units[1].loadout.equipped_slot().unwrap();
        units[1].loadout.weapons[slot]
            .as_mut()
            .unwrap()
            .durability_left = durability;
    });
    knight_menu_in(c, state)
}

/// `state` after the knight braced `times` times, one turn each: the
/// start of the player's next phase.
fn braced(mut state: BattleState, times: usize) -> BattleState {
    let brace = Command::act(
        UnitId(2),
        state.unit(UnitId(2)).unwrap().pos,
        UnitAction::UseSkill {
            skill: SkillId::new("brace"),
            target: None,
        },
    );
    for _ in 0..times {
        state.apply(&brace).unwrap();
        state.apply(&Command::EndPhase).unwrap();
        while state.phase() != Phase::Player {
            state.apply(&Command::EndPhase).unwrap();
        }
    }
    state
}

/// The uses the knight has left of `skill`.
fn knight_uses(state: &BattleState, skill: &str) -> u8 {
    let knight = state.unit(UnitId(2)).unwrap();
    knight.skill_uses.uses_left(&SkillId::new(skill))
}

/// The knight selected in `state` and its action menu open where it stands.
fn knight_menu_in(c: &mut Ctx, state: BattleState) -> BattleScreen {
    let mut s = BattleScreen::new(state);
    // The cursor starts on the lord; walk it to the knight.
    step(&mut s, c, &[Action::CursorRight, Action::CursorDown]);
    step(&mut s, c, &[Action::Confirm, Action::Confirm]);
    assert!(
        matches!(s.mode(), Mode::ActionMenu { .. }),
        "{:?}",
        s.mode()
    );
    s
}

/// Whether the action menu's `entry` is enabled.
fn entry_enabled(s: &BattleScreen, entry: MenuEntry) -> Option<bool> {
    let Mode::ActionMenu { menu, .. } = s.mode() else {
        panic!("{:?}", s.mode());
    };
    let entries = menu.values();
    let i = entries.iter().position(|&e| e == entry)?;
    Some(menu.items()[i].enabled)
}

/// The Def shown on the info screen of unit `id` of `state`.
fn shown_def(c: &mut Ctx, state: &BattleState, id: UnitId) -> i32 {
    let mut s = BattleScreen::new(state.clone());
    let at = state.unit(id).unwrap().pos;
    s.cursor.jump(at);
    step(&mut s, c, &[Action::Info]);
    assert!(matches!(s.mode(), Mode::Info { .. }), "{:?}", s.mode());
    let buf = render(&s, c);
    // The Def row: stats are listed from row 7 (Str, Mag, Dex, Spd, Def...).
    let row = info_text(&buf, 29, 11, 8);
    assert!(row.starts_with("Def"), "{row}");
    row[3..].trim().parse().expect("a number")
}

#[test]
fn brace_from_the_menu_raises_def_on_the_info_screen_until_the_next_own_phase() {
    let mut c = ctx();
    let mut s = knight_menu(&mut c, 20);
    let before = shown_def(&mut c, s.state(), UnitId(2));
    focus_entry(&mut s, &mut c, MenuEntry::Skill);
    // Skill list: Brace, with its 3 uses a battle all left.
    step(&mut s, &mut c, &[Action::Confirm]);
    let Mode::List { menu, .. } = s.mode() else {
        panic!("{:?}", s.mode());
    };
    assert_ne!(
        menu.skills(),
        [] as [crate::screens::battle::skills::SkillChoice; 0]
    );
    assert_eq!(menu.items().len(), 1);
    let buf = render(&s, &c);
    let line = (0..MAP_VIEW.h)
        .map(|y| text(&buf, 0, y, MAP_VIEW.w))
        .find(|l| l.contains("Brace"));
    let line = line.expect("the list shows Brace");
    assert!(line.contains("Brace     3/3"), "{line}");
    assert!(!line.contains("dur") && !line.contains("Wpn"), "{line}");
    step(&mut s, &mut c, &[Action::Confirm]);
    assert!(matches!(s.mode(), Mode::Idle { .. }), "{:?}", s.mode());
    let after = shown_def(&mut c, s.state(), UnitId(2));
    assert_eq!(after, before + 5);
    // One use is spent; the knight's weapon paid nothing.
    assert_eq!(knight_uses(s.state(), "brace"), 2);
    let knight = s.state().unit(UnitId(2)).unwrap();
    let slot = knight.loadout.equipped_slot().unwrap();
    assert_eq!(knight.loadout.weapon(slot).unwrap().durability_left, 20);
    // Player, enemy and other phases pass: at the start of the knight's own
    // phase Brace has ended.
    let mut next = s.state().clone();
    next.apply(&Command::EndPhase).unwrap();
    while next.phase() != Phase::Player {
        next.apply(&Command::EndPhase).unwrap();
    }
    assert_eq!(shown_def(&mut c, &next, UnitId(2)), before);
}

#[test]
fn a_skill_menu_entry_needs_a_usable_non_combat_active() {
    let mut c = ctx();
    // The Guard's Brace needs no weapon: a broken one changes nothing.
    let s = knight_menu(&mut c, 0);
    assert_eq!(entry_enabled(&s, MenuEntry::Skill), Some(true));
    // With a use left the entry is on; after its 3 uses it is dimmed (the
    // cursor skips it).
    let state = braced(battle(&c, |_| {}), 2);
    assert_eq!(knight_uses(&state, "brace"), 1);
    let s = knight_menu_in(&mut c, state);
    assert_eq!(entry_enabled(&s, MenuEntry::Skill), Some(true));
    let state = braced(battle(&c, |_| {}), 3);
    assert_eq!(knight_uses(&state, "brace"), 0);
    let mut s = knight_menu_in(&mut c, state);
    assert_eq!(entry_enabled(&s, MenuEntry::Skill), Some(false));
    step(&mut s, &mut c, &[Action::Cancel]);
    // A unit that knows no non-combat active has no entry at all: the
    // archer's active (Vault) is a combat one.
    let state = battle(&c, |_| {});
    let mut s = BattleScreen::new(state);
    step(&mut s, &mut c, &[Action::CursorLeft, Action::CursorUp]);
    step(&mut s, &mut c, &[Action::Confirm, Action::Confirm]);
    assert_eq!(entry_enabled(&s, MenuEntry::Skill), None);
}

#[test]
fn cancelling_out_of_the_skill_menu_leaves_the_battle_unchanged() {
    let mut c = ctx();
    let mut s = knight_menu(&mut c, 20);
    let before = s.state().clone();
    focus_entry(&mut s, &mut c, MenuEntry::Skill);
    step(&mut s, &mut c, &[Action::Confirm, Action::Cancel]);
    assert!(
        matches!(s.mode(), Mode::ActionMenu { .. }),
        "{:?}",
        s.mode()
    );
    assert_eq!(s.state(), &before);
    // Back on `Skill`, not the default entry.
    let Mode::ActionMenu { menu, .. } = s.mode() else {
        unreachable!()
    };
    let entries = menu.values();
    assert_eq!(entries[menu.focus()], MenuEntry::Skill);
}

#[test]
fn a_unit_under_an_effect_shows_the_effect_colour_behind_its_glyphs() {
    let mut c = ctx();
    let mut s = knight_menu(&mut c, 20);
    // Knight at (4, 6): without an effect the map shows none (each skin
    // marks one its own way: the glyph skin with the effect colour behind
    // its letters).
    assert!(!shown_unit(&s, &c, "Kn").has_effect());
    focus_entry(&mut s, &mut c, MenuEntry::Skill);
    step(&mut s, &mut c, &[Action::Confirm, Action::Confirm]);
    assert!(shown_unit(&s, &c, "Kn").has_effect());
}

#[test]
fn the_info_screen_lists_skills_with_markers_costs_and_timed_effects() {
    let mut c = ctx();
    let mut s = knight_menu(&mut c, 20);
    focus_entry(&mut s, &mut c, MenuEntry::Skill);
    step(&mut s, &mut c, &[Action::Confirm, Action::Confirm]);
    let mut info = BattleScreen::new(s.state().clone());
    info.cursor.jump(p(4, 6));
    step(&mut info, &mut c, &[Action::Info]);
    let buf = render(&info, &c);
    let rows: Vec<String> = (0..INFO.h).map(|y| info_text(&buf, 29, y, 26)).collect();
    let find = |needle: &str| rows.iter().any(|r| r.contains(needle));
    assert!(find("A Brace"), "{rows:?}");
    // One of its 3 uses is spent.
    assert!(find("2/3"), "{rows:?}");
    assert!(!find("dur"), "{rows:?}");
    assert!(find("self: Def +5 Res +5"), "{rows:?}");
    let effects: Vec<String> = (0..INFO.h).map(|y| info_text(&buf, 37, y, 18)).collect();
    assert!(effects.iter().any(|r| r == "Effects"), "{effects:?}");
    assert!(effects.iter().any(|r| r == "Def +5 Res +5"), "{effects:?}");
    assert!(
        effects.iter().any(|r| r == "until Player phase"),
        "{effects:?}"
    );
    // The info screen covers the screen: all of it but the help bar (1290).
    assert_snapshot!(snap(&buf, &c, ABOVE_HELP_BAR));
}

#[test]
fn a_learned_passive_is_marked_p_with_its_effect() {
    let mut c = ctx();
    let mut s = BattleScreen::new(keen_skirmish(&c));
    // The lord is under the cursor at the start.
    step(&mut s, &mut c, &[Action::Info]);
    let buf = render(&s, &c);
    let rows: Vec<String> = (0..INFO.h).map(|y| info_text(&buf, 29, y, 26)).collect();
    let find = |needle: &str| rows.iter().any(|r| r.contains(needle));
    assert!(find("P Sword Focus 1"), "{rows:?}");
    assert!(find("+10 crit with Sword"), "{rows:?}");
    assert!(find("A Keen Edge"), "{rows:?}");
    assert!(find("Sword: +30 hit +10 crit"), "{rows:?}");
}

#[test]
fn skill_menu_snapshot() {
    let mut c = ctx();
    let mut s = knight_menu(&mut c, 20);
    focus_entry(&mut s, &mut c, MenuEntry::Skill);
    step(&mut s, &mut c, &[Action::Confirm]);
    assert_snapshot!(snap(&render(&s, &c), &c, MAP_VIEW));
}

/// The `Skill` menu in the left-handed layout (0208): the same list and
/// effect, the help in that layout's keys.
#[test]
fn skill_menu_left_handed_snapshot() {
    let mut c = ctx();
    c.use_layout(crate::input::LEFT_HANDED);
    let mut s = knight_menu(&mut c, 20);
    focus_entry(&mut s, &mut c, MenuEntry::Skill);
    step(&mut s, &mut c, &[Action::Confirm]);
    assert_snapshot!(snap(&render(&s, &c), &c, MAP_VIEW));
}

/// What the focused line of the `Skill` menu says it does (ticket 0429).
fn focused_note(s: &BattleScreen) -> Option<String> {
    let Mode::List { menu, .. } = s.mode() else {
        panic!("{:?}", s.mode());
    };
    assert_ne!(
        menu.skills(),
        [] as [crate::screens::battle::skills::SkillChoice; 0]
    );
    menu.view().focused().and_then(|i| i.note.clone())
}

/// The focused skill's effect shows under the list and follows the
/// focus, onto a dimmed line too (ticket 0429: "Brace what does it do").
#[test]
fn the_skill_menu_describes_the_focused_line_dimmed_or_not() {
    let mut c = ctx();
    let mut s = spent_brace_menu(&mut c);
    // It opens on Fortify, the line that can be used.
    assert_eq!(focused_note(&s).as_deref(), Some("self: Def +8 Res +8"));
    // Down wraps to the spent Brace: dimmed, but the focus stops on it.
    step(&mut s, &mut c, &[Action::CursorDown]);
    assert_eq!(focused_note(&s).as_deref(), Some("self: Def +5 Res +5"));
    // Confirm on it uses nothing.
    let before = s.state().clone();
    step(&mut s, &mut c, &[Action::Confirm]);
    assert!(
        matches!(
            s.mode(),
            Mode::List { menu, .. } if !menu.skills().is_empty()
        ),
        "{:?}",
        s.mode()
    );
    assert_eq!(s.state(), &before);
    step(&mut s, &mut c, &[Action::CursorDown]);
    assert_eq!(focused_note(&s).as_deref(), Some("self: Def +8 Res +8"));
}

/// The knight also knowing Fortify, after its 3 Braces: the skill list
/// opened from its action menu.
fn spent_brace_menu(c: &mut Ctx) -> BattleScreen {
    let state = battle(c, |units| learn(c, &mut units[1], "fortify"));
    let mut s = knight_menu_in(c, braced(state, 3));
    focus_entry(&mut s, c, MenuEntry::Skill);
    step(&mut s, c, &[Action::Confirm]);
    s
}

#[test]
fn a_skill_with_no_uses_left_is_dimmed_with_the_reason() {
    let mut c = ctx();
    let mut s = spent_brace_menu(&mut c);
    let Mode::List { menu, .. } = s.mode() else {
        panic!("{:?}", s.mode());
    };
    let choices = menu.skills();
    let reason = |c: &super::skills::SkillChoice| {
        let why = c.reason.as_ref();
        why.map(|why| super::art_list::reason_text(crate::words::Words::ENGLISH, why))
    };
    let reasons: Vec<Option<String>> = choices.iter().map(reason).collect();
    let lines: Vec<(&str, bool, Option<&str>)> = choices
        .iter()
        .zip(&reasons)
        .map(|(c, why)| (c.skill.0.as_str(), c.usable, why.as_deref()))
        .collect();
    assert_eq!(
        lines,
        [
            ("brace", false, Some("no uses left")),
            ("fortify", true, None)
        ]
    );
    let enabled: Vec<bool> = menu.items().iter().map(|i| i.enabled).collect();
    assert_eq!(enabled, [false, true]);
    let buf = render(&s, &c);
    let row = |name: &str| {
        (0..MAP_VIEW.h)
            .map(|y| text(&buf, 0, y, MAP_VIEW.w))
            .find(|l| l.contains(name))
            .unwrap_or_else(|| panic!("the list shows {name}"))
    };
    let (brace, fortify) = (row("Brace"), row("Fortify"));
    assert!(brace.contains("Brace       0/3  no uses left"), "{brace}");
    assert!(fortify.contains("Fortify     2/2 "), "{fortify}");
    assert!(!fortify.contains("left"), "{fortify}");
    // The cursor skips the spent skill: it starts on Fortify, which works.
    assert_eq!(menu.focus(), 1);
    step(&mut s, &mut c, &[Action::Confirm]);
    assert!(matches!(s.mode(), Mode::Idle { .. }), "{:?}", s.mode());
    assert_eq!(knight_uses(s.state(), "fortify"), 1);
    assert_eq!(knight_uses(s.state(), "brace"), 0);
}

#[test]
fn skill_menu_with_no_uses_left_snapshot() {
    let mut c = ctx();
    let s = spent_brace_menu(&mut c);
    assert_snapshot!(snap(&render(&s, &c), &c, MAP_VIEW));
}

#[test]
fn a_skill_that_only_lacks_someone_to_use_it_on_is_dimmed_without_a_reason() {
    let mut c = ctx();
    // The lord knows Shove and Brace, with nobody beside it to shove.
    let state = battle(&c, |units| {
        learn(&c, &mut units[0], "shove");
        learn(&c, &mut units[0], "brace");
    });
    let mut s = BattleScreen::new(state);
    step(&mut s, &mut c, &[Action::Confirm, Action::Confirm]);
    focus_entry(&mut s, &mut c, MenuEntry::Skill);
    step(&mut s, &mut c, &[Action::Confirm]);
    let Mode::List { menu, .. } = s.mode() else {
        panic!("{:?}", s.mode());
    };
    let choices = menu.skills();
    let shove = choices.iter().position(|c| c.skill.0 == "shove").unwrap();
    assert_eq!(
        (choices[shove].usable, choices[shove].reason.as_ref()),
        (false, None)
    );
    assert!(!menu.items()[shove].enabled);
    let buf = render(&s, &c);
    let line = (0..MAP_VIEW.h)
        .map(|y| text(&buf, 0, y, MAP_VIEW.w))
        .find(|l| l.contains("Shove"))
        .expect("the list shows Shove");
    // The lord's own Inspire makes the names 7 wide.
    assert!(line.contains("Shove       8/8 "), "{line}");
    assert!(!line.contains("left"), "{line}");
}

#[test]
fn shove_picks_an_adjacent_enemy_and_pushes_it() {
    let mut c = ctx();
    let state = battle(&c, |units| {
        units[0].pos = p(6, 2);
        learn(&c, &mut units[0], "shove");
    });
    let mut s = lord_menu(&mut c, state);
    let before = s.state().clone();
    focus_entry(&mut s, &mut c, MenuEntry::Skill);
    step(&mut s, &mut c, &[Action::Confirm]);
    let Mode::List { menu, .. } = s.mode() else {
        panic!("{:?}", s.mode());
    };
    let choices = menu.skills();
    // Shove needs an enemy beside: the raider at (7, 1) above and the
    // brigand at (8, 2) to the right, in reading order.
    let shove = choices.iter().find(|c| c.skill.0 == "shove").unwrap();
    assert!(shove.needs_target && shove.usable);
    assert_eq!(shove.targets, [UnitId(6), UnitId(4)]);
    // Choose it: the cursor starts on the raider, and the message names it.
    let raider_tints = |s: &BattleScreen, c: &Ctx| {
        let raider = shown_unit(s, c, "Ra");
        s.scene(c).tints_at(raider.pos)
    };
    assert_eq!(raider_tints(&s, &c), [] as [shuyi_ui::grid::RangeName; 0]);
    let i = choices.iter().position(|c| c.skill.0 == "shove").unwrap();
    focus_line(&mut s, &mut c, i);
    step(&mut s, &mut c, &[Action::Confirm]);
    let Mode::SkillTarget(t) = s.mode() else {
        panic!("{:?}", s.mode());
    };
    assert_eq!(t.target(), UnitId(6));
    assert_eq!(s.mode().drawn_pos(UnitId(1)), Some(p(7, 2)));
    assert_eq!(s.mode().drawn_pos(UnitId(4)), None);
    // Whoever can be shoved is tinted as in an attack.
    assert_eq!(raider_tints(&s, &c), [range::ATTACK]);
    // Left goes back around to the brigand, and right to the raider.
    step(&mut s, &mut c, &[Action::CursorLeft]);
    let Mode::SkillTarget(t) = s.mode() else {
        panic!("{:?}", s.mode());
    };
    assert_eq!(t.target(), UnitId(4));
    step(&mut s, &mut c, &[Action::CursorRight]);
    let buf = render(&s, &c);
    let message = text(&buf, 1, super::layout::MESSAGE_ROW.y, 60);
    // The message says what it costs: one of the 8 uses.
    assert!(
        message.starts_with("Shove on Raider (8 → 7 uses)"),
        "{message}"
    );
    // Cancel goes back to the list; choose again, pick the brigand, confirm.
    step(&mut s, &mut c, &[Action::Cancel]);
    assert!(
        matches!(
            s.mode(),
            Mode::List { menu, .. } if !menu.skills().is_empty()
        ),
        "{:?}",
        s.mode()
    );
    step(&mut s, &mut c, &[Action::Confirm, Action::CursorRight]);
    let Mode::SkillTarget(t) = s.mode() else {
        panic!("{:?}", s.mode());
    };
    assert_eq!(t.target(), UnitId(4));
    step(&mut s, &mut c, &[Action::Confirm]);
    assert!(matches!(s.mode(), Mode::Idle { .. }), "{:?}", s.mode());
    let brigand = s.state().unit(UnitId(4)).unwrap();
    assert_eq!(brigand.pos, p(9, 2));
    let lord = s.state().unit(UnitId(1)).unwrap();
    assert_eq!(lord.skill_uses.uses_left(&SkillId::new("shove")), 7);
    // Exactly what the core does with the same command.
    let mut expected = before;
    let cmd = Command::act(
        UnitId(1),
        p(7, 2),
        UnitAction::UseSkill {
            skill: SkillId::new("shove"),
            target: Some(UnitId(4)),
        },
    );
    expected.apply(&cmd).unwrap();
    assert_eq!(s.state(), &expected);
}

#[test]
fn the_info_screen_lists_at_most_two_effects_and_six_skills() {
    let mut c = ctx();
    let state = battle(&c, |units| {
        for skill in [
            "sword_focus_1",
            "light_feet_1",
            "axe_focus_1",
            "bow_focus_1",
            "steadfast_1",
            "charge_1",
            "black_magic_1",
        ] {
            learn(&c, &mut units[0], skill);
        }
        for id in ["brace", "fortify", "keen_edge"] {
            units[0].add_effect(trpg_core::TimedEffect {
                source: trpg_core::EffectSource::Skill(SkillId::new(id)),
                mods: trpg_core::TimedMods::default(),
                until: trpg_core::Phase::Enemy,
            });
        }
    });
    let mut s = BattleScreen::new(state);
    step(&mut s, &mut c, &[Action::Info]);
    let buf = render(&s, &c);
    // Effects: three rows each from row 7; the third isn't listed.
    let name = |y| info_text(&buf, 37, y, 18);
    assert_eq!(name(7), "Brace");
    assert_eq!(name(10), "Fortify");
    assert_eq!(name(13), "");
    // Skills: two rows each from row 16; the seventh isn't listed.
    let rows: Vec<String> = (16..29).map(|y| info_text(&buf, 29, y, 26)).collect();
    let listed = rows
        .iter()
        .filter(|r| r.starts_with("P ") || r.starts_with("A "))
        .count();
    assert_eq!(listed, 6, "{rows:?}");
}

/// The map scene (ADR-0038) while choosing who to shove: the skill's
/// targets are an attack range, the user stands where it will act from and
/// the cursor is on the target.
#[test]
fn the_scene_marks_who_a_skill_can_target() {
    let mut c = ctx();
    let state = battle(&c, |units| {
        units[0].pos = p(6, 2);
        learn(&c, &mut units[0], "shove");
    });
    let mut s = lord_menu(&mut c, state);
    focus_entry(&mut s, &mut c, MenuEntry::Skill);
    step(&mut s, &mut c, &[Action::Confirm]);
    let Mode::List { menu, .. } = s.mode() else {
        panic!("{:?}", s.mode());
    };
    let choices = menu.skills();
    let i = choices.iter().position(|c| c.skill.0 == "shove").unwrap();
    // The skill list: no cursor, no range.
    let scene = s.scene(&c);
    assert_eq!(scene.cursor, None);
    assert_eq!(scene.tinted(range::ATTACK), [] as [trpg_core::Pos; 0]);
    focus_line(&mut s, &mut c, i);
    step(&mut s, &mut c, &[Action::Confirm]);
    assert!(matches!(s.mode(), Mode::SkillTarget(_)), "{:?}", s.mode());
    let scene = s.scene(&c);
    // The raider above and the brigand to the right of (7, 2).
    assert_eq!(scene.tinted(range::ATTACK), [p(7, 1), p(8, 2)]);
    for kind in [range::DANGER, range::MOVE, range::HEAL] {
        assert!(scene.tinted(kind).is_empty(), "{kind:?}");
    }
    assert_eq!(scene.unit(UnitId(1)).map(|u| u.pos), Some(p(7, 2)));
    assert_eq!(scene.cursor.map(|c| c.pos), Some(p(7, 1)));
    assert_eq!(scene.path, [] as [trpg_core::Pos; 0]);
}

/// The lord (knowing Brace too) moved one tile right from `from`, its
/// `Skill` menu open and the focus on `skill`; `edit` applied to the units
/// first.
fn lord_skill_focused(
    c: &mut Ctx,
    from: Pos,
    skill: &str,
    edit: impl FnOnce(&mut Vec<trpg_core::Unit>),
) -> BattleScreen {
    let state = battle(c, |units| {
        units[0].pos = from;
        learn(c, &mut units[0], "brace");
        edit(units);
    });
    let mut s = lord_menu(c, state);
    focus_entry(&mut s, c, MenuEntry::Skill);
    step(&mut s, c, &[Action::Confirm]);
    let Mode::List { menu, .. } = s.mode() else {
        panic!("{:?}", s.mode());
    };
    let i = menu.skills().iter().position(|l| l.skill.0 == skill);
    focus_line(&mut s, c, i.expect("the lord knows the skill"));
    s
}

/// Every tile of `s`'s map within 2 tiles of `dest`, not `dest`, in row
/// order: worked out here, not by the core's helper.
fn within_2(s: &BattleScreen, dest: Pos) -> Vec<Pos> {
    let mut tiles: Vec<Pos> = s
        .state()
        .map()
        .tiles
        .positions()
        .filter(|&t| t != dest && Pos::manhattan(t, dest) <= 2)
        .collect();
    tiles.sort_by_key(|t| (t.y, t.x));
    tiles
}

/// The scene's heal range, in row order.
fn heal_range(s: &BattleScreen, c: &Ctx) -> Vec<Pos> {
    let mut tiles = s.scene(c).tinted(range::HEAL);
    tiles.sort_by_key(|t| (t.y, t.x));
    tiles
}

/// Inspire focused in the `Skill` menu shows its reach on the map (ticket
/// 0482): the 12 tiles within 2 of the lord's path end, not its own tile.
#[test]
fn a_focused_area_skill_shows_its_reach() {
    let mut c = ctx();
    let s = lord_skill_focused(&mut c, p(3, 5), "inspire", |_| {});
    let shown = heal_range(&s, &c);
    assert_eq!(shown, within_2(&s, p(4, 5)));
    assert_eq!(shown.len(), 12);
    assert!(!shown.contains(&p(4, 5)));
    for kind in [range::MOVE, range::ATTACK] {
        assert!(s.scene(&c).tinted(kind).is_empty(), "{kind:?}");
    }
}

/// At the map's edge the reach stops at it: from (1, 6), on an 8-row map,
/// the column left of the map and the row below it are left out.
#[test]
fn an_area_skills_reach_stops_at_the_map_edge() {
    let mut c = ctx();
    let s = lord_skill_focused(&mut c, p(0, 6), "inspire", |_| {});
    let shown = heal_range(&s, &c);
    assert_eq!(shown, within_2(&s, p(1, 6)));
    assert_eq!(shown.len(), 10);
}

/// Moving the focus to a skill with no area (Brace, on the user only)
/// clears the reach; moving back shows it again.
#[test]
fn a_skill_with_no_area_shows_no_reach() {
    let mut c = ctx();
    let mut s = lord_skill_focused(&mut c, p(3, 5), "brace", |_| {});
    assert_eq!(heal_range(&s, &c), [] as [Pos; 0]);
    let Mode::List { menu, .. } = s.mode() else {
        panic!("{:?}", s.mode());
    };
    let i = menu.skills().iter().position(|l| l.skill.0 == "inspire");
    focus_line(&mut s, &mut c, i.unwrap());
    assert_eq!(heal_range(&s, &c).len(), 12);
}

/// The reach shown is the one the skill uses: after Confirm every ally
/// standing in it is inspired, and nobody else.
#[test]
fn every_ally_in_the_shown_reach_gets_the_buff() {
    let mut c = ctx();
    // The lord ends at (4, 5): the knight (4, 6) and the archer, moved to
    // (5, 4), are within 2; the mage, moved to (0, 4), is not.
    let mut s = lord_skill_focused(&mut c, p(3, 5), "inspire", |units| {
        units[2].pos = p(5, 4);
        let mage = units.len() - 1;
        units[mage].pos = p(0, 4);
    });
    let shown = heal_range(&s, &c);
    // The other player units (the lord, not moved yet in the state, still
    // stands at (3, 5)).
    let player =
        |u: &&trpg_core::Unit| u.faction == trpg_core::Faction::Player && u.id != UnitId(1);
    let mut reached: Vec<UnitId> = s
        .state()
        .units()
        .iter()
        .filter(player)
        .filter(|u| shown.contains(&u.pos))
        .map(|u| u.id)
        .collect();
    reached.sort();
    assert_eq!(reached, [UnitId(2), UnitId(3)]);
    step(&mut s, &mut c, &[Action::Confirm]);
    let source = trpg_core::EffectSource::Skill(SkillId::new("inspire"));
    let mut inspired: Vec<UnitId> = s
        .state()
        .units()
        .iter()
        .filter(|u| u.effects.iter().any(|e| e.source == source))
        .map(|u| u.id)
        .collect();
    inspired.sort();
    assert_eq!(inspired, reached);
}

/// The menu window painted over the map view of `buf`: from its top-left
/// corner (`┌` with a border right of it and below it) to its bottom-right.
fn window(buf: &GlyphBuffer) -> crate::glyph_buffer::Rect {
    let view = super::layout::MAP_VIEW;
    let at = |x, y| buf.get(x, y).map_or(' ', |c| c.glyph);
    let (x, y) = (view.y..view.y + view.h)
        .flat_map(|y| (view.x..view.x + view.w).map(move |x| (x, y)))
        .find(|&(x, y)| at(x, y) == '┌' && at(x + 1, y) == '─' && at(x, y + 1) == '│')
        .expect("a window over the map");
    let right = (x..view.x + view.w).find(|&x| at(x, y) == '┐');
    let bottom = (y..view.y + view.h).find(|&y| at(x, y) == '└');
    let (right, bottom) = (right.unwrap(), bottom.unwrap());
    crate::glyph_buffer::Rect::new(x, y, right - x + 1, bottom - y + 1)
}

/// With Inspire focused, the Skill list goes beside its reach, not over it
/// (ticket 0492): no tile of the scene's heal range is under the window.
#[test]
fn the_skill_list_keeps_clear_of_the_focused_reach() {
    let mut c = ctx();
    let s = lord_skill_focused(&mut c, p(3, 5), "inspire", |_| {});
    let buf = render(&s, &c);
    let list = window(&buf);
    let scene = s.scene(&c);
    let reach = heal_range(&s, &c);
    assert_eq!(reach.len(), 12);
    for tile in reach {
        let cells = c
            .game
            .map_skin
            .tile_cells(&scene, super::layout::MAP_VIEW, tile)
            .expect("the reach is in view");
        assert_eq!(list.intersect(&cells), None, "{tile:?} under {list:?}");
    }
    // Just past the reach: one cell right of its right edge, 2 tiles
    // right of the lord's path end at (4, 5).
    let end = c
        .game
        .map_skin
        .tile_cells(&scene, super::layout::MAP_VIEW, p(6, 5));
    assert_eq!(list.x, end.unwrap().x + 2 + 1);
}

/// A skill with no area leaves the list where every menu goes: one cell
/// right of the unit's tile.
#[test]
fn a_skill_with_no_area_leaves_the_list_beside_the_unit() {
    let mut c = ctx();
    let s = lord_skill_focused(&mut c, p(3, 5), "brace", |_| {});
    let list = window(&render(&s, &c));
    let scene = s.scene(&c);
    let unit = c
        .game
        .map_skin
        .tile_cells(&scene, super::layout::MAP_VIEW, p(4, 5));
    let unit = unit.unwrap();
    assert_eq!(list.x, unit.x + unit.w + 1);
}

#[test]
fn a_skill_aimed_at_a_unit_tops_the_side_panel_with_its_preview() {
    let mut c = ctx();
    let state = battle(&c, |units| {
        units[0].pos = p(6, 2);
        learn(&c, &mut units[0], "shove");
    });
    let mut s = lord_menu(&mut c, state);
    focus_entry(&mut s, &mut c, MenuEntry::Skill);
    step(&mut s, &mut c, &[Action::Confirm]);
    let Mode::List { menu, .. } = s.mode() else {
        panic!("{:?}", s.mode());
    };
    let i = menu.skills().iter().position(|c| c.skill.0 == "shove");
    focus_line(&mut s, &mut c, i.expect("Shove"));
    step(&mut s, &mut c, &[Action::Confirm]);
    assert!(matches!(s.mode(), Mode::SkillTarget(_)), "{:?}", s.mode());
    let panel = s.view(&c).panel.expect("the side panel");
    // Shove, then the line over the help bar too (1286); the raider's
    // HP line is as ever.
    let preview = panel.preview.expect("the preview");
    assert_eq!(preview.title, "Shove");
    assert!(preview.text.starts_with("Shove on Raider (8 → 7 uses)"));
    let raider = panel.unit.expect("the raider");
    assert_eq!(raider.hp_then, None);
}
