//! Tests of the battle screen's dialogue triggers (ticket 0705): scenes
//! queued with the banners, scenes inside a combat's playback (the rogue's
//! line before the combat, its last words before it fades) and `Talk`.

use crate::screens::battle::testing::Values as _;
use insta::assert_snapshot;
use trpg_content::character_unit;
use trpg_core::{
    BattleSetup, CharacterId, Faction, Objective, Phase, Pos, Trigger, TriggerWhen, Unit, UnitId,
};

use super::mode::{Effect, MenuEntry, Mode, Selection, entries_at, step};
use super::testing::{quick_units, setup, through_ai_phases};
use super::*;
use crate::harness::Harness;
use crate::screen::tests::ctx;
use crate::words::Words;

/// The Quick Battle's rogue: an enemy the lord can talk to, which joins if
/// defeated.
const ROGUE: &str = "test_rogue";

/// Where the rogue stands in these tests: right of the lord at (3, 5).
const ROGUE_AT: Pos = Pos::new(4, 5);

/// The Quick Battle's first six units (without its elemental and its mage,
/// which stand where these tests put the rogue and its like), with the
/// rogue (unit 7, an enemy with `rogue_hp` HP) next to the lord, and the
/// Quick Battle's triggers.
fn rogue_setup(c: &Ctx, rogue_hp: StatValue) -> BattleSetup {
    let (map, mut units) = quick_units(c);
    units.truncate(6);
    let def = &c.game.content.characters.characters[&CharacterId(ROGUE.into())];
    let classes = &c.game.content.classes;
    let mut rogue = character_unit(
        def,
        UnitId(7),
        classes,
        &c.game.content.items,
        Faction::Enemy,
        ROGUE_AT,
    )
    .unwrap_or_else(|e| panic!("{e}"));
    rogue.hp = rogue_hp;
    units.push(rogue);
    BattleSetup {
        triggers: c.game.content.battles[QUICK_BATTLE].triggers.clone(),

        ..setup(c, map, units, Objective::Rout { turn_limit: None })
    }
}

fn rogue_battle(c: &Ctx, rogue_hp: StatValue) -> BattleState {
    BattleState::new(rogue_setup(c, rogue_hp)).0
}

/// One frame of `dt` seconds with `actions`; the screen's answer.
fn frame(s: &mut BattleScreen, c: &mut Ctx, actions: &[Action], dt: f32) -> String {
    format!(
        "{:?}",
        s.update(c, &FrameInput::new(actions.to_vec(), dt, vec![]))
    )
}

// ---- The scene queue -----------------------------------------------------------

/// A turn-start trigger for `turn`'s player phase, on the test scene.
fn turn_start(turn: u32) -> Trigger {
    Trigger {
        when: TriggerWhen::TurnStart {
            turn,
            phase: Phase::Player,
        },
        scene: "test_turn_3".into(),
        once: true,
    }
}

#[test]
fn a_scene_at_the_battles_start_plays_after_the_banner_and_tips_wait() {
    let mut c = ctx();
    let (map, units) = quick_units(&c);
    let (state, events) = BattleState::new(BattleSetup {
        triggers: vec![turn_start(1)],
        ..setup(&c, map, units, Objective::Rout { turn_limit: None })
    });
    let mut s = BattleScreen::start(state, &events);
    // The objective's banner first (0481), then the events' order: the
    // phase starts (its banner), then the scene.
    assert!(s.banner().is_some());
    assert_eq!(s.queued_scene(), None);
    assert_eq!(frame(&mut s, &mut c, &[Action::Confirm], 0.0), "None");
    assert!(s.banner().is_some());
    assert_eq!(s.queued_scene(), None);
    assert_eq!(frame(&mut s, &mut c, &[], 0.0), "None");
    assert_eq!(s.shown_tip(), None);
    assert_eq!(
        frame(&mut s, &mut c, &[Action::Confirm], 0.0),
        "Push(dialogue)"
    );
    assert_eq!(s.banner(), None);
    assert_eq!(s.shown_tip(), None);
    assert_eq!(s.queued_scene(), None);
    assert_eq!(frame(&mut s, &mut c, &[], 0.0), "None");
    // Without events, `start` has only the objective's banner (0481).
    let q = quick_battle(&c.game.content).unwrap();
    let s = BattleScreen::start(q, &[]);
    assert_eq!(s.queued_scene(), None);
    assert_eq!(s.banner().map(|b| b.kind), Some(BannerKind::Objective));
}

