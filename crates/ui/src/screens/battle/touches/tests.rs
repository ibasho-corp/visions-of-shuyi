//! The battle map's small touches (ticket 1334), read from the battle's
//! view ([`TouchView`]s), never from cells: the Quick Battle's lord
//! wading into water and walking into forest, a heal, a level up, and a
//! fight with combat animations off.

use trpg_content::effect::bursts::Spot;
use trpg_content::motion::GraphicsTier;
use trpg_core::{BattleState, Command, Objective, Pos, TerrainId, UnitAction, UnitId};

use super::super::effects::{Blow, STEP_KEPT_S, Stepped};
use super::super::mode::Mode;
use super::super::progress::{PROGRESS_TIMINGS, Page};
use super::super::testing::{battle_with, p, quick_units};
use super::super::{BattleScreen, PopupKind};
use crate::harness::{FRAME_DT, Harness};
use crate::map_view::scene::{TouchKind, TouchView};
use crate::screen::tests::ctx;
use crate::screen::{Ctx, IdleMotion};

/// The lord's tile in the Quick Battle.
const LORD: Pos = Pos { x: 3, y: 5 };
/// The plain tile right of it, made water.
const WATER: Pos = Pos { x: 4, y: 5 };
/// The fort right of that.
const FORT: Pos = Pos { x: 5, y: 5 };
/// The forest two tiles left of the lord, past a road.
const FOREST: Pos = Pos { x: 1, y: 5 };

/// Terrain `id`'s number in `c`'s content.
fn terrain(c: &Ctx, id: &str) -> TerrainId {
    c.game.content.terrain.display.id_of(id).expect("a terrain")
}

/// The Quick Battle, the tile right of the lord made water if `wet`.
fn field_of(wet: bool) -> BattleState {
    let c = ctx();
    let (mut map, units) = quick_units(&c);
    if wet {
        *map.tiles.get_mut(WATER).expect("on the map") = terrain(&c, "water");
    }
    battle_with(&c, map, units, Objective::Rout { turn_limit: None })
}

/// The Quick Battle with the tile right of the lord made water.
fn field() -> BattleState {
    field_of(true)
}

/// That battle on a harness, idle motion on (the touches are idle
/// motion's: none without it).
fn harness() -> Harness {
    harness_on(field())
}

/// `state` on a harness, idle motion on.
fn harness_on(state: BattleState) -> Harness {
    let mut h = Harness::with_screen(Box::new(BattleScreen::new(state)));
    h.ctx_mut().idle_motion = IdleMotion::On;
    h
}

fn battle(h: &Harness) -> &BattleScreen {
    h.battle().expect("a battle")
}

/// The touches the battle's view lists now.
fn touches(h: &Harness) -> Vec<TouchView> {
    battle(h).view(h.game().ctx()).touches
}

/// The lord walks `keys` from its tile (selected, moved, confirmed), and
/// the touches of every frame until its walk is over and 3 s after.
fn walk(h: &mut Harness, keys: &str) -> Vec<Vec<TouchView>> {
    h.keys(&format!("f {keys} f"));
    let mut seen = vec![touches(h)];
    for _ in 0..240 {
        h.wait(FRAME_DT);
        seen.push(touches(h));
    }
    assert!(
        !matches!(battle(h).mode(), Mode::Moving { .. }),
        "the walk ended"
    );
    seen
}

/// The first frame's touch of sheet `sheet` on `pos` in `frames`, with its
/// frame's index.
fn first(frames: &[Vec<TouchView>], sheet: &str, pos: Pos) -> Option<(usize, TouchView)> {
    frames.iter().enumerate().find_map(|(i, f)| {
        let t = f.iter().find(|t| t.sheet == sheet && t.pos == pos)?;
        Some((i, t.clone()))
    })
}

#[test]
fn a_unit_wading_into_water_puts_a_splash_there_then_a_ripple() {
    let mut h = harness();
    assert_eq!(h.cursor_tile(), Some(LORD), "the cursor starts on the lord");
    let frames = walk(&mut h, "Right");
    let (at, splash) = first(&frames, "splash", WATER).expect("a splash on the water");
    // As the lord steps onto it, at the tile's feet.
    assert_eq!((splash.kind, splash.at), (TouchKind::Step, Spot::Feet));
    assert!(
        splash.ms < 20,
        "it starts as the lord steps in: {}",
        splash.ms
    );
    // The splash's 9 frames of 60 ms, then the ripple from 540 ms.
    let (later, ripple) = first(&frames, "ripple", WATER).expect("a ripple after it");
    let gap = f64::from(u32::try_from(later - at).unwrap()) * f64::from(FRAME_DT) * 1000.0;
    assert!((gap - 540.0).abs() < 20.0, "{gap} ms after the splash");
    assert!(ripple.ms < 20);
    // Nothing on the plain the lord left: a touch is for the tile entered.
    assert!(frames.iter().flatten().all(|t| t.pos != LORD));
    // And all of it gone once played.
    assert_eq!(frames.last().unwrap(), &[]);
}

