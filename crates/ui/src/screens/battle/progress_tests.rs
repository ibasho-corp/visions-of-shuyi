//! Harness tests of the EXP bar and level-up screen (ticket 0602): a lord
//! one EXP short of a level up attacks, the playback is skipped, the EXP
//! bar fills and wraps, the level-up page shows exactly the `LeveledUp`
//! event's numbers and closes on Confirm, and the battle is the one `core`
//! made; a class mastery; a heal (no playback) goes straight to the EXP bar.

use insta::assert_snapshot;
use trpg_core::{
    BattleState, CastTarget, ClassRecord, Command, Event, Phase, Pos, SpellId, StatKind,
    UnitAction, UnitId,
};

use super::banner::Banner;
use super::layout::MAP_VIEW;
use super::mode::Mode;
use super::progress::{PROGRESS_TIMINGS, Page};
use super::testing::{answer, battle, quick_units, wait};
use super::view::{ExpView, GainsView, ProgressView, StatGainView};
use super::{BattleScreen, Queued};
use crate::harness::{FRAME_DT, Harness};
use crate::input::Action;
use crate::screen::tests::ctx;
use crate::screen::{Ctx, FrameInput, Screen};
use trpg_content::TipTrigger;

/// Seconds the EXP bar is up.
const EXP_S: f32 = PROGRESS_TIMINGS.exp_fill + PROGRESS_TIMINGS.exp_hold;

/// The skirmish (the lord at (6, 2), the brigand at (8, 2) with 20 HP),
/// the lord with `exp` EXP and its Exile record `record`.
fn skirmish(c: &Ctx, exp: u32, record: Option<ClassRecord>) -> BattleState {
    let (map, mut units) = quick_units(c);
    units[0].pos = Pos::new(6, 2);
    units[0].exp = exp;
    if let Some(r) = record {
        let class = units[0].class.clone();
        units[0].class_records.insert(class, r);
    }
    units[2].pos = Pos::new(8, 4);
    battle(c, map, units)
}

/// The lord's sword attack on the brigand from (7, 2).
fn attack() -> Command {
    Command::act(
        UnitId(1),
        Pos::new(7, 2),
        UnitAction::Attack {
            target: UnitId(4),
            slot: 0,
            active: None,
            art: None,
        },
    )
}

/// `state` after the attack, and its events.
fn expected(state: &BattleState) -> (BattleState, Vec<Event>) {
    let mut after = state.clone();
    let events = after.apply(&attack()).unwrap_or_else(|e| panic!("{e}"));
    (after, events)
}

/// The keys of the attack: select the lord, one step right, the iron
/// sword on the brigand, attack, then skip the playback.
const ATTACK_KEYS: &str = "f Right f";
const TARGET_KEYS: &str = "f Down f d";

/// The help line of the battle on `h` (ADR-0054: read from its view).
fn help(h: &Harness) -> String {
    h.battle()
        .expect("a battle")
        .view(h.game().ctx())
        .help
        .plain()
}

/// Whether the battle on `h` shows `s` (in its view).
fn shows(h: &Harness, s: &str) -> bool {
    h.battle().expect("a battle").view(h.game().ctx()).shows(s)
}

/// The EXP bar or level-up page on screen.
fn page(h: &Harness) -> Option<ProgressView> {
    h.battle().expect("a battle").view(h.game().ctx()).progress
}

/// The level-up page on screen.
fn level_up(h: &Harness) -> GainsView {
    match page(h) {
        Some(ProgressView::Gains(g)) => g,
        other => panic!("not a level up: {other:?}"),
    }
}

/// The skirmish in the harness, the attack sent and its playback skipped.
fn attacked(state: BattleState) -> Harness {
    let mut h = Harness::with_screen(Box::new(BattleScreen::new(state)));
    h.keys(ATTACK_KEYS).wait(0.5);
    h.keys(TARGET_KEYS);
    h
}