#[test]
fn a_turn_start_scene_waits_for_its_phase_banner() {
    let mut c = ctx();
    let (map, units) = quick_units(&c);
    let state = BattleState::new(BattleSetup {
        triggers: vec![turn_start(2)],
        ..setup(&c, map, units, Objective::Rout { turn_limit: None })
    })
    .0;
    let mut s = BattleScreen::new(state);
    s.apply(&Command::EndPhase);
    // The enemy phase's banner closes, the enemies act, the phase ends.
    assert_eq!(frame(&mut s, &mut c, &[Action::Confirm], 0.0), "None");
    through_ai_phases(&mut s, &mut c, 30.0);
    assert!(matches!(
        s.banner().map(|b| b.kind),
        Some(banner::BannerKind::Phase {
            phase: Phase::Player,
            turn: 2
        })
    ));
    assert_eq!(s.queued_scene(), None, "behind the banner");
    assert_eq!(s.help(&c), "f skip");
    // Closing it plays the scene at once.
    assert_eq!(
        frame(&mut s, &mut c, &[Action::Confirm], 0.0),
        "Push(dialogue)"
    );
    assert_eq!(s.banner(), None);
    assert_eq!(frame(&mut s, &mut c, &[], 0.0), "None");
}

// ---- Talk ----------------------------------------------------------------------

/// The lord selected, kept where it stands: its action menu.
fn lord_menu(state: &BattleState) -> Mode {
    let sel = Selection::new(state, UnitId(1)).unwrap();
    step(Mode::Selected(sel), Action::Confirm, Pos::new(3, 5), state).0
}

#[test]
fn talk_is_offered_next_to_someone_to_talk_to_and_picks_a_target() {
    let c = ctx();
    let s = rogue_battle(&c, 22);
    let menu = lord_menu(&s);
    let Mode::ActionMenu { menu, .. } = &menu else {
        panic!("{menu:?}");
    };
    let entries = menu.values();
    assert_eq!(
        entries,
        &[
            MenuEntry::Attack,
            MenuEntry::Arts,
            MenuEntry::Talk,
            MenuEntry::Skill,
            MenuEntry::Item,
            MenuEntry::Equip,
            MenuEntry::Wait
        ]
    );
    assert_eq!(menu.focus(), 0, "Attack stays the default");
    assert_eq!(
        crate::widgets::menu::english(&menu.items()[2].label),
        "Talk"
    );
    // Talk (past the dimmed Arts): the rogue, the cursor on it.
    let (mode, _) = step(lord_menu(&s), Action::CursorDown, Pos::new(3, 5), &s);
    let (mode, effect) = step(mode, Action::CursorDown, Pos::new(3, 5), &s);
    let (mode, effect2) = step(mode, Action::Confirm, Pos::new(3, 5), &s);
    assert_eq!((effect, effect2), (Effect::None, Effect::Cursor(ROGUE_AT)));
    assert!(matches!(&mode, Mode::TalkTarget(t) if t.targets == [UnitId(7)] && t.index == 0));
    assert_eq!(mode.drawn_pos(UnitId(1)), Some(Pos::new(3, 5)));
    assert_eq!(mode.selection().map(|s| s.unit), Some(UnitId(1)));
    // Cycling one target stays on it; other keys do nothing.
    let (mode, effect) = step(mode, Action::NextUnit, ROGUE_AT, &s);
    assert_eq!(effect, Effect::Cursor(ROGUE_AT));
    let (mode, effect) = step(mode, Action::Info, ROGUE_AT, &s);
    assert_eq!(effect, Effect::Cursor(ROGUE_AT));
    // Cancel: the menu, on Talk, the cursor back on the lord.
    let (back, effect) = step(mode.clone(), Action::Cancel, ROGUE_AT, &s);
    assert_eq!(effect, Effect::Cursor(Pos::new(3, 5)));
    let Mode::ActionMenu { menu, .. } = &back else {
        panic!("{back:?}");
    };
    let entries = menu.values();
    assert_eq!(entries[menu.focus()], MenuEntry::Talk);
    // Confirm: the talk, which keeps the unit's move and action open.
    let sel = mode.selection().cloned().unwrap();
    let (after, effect) = step(mode, Action::Confirm, ROGUE_AT, &s);
    assert_eq!(after, Mode::default());
    assert_eq!(
        effect,
        Effect::ApplyStay(
            Command::Talk {
                unit: UnitId(1),
                dest: Pos::new(3, 5),
                target: UnitId(7),
            },
            Box::new(sel)
        )
    );
    // Nobody to talk to from elsewhere, or for the knight.
    let mut sel = Selection::new(&s, UnitId(1)).unwrap();
    sel.path = vec![Pos::new(3, 5), Pos::new(3, 4)];
    assert!(!entries_at(&s, &sel).contains(&MenuEntry::Talk));
    let knight = Selection::new(&s, UnitId(2)).unwrap();
    assert!(!entries_at(&s, &knight).contains(&MenuEntry::Talk));
}

