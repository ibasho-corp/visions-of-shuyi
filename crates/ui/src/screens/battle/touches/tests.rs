//! The battle map's small touches (ticket 1334), read from the battle's
//! view ([`TouchView`]s), never from cells: the Quick Battle's lord
//! wading into water and walking into forest, a heal, a level up, and a
//! fight with combat animations off.

use trpg_content::effect::bursts::Spot;
use trpg_content::motion::GraphicsTier;
use trpg_core::{BattleState, Command, Objective, Pos, TerrainId, UnitAction, UnitId};

use super::super::mode::Mode;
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
    assert!(!matches!(battle(h).mode(), Mode::Moving { .. }), "the walk ended");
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
    // As the lord steps onto it, at the tile's feet, under the units.
    assert_eq!((splash.kind, splash.at), (TouchKind::Step, Spot::Feet));
    assert!(splash.ms < 20, "it starts as the lord steps in: {}", splash.ms);
    assert!(splash.under());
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
    assert_eq!(battle(&on).state().unit(trpg_core::UnitId(1)).unwrap().pos, WATER);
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
    // Gone once its 12 frames of 90 ms have played.
    screen.effects.tick(0.9, false);
    assert_eq!(screen.touches(h.game().ctx()), []);
    let _ = h.ctx_mut();
}

/// The lord at (6, 2) with `exp` EXP attacks the brigand at (8, 2) from
/// (7, 2) (progress_tests' skirmish), combat animations `on` or off.
fn fight(exp: u32, on: bool) -> Harness {
    let c = ctx();
    let (map, mut units) = quick_units(&c);
    units[0].pos = p(6, 2);
    units[0].exp = exp;
    units[2].pos = p(8, 4);
    let mut screen = BattleScreen::new(battle_with(&c, map, units, Objective::Rout { turn_limit: None }));
    let attack = UnitAction::Attack {
        target: UnitId(4),
        slot: 0,
        active: None,
        art: None,
    };
    screen.send(&Command::act(UnitId(1), p(7, 2), attack));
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
    let mut h = fight(0, false);
    let mut stars: Vec<Star> = Vec::new();
    let mut bouts = Vec::new();
    while let Mode::Combat(pb) = battle(&h).mode() {
        bouts = pb.bouts().to_vec();
        let now_ms = f64::from(pb.time()) * 1000.0;
        for t in touches(&h).into_iter().filter(|t| t.kind == TouchKind::Hit) {
            assert_eq!((t.sheet.as_str(), t.frame, t.at), ("hit_star", Some(2), Spot::Edge));
            #[allow(clippy::cast_precision_loss)]
            let landed_ms = now_ms - t.ms as f64;
            match stars.iter_mut().find(|s| (s.landed_ms - landed_ms).abs() < 2.0) {
                Some(star) => star.frames += 1,
                None => stars.push(Star { pos: t.pos, landed_ms, frames: 1 }),
            }
        }
        h.wait(FRAME_DT);
    }
    // One star per blow that landed, on the tile of the one it struck, in
    // order; none for a miss.
    let landed: Vec<Pos> = bouts
        .iter()
        .flat_map(|b| b.strikes.iter().map(move |s| (b, s)))
        .filter(|(_, s)| s.hit)
        .map(|(b, s)| match s.by {
            trpg_core::Side::Attacker => b.defender.pos,
            trpg_core::Side::Defender => b.attacker.pos,
        })
        .collect();
    assert!(!landed.is_empty(), "a blow landed");
    let seen: Vec<Pos> = stars.iter().map(|s| s.pos).collect();
    assert_eq!(seen, landed, "{stars:?}");
    // Each for a tenth of a second: 6 frames at 60 a second, give or take
    // one.
    for s in &stars {
        assert!((5..=7).contains(&s.frames), "{stars:?}");
    }
    assert!(stars.windows(2).all(|w| w[0].landed_ms < w[1].landed_ms));
}

#[test]
fn with_combat_animations_on_the_map_pops_no_star() {
    let mut h = fight(0, true);
    let mut frames = 0;
    while matches!(battle(&h).mode(), Mode::Combat(_)) {
        assert!(touches(&h).iter().all(|t| t.kind != TouchKind::Hit));
        h.wait(FRAME_DT);
        frames += 1;
    }
    assert!(frames > 0, "a playback");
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
    assert!(!rays.under(), "over the lord");
}