#[test]
fn a_level_up_fills_the_bar_then_shows_the_events_numbers() {
    let c = ctx();
    let state = skirmish(&c, 99, None);
    let (after, events) = expected(&state);
    let gains = events
        .iter()
        .find_map(|e| match e {
            Event::LeveledUp { level, gains, .. } => Some((*level, *gains)),
            _ => None,
        })
        .expect("a level up");
    assert_eq!(gains.0, 2);
    let mut h = attacked(state.clone());
    // The EXP bar, filled and wrapped: 99 + the award, past 100.
    h.wait(PROGRESS_TIMINGS.exp_fill + 0.05);
    assert_eq!(help(&h), "f skip · hold f fast");
    let gained = events.iter().find_map(|e| match e {
        Event::ExpGained { amount, .. } => Some(*amount),
        _ => None,
    });
    let shown = (99 + gained.unwrap_or(0)) % 100;
    let Some(ProgressView::Exp(ExpView { name, exp, max, .. })) = page(&h) else {
        panic!("the bar: {:?}", page(&h))
    };
    assert_eq!((name.as_str(), exp, max), ("Test Lord", shown, 100));
    assert_snapshot!("exp_bar", h.snapshot_of(MAP_VIEW));
    // Then the level-up page, its stats appearing one by one.
    h.wait(PROGRESS_TIMINGS.exp_hold);
    let page = level_up(&h);
    assert_eq!(
        (page.banner.as_str(), page.line.as_str()),
        ("LEVEL UP!", "Lv 1 → 2")
    );
    assert!(page.stats.len() < 7, "{:?}", page.stats);
    h.wait(2.0);
    let lord = &state.units()[0];
    let rows: Vec<StatGainView> = StatKind::GROWABLE
        .iter()
        .enumerate()
        .map(|(i, kind)| StatGainView {
            name: super::info::stat_name(crate::Words::ENGLISH, *kind).to_owned(),
            before: lord.stats.get(*kind),
            gain: gains.1.0[i],
        })
        .collect();
    assert_eq!(level_up(&h).stats, rows);
    assert_eq!(help(&h), "f continue");
    assert_snapshot!("level_up", h.snapshot_of(MAP_VIEW));
    // Confirm closes it: browsing again.
    h.keys("f");
    assert!(!shows(&h, "LEVEL UP!"));
    assert!(help(&h).starts_with("arrows move"), "{}", help(&h));
    let now = after.unit(UnitId(1)).expect("the lord");
    assert_eq!(now.level, 2);
    assert_eq!(now.stats, {
        let mut s = lord.stats;
        for (i, kind) in StatKind::GROWABLE.iter().enumerate() {
            s.set(*kind, s.get(*kind) + gains.1.0[i]);
        }
        s
    });
}

/// The skirmish with the lord made the lead (`LEAD_ID`) and the lead the
/// player made of `gender`: the level-up page shows the face of that
/// gender, not the lord's and not the placeholder (ticket 0607).
#[test]
fn the_leads_level_up_page_shows_the_face_the_player_picked() {
    use trpg_core::CharacterId;
    use trpg_core::lead::{LEAD_ID, LeadGender, LeadProfile};
    for (gender, face) in [(LeadGender::Male, "lead_m"), (LeadGender::Female, "lead_f")] {
        let c = ctx();
        let mut state = skirmish(&c, 99, None);
        let mut units = state.units().to_vec();
        units[0].character = Some(CharacterId(LEAD_ID.into()));
        let (map, _) = quick_units(&c);
        state = battle(&c, map, units);
        let mut h = attacked(state);
        h.ctx_mut().game.lead = LeadProfile::new("Ren", gender);
        h.wait(EXP_S + 2.0);
        let page = level_up(&h);
        assert_eq!(page.banner, "LEVEL UP!");
        let shown = page.face.expect("a face").portrait;
        assert_eq!(shown, face);
        // Painted.
        let ctx = h.game().ctx();
        let buf = h.game().buffer();
        assert!(
            super::glyph::progress::shows_face_of(buf, ctx, face),
            "{face}"
        );
    }
}