#[test]
fn talk_cycles_between_several_targets() {
    let c = ctx();
    let mut setup = rogue_setup(&c, 22);
    // Two more rogue-like enemies, below and left of the lord, each with
    // its own talk: three targets, in unit order.
    for (id, pos, who) in [
        (8, Pos::new(3, 6), "extra_1"),
        (9, Pos::new(2, 5), "extra_2"),
    ] {
        let mut other: Unit = setup.units[6].clone();
        other.id = UnitId(id);
        other.pos = pos;
        other.character = Some(CharacterId(who.into()));
        setup.units.push(other);
        setup.triggers.push(Trigger {
            when: TriggerWhen::Talk {
                a: CharacterId("test_lord".into()),
                b: CharacterId(who.into()),
            },
            scene: "test_talk".into(),
            once: true,
        });
    }
    let s = BattleState::new(setup).0;
    let (mode, _) = step(lord_menu(&s), Action::CursorDown, Pos::new(3, 5), &s);
    let (mode, _) = step(mode, Action::CursorDown, Pos::new(3, 5), &s);
    let (mode, _) = step(mode, Action::Confirm, Pos::new(3, 5), &s);
    let at = |effect| match effect {
        Effect::Cursor(p) => p,
        other => panic!("{other:?}"),
    };
    let (mode, effect) = step(mode, Action::CursorRight, ROGUE_AT, &s);
    assert_eq!(at(effect), Pos::new(3, 6));
    let (mode, effect) = step(mode, Action::PrevUnit, Pos::new(3, 6), &s);
    assert_eq!(at(effect), ROGUE_AT);
    // Back from the first: the last.
    let (mode, effect) = step(mode, Action::CursorUp, ROGUE_AT, &s);
    assert_eq!(at(effect), Pos::new(2, 5));
    // On from the last: the first.
    let (_, effect) = step(mode, Action::NextUnit, Pos::new(2, 5), &s);
    assert_eq!(at(effect), ROGUE_AT);
}