/// The sheets of the touches on `pos` over `frames`, in the order they
/// first show.
fn sheets(frames: &[Vec<TouchView>], pos: Pos) -> Vec<String> {
    let mut s: Vec<String> = Vec::new();
    for t in frames.iter().flatten().filter(|t| t.pos == pos) {
        if !s.contains(&t.sheet) {
            s.push(t.sheet.clone());
        }
    }
    s
}

#[test]
fn a_step_leaves_dust_on_plain_and_road_and_leaves_in_forest_and_nothing_on_a_fort() {
    let mut h = harness();
    // Up from the lord: plain at (3, 4).
    assert_eq!(sheets(&walk(&mut h, "Up"), p(3, 4)), ["dust_small"]);
    // Left: the road at (2, 5), then the forest at (1, 5).
    let mut h = harness();
    let left = walk(&mut h, "Left Left");
    assert_eq!(sheets(&left, p(2, 5)), ["dust_small"]);
    assert_eq!(sheets(&left, FOREST), ["dust_small", "leaves"]);
    // The leaves fall at the tile's middle, the dust at its feet.
    let leaves = left.iter().flatten().find(|t| t.sheet == "leaves").unwrap();
    assert_eq!(leaves.at, Spot::Edge);
    // Right through the plain (4, 5) to the fort at (5, 5): dust on the
    // plain, nothing on the fort.
    let mut h = harness_on(field_of(false));
    let right = walk(&mut h, "Right Right");
    assert_eq!(sheets(&right, WATER), ["dust_small"]);
    assert_eq!(sheets(&right, FORT), Vec::<String>::new());
}

#[test]
fn the_reduced_tier_and_idle_motion_off_show_no_touches() {
    let mut h = harness();
    let c = h.ctx_mut();
    c.platform = c.platform.clone().with_graphics(GraphicsTier::Reduced);
    assert!(walk(&mut h, "Right").iter().all(Vec::is_empty));
    let mut h = harness();
    h.ctx_mut().idle_motion = IdleMotion::Off;
    assert!(walk(&mut h, "Right").iter().all(Vec::is_empty));
}

#[test]
fn the_touches_change_nothing_in_the_battle() {
    // The same walk with and without them leaves the same battle and the
    // same history: the rules, the bots and play records never see them.
    let (mut on, mut off) = (harness(), harness());
    off.ctx_mut().idle_motion = IdleMotion::Off;
    let shown = walk(&mut on, "Right");
    assert!(shown.iter().any(|f| !f.is_empty()));
    walk(&mut off, "Right");
    // Wait, the action menu's focus after a move: the move lands.
    for h in [&mut on, &mut off] {
        h.keys("f").wait(0.5);
    }
    assert_eq!(
        battle(&on).state().unit(trpg_core::UnitId(1)).unwrap().pos,
        WATER
    );
    assert_eq!(battle(&on).state(), battle(&off).state());
    assert_eq!(battle(&on).history(), battle(&off).history());
}

#[test]
fn a_heal_plays_its_crosses_as_its_number_shows() {
    let mut h = harness();
    let mut screen = BattleScreen::new(field());
    screen.effects.show_events(
        &[trpg_core::Event::Healed {
            target: trpg_core::UnitId(1),
            amount: 6,
        }],
        &field(),
    );
    assert_eq!(screen.effects.popups[0].kind, PopupKind::Heal);
    screen.effects.tick(0.25, false);
    let shown = screen.touches(h.game().ctx());
    let heal: Vec<(TouchKind, &str, Pos, u64)> = shown
        .iter()
        .map(|t| (t.kind, t.sheet.as_str(), t.pos, t.ms))
        .collect();
    assert_eq!(heal, [(TouchKind::Heal, "heal", LORD, 250)]);
    // Still playing once its number has gone (0.6 s), all 12 frames of
    // 90 ms of it.
    screen.effects.tick(0.75, false);
    assert_eq!(screen.effects.popups, []);
    let late = screen.touches(h.game().ctx());
    assert_eq!(late.iter().map(|t| t.ms).collect::<Vec<_>>(), [1000]);
    // Then gone.
    screen.effects.tick(0.1, false);
    assert_eq!(screen.touches(h.game().ctx()), []);
    let _ = h.ctx_mut();
}