/// Presses each action in its own frame, then lets `wait` seconds pass.
fn press(s: &mut BattleScreen, c: &mut Ctx, actions: &[Action], wait: f32) {
    for &a in actions {
        s.update(c, &FrameInput::new(vec![a], FRAME_DT, vec![]));
    }
    let mut left = wait;
    while left > 0.0 {
        s.update(c, &FrameInput::new(vec![], FRAME_DT, vec![]));
        left -= FRAME_DT;
    }
}

#[test]
fn the_screen_waits_for_the_level_up_and_leaves_the_battle_cores() {
    use Action::{Cancel, Confirm, CursorDown, CursorRight};
    let mut c = ctx();
    let state = skirmish(&c, 99, None);
    let (after, _) = expected(&state);
    let mut s = BattleScreen::new(state);
    press(&mut s, &mut c, &[Confirm, CursorRight, Confirm], 0.5);
    press(&mut s, &mut c, &[Confirm, CursorDown, Confirm], 0.0);
    // During the playback: nothing shown yet.
    assert!(matches!(s.mode(), Mode::Combat(_)));
    assert!(s.progress().is_none());
    press(&mut s, &mut c, &[Cancel], EXP_S + 5.0);
    let p = s.progress().expect("the level-up page waits");
    assert!(matches!(p.page(), Some(Page::LevelUp(_))));
    // Rewind and the map keys wait too.
    assert_eq!(answer(&mut s, &mut c, Action::Rewind), "None");
    press(&mut s, &mut c, &[Action::CursorLeft], 0.0);
    // So do tips and banners.
    c.game.tips_enabled = true;
    s.guide.tips.fire(TipTrigger::FirstLevelUp);
    press(&mut s, &mut c, &[], 0.0);
    assert_eq!(s.shown_tip(), None);
    let banner = Event::PhaseStarted {
        turn: 2,
        phase: Phase::Player,
    };
    s.queue
        .extend(Banner::for_event(&banner).map(Queued::Banner));
    assert!(s.banner().is_none());
    // Cancel closes it, like Confirm.
    press(&mut s, &mut c, &[Cancel], 0.0);
    assert!(s.progress().is_none());
    assert!(s.banner().is_some());
    assert_eq!(s.state(), &after);
}

#[test]
fn auto_end_waits_for_the_playback_and_the_exp_bar() {
    use Action::{Cancel, Confirm, CursorDown, CursorRight, ToggleAutoEnd};
    let mut c = ctx();
    // The knight and the archer have acted: the lord is the last one.
    let mut state = skirmish(&c, 0, None);
    wait(&mut state, 1);
    wait(&mut state, 2);
    wait(&mut state, 7);
    let mut s = BattleScreen::new(state);
    press(&mut s, &mut c, &[ToggleAutoEnd], 0.0);
    press(&mut s, &mut c, &[Confirm, CursorRight, Confirm], 0.5);
    press(&mut s, &mut c, &[Confirm, CursorDown, Confirm], 0.1);
    assert!(matches!(s.mode(), Mode::Combat(_)));
    assert_eq!(s.state().phase(), Phase::Player, "not during the playback");
    press(&mut s, &mut c, &[Cancel], 0.1);
    assert!(s.progress().is_some());
    assert_eq!(s.state().phase(), Phase::Player, "not during the EXP bar");
    press(&mut s, &mut c, &[], EXP_S);
    assert!(s.progress().is_none());
    assert_ne!(s.state().phase(), Phase::Player);
}