#[test]
fn talking_plays_the_scene_and_keeps_the_units_turn() {
    let mut c = ctx();
    let mut s = BattleScreen::new(rogue_battle(&c, 22));
    s.cursor.jump(Pos::new(3, 5));
    // Select the lord, stay, Talk (past Arts), the rogue.
    let down = Action::CursorDown;
    for a in [Action::Confirm, Action::Confirm, down, down] {
        frame(&mut s, &mut c, &[a], 0.0);
    }
    frame(&mut s, &mut c, &[Action::Confirm], 0.0);
    assert!(matches!(s.mode(), Mode::TalkTarget(_)), "{:?}", s.mode());
    assert_eq!(s.help(&c), "arrows next target · f talk · d back");
    assert_eq!(
        frame(&mut s, &mut c, &[Action::Confirm], 0.0),
        "Push(dialogue)"
    );
    // Nobody changes sides; the lord hasn't used its turn: its menu is
    // open again, with no Talk (it has been said).
    assert_eq!(s.state().unit(UnitId(7)).unwrap().faction, Faction::Enemy);
    assert_eq!(s.state().recruited(), []);
    assert!(!s.state().unit(UnitId(1)).unwrap().acted);
    assert_eq!(s.history().len(), 1);
    let Mode::ActionMenu { menu, .. } = s.mode() else {
        panic!("{:?}", s.mode());
    };
    let entries = menu.values();
    assert!(!entries.contains(&MenuEntry::Talk));
    assert_eq!(entries[menu.focus()], MenuEntry::Attack);
    // Then it acts as usual.
    s.apply(&Command::act(
        UnitId(1),
        Pos::new(3, 5),
        trpg_core::UnitAction::Wait,
    ));
    assert!(s.state().unit(UnitId(1)).unwrap().acted);
    assert_eq!(s.history().len(), 2);
}

// ---- In a combat: harness ------------------------------------------------------

/// The rogue battle in the harness, with the lord attacking the rogue with
/// its iron sword (select, stay, Attack, the first weapon, the rogue).
fn lord_attacks_rogue(rogue_hp: StatValue) -> Harness {
    let c = ctx();
    let mut h = Harness::with_screen(Box::new(BattleScreen::new(rogue_battle(&c, rogue_hp))));
    // The cursor starts on the lord.
    h.keys("f f f f f");
    h
}

/// Cells `x..x + w` of row `y`.
fn text(h: &Harness, x: i32, y: i32, w: i32) -> String {
    let buf = h.game().buffer();
    (x..x + w)
        .map(|x| buf.get(x, y).map_or(' ', |c| c.glyph))
        .collect()
}

/// Whether some row shows `s`.
fn shows(h: &Harness, s: &str) -> bool {
    let (cols, rows) = (crate::console::PC_COLS, crate::console::PC_ROWS);
    (0..rows).any(|y| text(h, 0, y, cols).contains(s))
}

/// Reads through a one-line scene just pushed: reveal, then next.
fn read_line(h: &mut Harness) {
    h.keys("f f");
}

/// Ends a one-line scene already shown in full.
fn close_line(h: &mut Harness) {
    h.keys("f");
}

/// The rogue's line waits in a combat's playback: with combat animations
/// on the stage is up behind it, off the plain box.
#[test]
fn a_scene_in_a_combat_plays_over_the_stage_or_the_plain_box() {
    let on = lord_attacks_rogue(22);
    let fight_box = |h: &Harness| h.battle().and_then(|b| b.view(h.game().ctx()).fight_box);
    let view = on.battle().and_then(|b| b.stage_view(on.game().ctx()));
    let names = view.map(|v| v.fighters.map(|f| f.name));
    assert_eq!(
        names,
        Some(["Test Lord".to_owned(), "Test Rogue".to_owned()])
    );
    assert!(on.snapshot().contains("battlebacks/fields.png"));
    assert_eq!(fight_box(&on), None);

    let c = ctx();
    let mut off = Harness::with_screen(Box::new(BattleScreen::new(rogue_battle(&c, 22))));
    off.ctx_mut()
        .change_settings(|s| s.game.combat_animations = false)
        .unwrap();
    off.keys("f f f f f");
    assert_eq!(off.screens(), ["battle", "dialogue"]);
    let battle = off.battle().unwrap();
    assert!(matches!(battle.mode(), Mode::Combat(_)));
    assert_eq!(battle.stage_view(off.game().ctx()), None);
    assert!(!off.snapshot().contains("battlebacks/"));
    let names = fight_box(&off).map(|b| b.sides.map(|f| f.name));
    assert_eq!(
        names,
        Some(["Test Lord".to_owned(), "Test Rogue".to_owned()])
    );
}