/// The lord at (6, 2) with `exp` EXP attacks the brigand at (8, 2) from
/// (7, 2) (the skirmish of `progress_tests`).
fn skirmish(exp: u32) -> BattleState {
    let c = ctx();
    let (map, mut units) = quick_units(&c);
    units[0].pos = p(6, 2);
    units[0].exp = exp;
    units[2].pos = p(8, 4);
    battle_with(&c, map, units, Objective::Rout { turn_limit: None })
}

/// The lord's attack on the brigand from (7, 2).
fn attack() -> Command {
    let attack = UnitAction::Attack {
        target: UnitId(4),
        slot: 0,
        active: None,
        art: None,
    };
    Command::act(UnitId(1), p(7, 2), attack)
}

/// The skirmish's attack sent with combat animations `on` or off, as the
/// player's setting has them when it is sent.
fn fight(exp: u32, on: bool) -> Harness {
    let mut screen = BattleScreen::new(skirmish(exp));
    screen.show_fights = on;
    screen.send(&attack());
    let mut h = Harness::with_screen(Box::new(screen));
    h.ctx_mut()
        .change_settings(|s| s.game.combat_animations = on)
        .unwrap();
    h.ctx_mut().idle_motion = IdleMotion::On;
    h
}

/// One star seen on the map: its tile, when its blow landed (in ms of the
/// playback), and on how many frames it showed.
#[derive(Debug)]
struct Star {
    pos: Pos,
    landed_ms: f64,
    frames: u32,
}

#[test]
fn with_combat_animations_off_each_landed_blow_pops_one_star_for_a_tenth_of_a_second() {
    // The blows that land, by the rules: the tile of the one each strikes.
    let mut after = skirmish(0);
    let events = after.apply(&attack()).unwrap_or_else(|e| panic!("{e}"));
    let landed: Vec<Pos> = events
        .iter()
        .filter_map(|e| match e {
            trpg_core::Event::CombatResolved { outcome, .. } => Some(&outcome.strikes),
            _ => None,
        })
        .flatten()
        .filter(|s| s.hit)
        .map(|s| match s.by {
            trpg_core::Side::Attacker => p(8, 2),
            trpg_core::Side::Defender => p(7, 2),
        })
        .collect();
    assert!(!landed.is_empty(), "a blow landed");
    // The fight isn't played: the stars pop on the map after it, one
    // blow after the other.
    let mut h = fight(0, false);
    let mut stars: Vec<Star> = Vec::new();
    for frame in 0..180_u32 {
        let now_ms = f64::from(frame) * f64::from(FRAME_DT) * 1000.0;
        for t in touches(&h).into_iter().filter(|t| t.kind == TouchKind::Hit) {
            assert_eq!(
                (t.sheet.as_str(), t.frame, t.at),
                ("hit_star", Some(2), Spot::Edge)
            );
            #[allow(clippy::cast_precision_loss)]
            let landed_ms = now_ms - t.ms as f64;
            match stars
                .iter_mut()
                .find(|s| (s.landed_ms - landed_ms).abs() < 20.0)
            {
                Some(star) => star.frames += 1,
                None => stars.push(Star {
                    pos: t.pos,
                    landed_ms,
                    frames: 1,
                }),
            }
        }
        h.wait(FRAME_DT);
    }
    // One star per blow that landed, on the tile of the one it struck, in
    // order; none for a miss.
    let seen: Vec<Pos> = stars.iter().map(|s| s.pos).collect();
    assert_eq!(seen, landed, "{stars:?}");
    // Each for a tenth of a second (6 frames at 60 a second, give or take
    // one), a fifth of a second after the one before.
    for s in &stars {
        assert!((5..=7).contains(&s.frames), "{stars:?}");
    }
    for w in stars.windows(2) {
        assert!(
            (w[1].landed_ms - w[0].landed_ms - 200.0).abs() < 20.0,
            "{stars:?}"
        );
    }
}

#[test]
fn with_combat_animations_on_the_map_pops_no_star() {
    // The fight plays on its stage, its bursts there (1333).
    let mut h = fight(0, true);
    let mut frames = 0;
    while matches!(battle(&h).mode(), Mode::Combat(_)) {
        assert!(touches(&h).iter().all(|t| t.kind != TouchKind::Hit));
        h.wait(FRAME_DT);
        frames += 1;
    }
    assert!(frames > 0, "a playback");
    for _ in 0..60 {
        assert!(touches(&h).iter().all(|t| t.kind != TouchKind::Hit));
        h.wait(FRAME_DT);
    }
}