#[test]
fn auto_end_waits_for_a_playback_with_no_exp_bar_after_it() {
    use Action::{Confirm, CursorDown, CursorRight, ToggleAutoEnd};
    let mut c = ctx();
    // The lord is at the level cap with its class mastered: it gains
    // nothing, so no EXP bar follows the combat.
    let mastered = ClassRecord {
        class_level: 10,
        class_points: 90,
    };
    let mut state = skirmish(&c, 0, Some(mastered));
    let cap = state.classes().level_cap;
    let (map, mut units) = (state.map().clone(), state.units().to_vec());
    units[0].level = cap;
    state = battle(&c, map, units);
    wait(&mut state, 1);
    wait(&mut state, 2);
    wait(&mut state, 7);
    let (_, events) = expected(&state);
    assert!(!events.iter().any(|e| matches!(e, Event::ExpGained { .. })));
    let mut s = BattleScreen::new(state);
    press(&mut s, &mut c, &[ToggleAutoEnd], 0.0);
    press(&mut s, &mut c, &[Confirm, CursorRight, Confirm], 0.5);
    press(&mut s, &mut c, &[Confirm, CursorDown, Confirm], 0.1);
    assert!(matches!(s.mode(), Mode::Combat(_)));
    assert!(s.progress.is_none());
    assert_eq!(s.state().phase(), Phase::Player, "not during the playback");
}

#[test]
fn switching_auto_end_on_later_doesnt_end_the_phase() {
    let mut c = ctx();
    let mut state = skirmish(&c, 0, None);
    wait(&mut state, 1);
    wait(&mut state, 2);
    wait(&mut state, 7);
    let mut s = BattleScreen::new(state);
    // The last unit waits with auto-end off; turning it on afterwards
    // leaves the phase to the player.
    let lord = &s.state().units()[0];
    let cmd = Command::act(lord.id, lord.pos, UnitAction::Wait);
    s.apply(&cmd);
    press(&mut s, &mut c, &[], 0.1);
    press(&mut s, &mut c, &[Action::ToggleAutoEnd], 0.1);
    assert!(s.auto_end());
    assert_eq!(s.state().phase(), Phase::Player);
}

#[test]
fn mastery_shows_the_banner_after_the_exp_bar() {
    let c = ctx();
    // One CP short of mastering the Exile (10 CP per class level, cap 10).
    let record = ClassRecord {
        class_level: 9,
        class_points: 89,
    };
    let state = skirmish(&c, 0, Some(record));
    let (_, events) = expected(&state);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::ClassMastered { .. }))
    );
    let mut h = attacked(state);
    h.wait(EXP_S + 0.05);
    assert!(shows(&h, "Exile  CL 9 → 10"));
    assert!(shows(&h, "CLASS MASTERED!"));
    assert_eq!(help(&h), "f continue");
    assert_snapshot!("class_mastered", h.snapshot_of(MAP_VIEW));
    h.keys("f");
    assert!(!shows(&h, "CLASS MASTERED!"));
}

#[test]
fn a_heal_goes_straight_to_the_exp_bar() {
    let mut c = ctx();
    let (map, mut units) = quick_units(&c);
    units[0].pos = Pos::new(6, 2);
    units[0].hp = 5;
    units[1].pos = Pos::new(6, 3);
    units[1].learned.insert(SpellId::new("heal"));
    let mut s = BattleScreen::new(battle(&c, map, units));
    let heal = Command::act(
        UnitId(2),
        Pos::new(6, 3),
        UnitAction::Cast {
            spell: SpellId::new("heal"),
            target: CastTarget::Unit(UnitId(1)),
            active: None,
        },
    );
    s.apply(&heal);
    assert!(!matches!(s.mode(), Mode::Combat(_)));
    let p = s.progress().expect("the knight's EXP bar");
    let Some(Page::Exp(exp)) = p.page() else {
        panic!("{:?}", p.page())
    };
    assert_eq!((exp.name.as_str(), exp.from), ("Test Knight", 0));
    press(&mut s, &mut c, &[], EXP_S + 0.1);
    assert!(s.progress().is_none());
}