#[test]
fn engaging_the_rogue_plays_its_line_over_the_map_then_the_combat() {
    // At full HP (22): the lord's attack leaves it standing at half or less.
    let mut h = lord_attacks_rogue(22);
    assert_eq!(h.screens(), ["battle", "dialogue"]);
    h.wait(1.0);
    assert!(shows(&h, "You picked the wrong fort to storm."));
    assert_snapshot!(h.snapshot());
    close_line(&mut h);
    // Back to the combat, from its start.
    assert_eq!(h.screens(), ["battle"]);
    assert!(shows(&h, "d skip · hold f fast"), "{}", h.snapshot());
    assert!(shows(&h, "Test Lord"));
    // After the strikes: its half-HP line, then the end of the combat.
    h.wait(10.0);
    assert_eq!(h.screens(), ["battle", "dialogue"]);
    h.wait(1.0);
    assert!(shows(&h, "That all you've got?"), "{}", h.snapshot());
    close_line(&mut h);
    h.wait(2.0);
    assert!(shows(&h, "Space end turn"));
    assert_eq!(h.screens(), ["battle"]);
}

#[test]
fn a_fallen_rogue_says_its_last_words_before_it_fades() {
    let mut h = lord_attacks_rogue(1);
    read_line(&mut h);
    assert_eq!(h.screens(), ["battle"]);
    // The first hit fells it: its last words, while it is still drawn.
    h.wait(2.0);
    assert_eq!(h.screens(), ["battle", "dialogue"]);
    h.wait(1.0);
    assert!(shows(
        &h,
        "Should have taken the other job... Fine. You win. I'm yours."
    ));
    assert_snapshot!(h.snapshot());
    close_line(&mut h);
    assert_eq!(h.screens(), ["battle"]);
    let rogue = h.unit_at(ROGUE_AT).expect("still on the map");
    assert_eq!(rogue.label, "Ro");
    // Its fall only just begun: not faded yet.
    assert!(rogue.fade < 0.25, "{}", rogue.fade);
    // Then it fades and the battle goes on.
    h.wait(3.0);
    assert_eq!(h.unit_at(ROGUE_AT), None);
    assert!(shows(&h, "Space end turn"));
}

#[test]
fn skipping_a_combat_still_stops_for_its_scenes() {
    let mut h = lord_attacks_rogue(1);
    read_line(&mut h);
    // Skip: straight to the last words, then to the end.
    h.keys("d");
    assert_eq!(h.screens(), ["battle", "dialogue"]);
    h.wait(1.0);
    assert!(shows(
        &h,
        "Should have taken the other job... Fine. You win. I'm yours."
    ));
    // Shown in full already: one press ends it.
    h.keys("f");
    assert_eq!(h.screens(), ["battle"]);
    // Then the lord's EXP bar (0602), and browsing again.
    h.wait(3.0);
    assert!(shows(&h, "Space end turn"), "{}", h.snapshot());
}