#[test]
fn a_level_up_plays_its_rays_on_the_units_tile_as_the_bar_passes_100() {
    // One EXP short of a level: the bar passes 100 at once.
    let mut h = fight(99, false);
    let mut first = None;
    for _ in 0..600 {
        let rays: Vec<TouchView> = touches(&h)
            .into_iter()
            .filter(|t| t.kind == TouchKind::LevelUp)
            .collect();
        if let Some(t) = rays.first() {
            let progress = battle(&h).progress.as_ref().expect("the EXP bar");
            assert!(progress.exp_shown().is_some_and(|e| e >= 100));
            first.get_or_insert_with(|| t.clone());
        }
        h.wait(FRAME_DT);
    }
    let rays = first.expect("the level up's rays");
    assert_eq!(
        (rays.sheet.as_str(), rays.pos, rays.at),
        ("levelup", p(7, 2), Spot::Feet)
    );
    assert!(rays.ms < 40, "as the bar passes 100: {}", rays.ms);
}

/// When `progress`'s EXP page has its bar past 100, and how long ago, by
/// its own numbers: the page's old EXP, its award and the bar's fill time.
fn leveled_by_hand(progress: &super::super::progress::Progress) -> Option<u64> {
    let Some(Page::Exp(page)) = progress.page() else {
        return None;
    };
    let to_next = 100 - page.from % 100;
    if page.gained < to_next {
        return None;
    }
    let at = f64::from(PROGRESS_TIMINGS.exp_fill) * f64::from(to_next) / f64::from(page.gained);
    let since = f64::from(progress.time()) - at;
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    (since >= -1e-6).then_some((since.max(0.0) * 1000.0) as u64)
}

/// The EXP the lord's attack on the brigand awards.
fn award() -> u32 {
    let mut after = skirmish(0);
    let events = after.apply(&attack()).unwrap_or_else(|e| panic!("{e}"));
    events
        .iter()
        .find_map(|e| match e {
            trpg_core::Event::ExpGained { amount, .. } => Some(*amount),
            _ => None,
        })
        .expect("an award")
}

#[test]
fn the_rays_start_when_the_bar_passes_100_and_not_without_a_level_up() {
    let gained = award();
    assert!(gained < 100);
    // From 0: no level up, no rays. From `100 - gained`: the bar reaches
    // 100 exactly at its end. From 99: at once.
    for (exp, levels) in [(0, false), (100 - gained, true), (99, true)] {
        let mut h = fight(exp, false);
        let mut seen = false;
        for _ in 0..200 {
            if let Some(progress) = battle(&h).progress.as_ref() {
                let by_hand = leveled_by_hand(progress);
                let leveled = progress.leveled_ms();
                assert_eq!(leveled.is_some(), by_hand.is_some(), "{exp} EXP");
                if let (Some((id, ms)), Some(want)) = (leveled, by_hand) {
                    assert_eq!(id, UnitId(1));
                    assert!(ms.abs_diff(want) <= 1, "{exp} EXP: {ms} ms, not {want}");
                    seen = true;
                }
            }
            h.wait(FRAME_DT);
        }
        assert_eq!(seen, levels, "{exp} EXP");
    }
}

#[test]
fn a_star_shows_for_its_tenth_of_a_second_and_not_a_moment_more() {
    let c = ctx();
    let table = &c.game.content.effects.bursts;
    let at = |t| super::hit_touches(table, &[Blow { pos: p(1, 1), t }]);
    assert_eq!(at(-0.001), []);
    assert_eq!(at(0.0).len(), 1);
    assert_eq!(at(0.099)[0].ms, 99);
    assert_eq!(at(0.1), []);
}

#[test]
fn the_screen_keeps_steps_blows_and_heals_for_three_seconds() {
    let mut fx = super::super::effects::Effects::default();
    let water = terrain(&ctx(), "water");
    fx.steps.push(Stepped {
        pos: WATER,
        terrain: water,
        t: 0.0,
    });
    fx.blows_landed(&[(WATER, 0.0), (LORD, 0.4)]);
    fx.heals.push((LORD, 0.0));
    fx.tick(STEP_KEPT_S - 0.25, false);
    assert_eq!((fx.steps.len(), fx.blows.len(), fx.heals.len()), (1, 2, 1));
    // The second blow pops a fifth of a second after the first.
    assert!((fx.blows[0].t - fx.blows[1].t - 0.2).abs() < 1e-6);
    fx.tick(0.25, false);
    assert_eq!((fx.steps.len(), fx.blows.len(), fx.heals.len()), (0, 1, 0));
}