/// Ticket 1292: the level-up tip, fired as its combat starts, keeps its
/// moment through the combat's playback (a playback ends none), and
/// comes up on the map once the level-up page is closed.
#[test]
fn the_level_up_tip_comes_up_after_its_combat() {
    use Action::{Cancel, Confirm, CursorDown, CursorRight};
    let mut c = ctx();
    c.game.tips_enabled = true;
    // Every other tip seen already, so none takes the keys on the way.
    let tips = c.game.content.tips.tips.iter().map(|t| t.id.as_str());
    let others = tips
        .filter(|&id| id != "level_up")
        .collect::<Vec<_>>()
        .join("\n");
    crate::storage::Storage::write(&mut c.storage, crate::tips::TIPS_SEEN_KEY, &others).unwrap();
    let state = skirmish(&c, 99, None);
    let mut s = BattleScreen::new(state);
    press(&mut s, &mut c, &[Confirm, CursorRight, Confirm], 0.5);
    press(&mut s, &mut c, &[Confirm, CursorDown, Confirm], 0.0);
    assert!(matches!(s.mode(), Mode::Combat(_)));
    press(&mut s, &mut c, &[Cancel], EXP_S + 5.0);
    assert!(s.progress().is_some());
    assert_eq!(s.shown_tip(), None);
    press(&mut s, &mut c, &[Cancel], 0.5);
    assert!(s.progress().is_none());
    assert_eq!(s.shown_tip(), Some(TipTrigger::FirstLevelUp));
}

// ---------- the pages' sounds (ticket 0605) ----------

/// The EXP bar's and level-up page's cues of `requests` (sounds played or
/// started), in order, and `"stop"` for each sound stopped.
fn progress_cues(requests: &[crate::audio::AudioRequest]) -> Vec<String> {
    use super::progress::sounds::{CLASS_MASTERED, EXP_FILL, EXP_FULL, LEVEL_UP, LEVEL_UP_STATS};
    use crate::audio::AudioRequest;
    let ours = |cue: &str| {
        [EXP_FILL, EXP_FULL, LEVEL_UP, CLASS_MASTERED].contains(&cue)
            || LEVEL_UP_STATS.contains(&cue)
    };
    requests
        .iter()
        .filter_map(|r| match r {
            AudioRequest::StopSound { .. } => Some("stop".to_owned()),
            r => r.cue().filter(|c| ours(c)).map(str::to_owned),
        })
        .collect()
}

#[test]
fn a_level_up_from_99_exp_plays_each_sound_once_in_order() {
    let c = ctx();
    let state = skirmish(&c, 99, None);
    let (_, events) = expected(&state);
    let grown = events
        .iter()
        .find_map(|e| match e {
            Event::LeveledUp { gains, .. } => Some(gains.0.iter().filter(|g| **g != 0).count()),
            _ => None,
        })
        .expect("a level up");
    assert!(grown > 0);
    let mut h = attacked(state);
    h.wait(EXP_S + PROGRESS_TIMINGS.fanfare + 1.0);
    assert_eq!(level_up(&h).stats.len(), 7);
    h.keys("f").wait(0.2);
    // Nothing is stopped: each long sound played to its end.
    let mut want = vec!["exp_fill", "exp_full", "level_up"];
    want.extend(&super::progress::sounds::LEVEL_UP_STATS[..grown]);
    assert_eq!(progress_cues(&h.audio_requests()), want);
}

#[test]
fn an_exp_gain_without_a_level_up_plays_only_the_fill() {
    let c = ctx();
    let mut h = attacked(skirmish(&c, 0, None));
    h.wait(EXP_S + 0.5);
    assert!(page(&h).is_none(), "{:?}", page(&h));
    assert_eq!(progress_cues(&h.audio_requests()), ["exp_fill"]);
}

/// Confirm during the fanfare: the stats all show, the fanfare stops (a
/// 60 ms fade) and no stat tick plays.
#[test]
fn skipping_the_level_up_page_skips_its_sounds() {
    let c = ctx();
    let mut h = attacked(skirmish(&c, 99, None));
    h.wait(EXP_S + 0.2);
    assert_eq!(level_up(&h).stats.len(), 0);
    let before = h.audio_requests().len();
    h.keys("f");
    assert_eq!(level_up(&h).stats.len(), 7);
    h.wait(0.2);
    assert_eq!(progress_cues(&h.audio_requests()[before..]), ["stop"]);
}