#[test]
fn a_scene_waits_for_the_exp_bar() {
    let mut c = ctx();
    let (map, mut units) = quick_units(&c);
    units[0].pos = Pos::new(6, 2);
    units[0].hp = 5;
    units[1].pos = Pos::new(6, 4);
    units[1].learned.insert(trpg_core::SpellId::new("heal"));
    let state = BattleState::new(BattleSetup {
        triggers: vec![Trigger {
            when: TriggerWhen::UnitEntersArea {
                who: trpg_core::Who::Faction(Faction::Player),
                area: trpg_core::TileRect {
                    x: 6,
                    y: 3,
                    w: 1,
                    h: 1,
                },
            },
            scene: "test_fort".into(),
            once: true,
        }],
        ..setup(&c, map, units, Objective::Rout { turn_limit: None })
    })
    .0;
    let mut s = BattleScreen::new(state);
    // The knight steps onto the area and heals the lord: the scene, then
    // the knight's EXP bar.
    s.apply(&Command::act(
        UnitId(2),
        Pos::new(6, 3),
        trpg_core::UnitAction::Cast {
            spell: trpg_core::SpellId::new("heal"),
            target: trpg_core::CastTarget::Unit(UnitId(1)),
            active: None,
        },
    ));
    assert!(s.progress().is_some());
    assert_eq!(s.queued_scene(), None, "after the EXP bar");
    assert_eq!(frame(&mut s, &mut c, &[], 0.0), "None");
    let bar = super::progress::PROGRESS_TIMINGS;
    let after = frame(&mut s, &mut c, &[], bar.exp_fill + bar.exp_hold + 0.1);
    assert!(s.progress().is_none());
    assert_eq!(after, "Push(dialogue)");
}

#[test]
fn the_rewind_list_names_a_talk() {
    let c = ctx();
    let mut s = BattleScreen::new(rogue_battle(&c, 22));
    s.apply(&Command::Talk {
        unit: UnitId(1),
        dest: Pos::new(3, 5),
        target: UnitId(7),
    });
    let replayed = s.history().replay();
    assert_eq!(
        rewind::describe(&replayed[0], Words::ENGLISH),
        "Turn 1 · Test Lord talked to Test Rogue"
    );
}

// ---- Who a scene plays for (0715) ----------------------------------------------

/// One line if the rogue is on the map, another if it isn't; and a scene
/// with lines only for the rogue.
const WHO: &str = "\
@scene who
@if test_rogue
> The rogue is watching.
@else
> Nobody is watching.
@endif
@end

@scene only_the_rogue
@if test_rogue
> The rogue again.
@endif
@end
";

/// Acceptance (0715): a trigger's scene plays for the characters on the
/// map when it fired. Before the combat that fells the rogue it is still
/// there, though the battle has it fallen already; in every scene after,
/// it is gone, and a scene with lines only for it isn't played at all.
#[test]
fn a_scene_plays_for_those_on_the_map_when_it_fired() {
    let mut c = ctx();
    let scenes = trpg_content::dialogue::from_sources(&[("t.dlg", WHO)], None, None, None, None)
        .unwrap_or_else(|e| panic!("{e:?}"));
    c.game.content.dialogue.scenes.extend(scenes.scenes);
    let trigger = |when, scene: &str| Trigger {
        when,
        scene: scene.into(),
        once: true,
    };
    let enemy_phase = TriggerWhen::TurnStart {
        turn: 1,
        phase: Phase::Enemy,
    };
    let engaged = TriggerWhen::CombatStart {
        unit: CharacterId("test_lord".into()),
        against: None,
    };
    let setup = BattleSetup {
        triggers: vec![
            trigger(engaged, "who"),
            trigger(enemy_phase.clone(), "only_the_rogue"),
            trigger(enemy_phase, "who"),
        ],
        ..rogue_setup(&c, 1)
    };
    let mut s = BattleScreen::new(BattleState::new(setup).0);
    let text = |scene: Option<DialogueScreen>| {
        let scene = scene.unwrap_or_else(|| panic!("no scene"));
        scene.player().current().text.map(String::from)
    };
    s.apply(&Command::act(
        UnitId(1),
        Pos::new(3, 5),
        trpg_core::UnitAction::Attack {
            target: UnitId(7),
            slot: 0,
            active: None,
            art: None,
        },
    ));
    assert!(s.state().unit(UnitId(7)).is_none(), "the rogue fell");
    assert_eq!(
        text(s.next_scene(&c)).as_deref(),
        Some("The rogue is watching.")
    );
    // The combat and the EXP bar play out.
    for _ in 0..10 {
        frame(&mut s, &mut c, &[], 5.0);
    }
    assert!(!s.playing() && s.progress().is_none());
    s.apply(&Command::EndPhase);
    assert!(s.banner().is_some());
    s.queue.pop_front();
    // The scene with lines only for the rogue is taken and dropped.
    assert_eq!(s.queued_scene(), Some("only_the_rogue"));
    assert!(s.next_scene(&c).is_none());
    assert_eq!(s.queued_scene(), Some("who"));
    assert_eq!(
        text(s.next_scene(&c)).as_deref(),
        Some("Nobody is watching.")
    );
    assert_eq!(s.queued_scene(), None);
}

// ---- The place behind a scene (0732) -------------------------------------------

/// A battle's scene plays over the battle as it stands: the dialogue
/// screen has it for `@place battle`, the whole map with every unit where
/// it is drawn, and (naming no place) shows the battle map below.
#[test]
fn a_battles_scene_has_the_battle_as_it_stands_for_its_place() {
    let mut c = ctx();
    let (map, units) = quick_units(&c);
    let (state, events) = BattleState::new(BattleSetup {
        triggers: vec![turn_start(1)],
        ..setup(&c, map, units, Objective::Rout { turn_limit: None })
    });
    let mut s = BattleScreen::start(state, &events);
    let place = s.place();
    assert_eq!(place.tiles, s.state().map().tiles);
    let drawn: Vec<Pos> = place.units.iter().map(|u| u.pos).collect();
    let standing: Vec<Pos> = s.state().units().iter().map(|u| u.pos).collect();
    assert_eq!(drawn, standing);
    assert_ne!(drawn, [] as [trpg_core::Pos; 0]);
    // Past the objective's banner (0481), then the phase banner.
    let input = FrameInput::new(vec![Action::Confirm], 0.0, vec![]);
    assert!(matches!(s.update(&mut c, &input), Transition::None));
    let Transition::Push(screen) = s.update(&mut c, &input) else {
        panic!("no scene");
    };
    let any = screen.as_any();
    let Some(dialogue) = any.and_then(|a| a.downcast_ref::<DialogueScreen>()) else {
        panic!("not a dialogue screen");
    };
    assert_eq!(dialogue.battle(), Some(&place));
    let view = dialogue.view(&c);
    assert!(view.overlay);
    assert_eq!(view.place, None);
}

/// Ticket 1296: a scene fired by a combat and waiting in its playback
/// (the rogue's half-HP line, after its engage line) is kept loaded,
/// though its trigger is spent.
#[test]
fn a_scene_waiting_in_a_combat_is_kept_loaded() {
    let mut h = lord_attacks_rogue(22);
    close_line(&mut h);
    let scene = &h.game().ctx().game.content.dialogue.scenes["test_rogue_half"];
    let line = scene.lines()[0];
    let (id, text) = (line.id.clone(), line.text.to_owned());
    h.ctx_mut().set_voice_manifest(&format!(
        "(clips: [(line: \"{id}\", spoken: \"{text}\", voice: \"v\", made_by: Recorded(actor: \"a\"))])"
    ));
    assert_eq!(h.ctx_mut().take_warnings(), [] as [String; 0]);
    let battle = h.battle().expect("the battle");
    assert!(matches!(battle.mode(), Mode::Combat(_)));
    let half = battle
        .state()
        .triggers()
        .iter()
        .position(|t| t.scene == "test_rogue_half");
    assert!(half.is_some_and(|i| battle.state().has_fired(i)));
    let lines = battle.coming_scene_lines(h.game().ctx());
    assert!(lines.contains(&id), "{lines:?}");
}
