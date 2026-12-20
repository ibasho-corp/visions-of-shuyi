//! A pair reaction played back (ticket 1536; `look-and-feel.md`, *When a
//! reaction fires*): the Quick Battle's mage casts Fire at a brigand
//! marked with Ice, a melt. With combat animations on it plays on the
//! fight's stage, its burst over the hit's and its name in the hit text;
//! with them off, on the map once the command resolves (1546), at its
//! blow's turn among the map's hit stars. Read from the stage's view and
//! the map scene, never from cells.

use trpg_core::element::Mark;
use trpg_core::{
    BattleState, CastTarget, Command, Defeat, Element, Objective, Pos, SpellId, Unit, UnitId,
};

use super::glyph::REACTION_RISE_PX;
use super::magic::cast;
use super::mode::Mode;
use super::playback::reacted::REACTION_S;
use super::testing::{battle_with, p, quick_units, render, tile_cell};
use super::{BattleScreen, stage};
use crate::harness::{FRAME_DT, Harness};
use crate::map_view::scene::ReactionView;
use crate::screen::tests::ctx;

/// The Quick Battle's mage.
const MAGE: UnitId = UnitId(8);
/// Its first brigand.
const BRIGAND: UnitId = UnitId(4);

/// The mage at (0, 4), the brigand two tiles right of it marked with Ice
/// (out of its axe's reach: no counter), `tough` enough to live through
/// the melt and the follow-up or at its own HP, everyone else out of the
/// way.
fn field(tough: bool) -> BattleState {
    field_with(tough, |_| {})
}

/// [`field`], the brigand then `changed`.
fn field_with(tough: bool, changed: impl FnOnce(&mut Unit)) -> BattleState {
    let c = ctx();
    let (map, mut units) = quick_units(&c);
    units[7].pos = p(0, 4);
    units[3].pos = p(2, 4);
    if tough {
        units[3].stats.hp += 20;
        units[3].hp = units[3].stats.hp;
    }
    units[3].mark = Some(Mark {
        element: Element::Ice,
        phases_left: 1,
        slow: 0,
    });
    units[6].pos = p(6, 0);
    changed(&mut units[3]);
    battle_with(&c, map, units, Objective::Rout { turn_limit: None })
}

/// The mage's Fire sent on the tough brigand, combat animations `on` or
/// off, as the player's setting has them when it is sent (1546).
fn melt(on: bool) -> Harness {
    melt_on(field(true), on)
}

/// [`melt`] on `field`.
fn melt_on(field: BattleState, on: bool) -> Harness {
    let mut screen = BattleScreen::new(field);
    screen.show_fights = on;
    screen.send(&Command::Act {
        unit: MAGE,
        dest: p(0, 4),
        action: cast(&SpellId::new("fire"), CastTarget::Unit(BRIGAND)),
        mount: None,
    });
    let mut h = Harness::with_screen(Box::new(screen));
    h.ctx_mut()
        .change_settings(|s| s.game.combat_animations = on)
        .unwrap();
    h
}

fn battle(h: &Harness) -> &BattleScreen {
    h.battle().expect("a battle")
}

/// Each frame's `look` at the battle until its playback is over.
fn through<T>(h: &mut Harness, look: impl Fn(&Harness) -> T) -> Vec<T> {
    let mut seen = vec![look(h)];
    let mut frames = 0;
    while matches!(battle(h).mode(), Mode::Combat(_)) {
        h.wait(FRAME_DT);
        seen.push(look(h));
        frames += 1;
        assert!(frames < 2_000, "the playback never ended");
    }
    seen
}

/// Three seconds of frames.
const THREE_SECONDS: usize = 180;

/// Each frame's `look` at the battle for three seconds: with combat
/// animations off the fight is skipped, and what it set off plays after.
fn frames<T>(h: &mut Harness, look: impl Fn(&Harness) -> T) -> Vec<T> {
    let mut seen = vec![look(h)];
    for _ in 0..THREE_SECONDS {
        h.wait(FRAME_DT);
        seen.push(look(h));
    }
    seen
}

#[test]
fn a_melt_throws_its_burst_on_the_stage_and_names_itself_in_the_hit_text() {
    let mut h = melt(true);
    // The map under the stage plays no reaction of its own.
    let on_map = through(&mut melt(true), |h| {
        let scene = battle(h).scene(h.game().ctx());
        scene.units.iter().any(|u| u.reaction.is_some())
    });
    assert!(!on_map.contains(&true));
    let stages: Vec<stage::view::StageView> =
        through(&mut h, |h| battle(h).stage_view(h.game().ctx()))
            .into_iter()
            .flatten()
            .collect();
    assert!(!stages.is_empty(), "the stage");
    let texts: Vec<&str> = stages
        .iter()
        .filter_map(|v| v.result.as_ref().map(|(_, text)| text.as_str()))
        .collect();
    // The first hit melts (11 × 1.5); the follow-up is a plain hit: a
    // reaction is once per combat.
    let mut shown = texts.clone();
    shown.dedup();
    assert_eq!(shown, ["MELT -16", "HIT -11"]);
    // Its thaw at the brigand's feet, from the hit on.
    let thawed = stages
        .iter()
        .flat_map(|v| &v.bursts)
        .any(|b| b.sheet == "melt");
    assert!(thawed, "no melt burst");
}

#[test]
fn with_combat_animations_off_a_melt_plays_over_its_unit_on_the_map() {
    let mut h = melt(false);
    let seen = frames(&mut h, |h| {
        let view = battle(h).view(h.game().ctx());
        // On the unit standing there, never on its tile (1548).
        assert_eq!(view.reactions, []);
        let unit = view.scene.units.iter().find(|u| u.id == BRIGAND).cloned();
        unit.and_then(|u| u.reaction)
    });
    // The melt is the fight's first blow: it plays as the command
    // resolves, its time running, for REACTION_S, then stops.
    let first = seen.iter().position(Option::is_some).expect("the melt");
    let playing: Vec<&ReactionView> = seen.iter().skip(first).map_while(Option::as_ref).collect();
    assert!(first <= 1, "{first}");
    assert_eq!(
        (playing[0].id.as_str(), playing[0].name.as_str()),
        ("melt", "MELT")
    );
    assert_eq!(playing[0].element, Element::Fire);
    assert!(playing.windows(2).all(|w| w[0].ms < w[1].ms));
    #[allow(clippy::cast_precision_loss)] // a second or so
    let shown_s = playing.len() as f32 * FRAME_DT;
    assert!((shown_s - REACTION_S).abs() <= 2.0 * FRAME_DT, "{shown_s}");
    assert!(seen[first + playing.len()..].iter().all(Option::is_none));
    // And the stage never came up.
    assert_eq!(battle(&h).stage_view(h.game().ctx()), None);
}

/// The look of the name: the battle screen paints it a row over its unit,
/// bold, in the hit's element's colour, rising as it shows.
#[test]
fn with_combat_animations_off_a_melt_that_fells_its_unit_plays_on_its_tile() {
    let mut h = melt_on(field(false), false);
    let seen = frames(&mut h, |h| {
        let view = battle(h).view(h.game().ctx());
        let on_unit = view.scene.units.iter().any(|u| u.id == BRIGAND);
        (on_unit, view.reactions)
    });
    // The brigand has gone from the map: the melt plays on its tile, with
    // no unit there, its time running, for REACTION_S, then stops.
    assert!(seen.iter().skip(1).all(|(on_unit, _)| !on_unit));
    let first = seen
        .iter()
        .position(|(_, r)| !r.is_empty())
        .expect("the melt");
    assert!(first <= 1, "{first}");
    let playing: Vec<&(Pos, ReactionView)> =
        seen[first..].iter().map_while(|(_, r)| r.first()).collect();
    assert!(
        playing
            .iter()
            .all(|(pos, r)| *pos == p(2, 4) && r.id == "melt")
    );
    assert_eq!(playing[0].1.name, "MELT");
    assert!(playing.windows(2).all(|w| w[0].1.ms < w[1].1.ms));
    #[allow(clippy::cast_precision_loss)] // a second or so
    let shown_s = playing.len() as f32 * FRAME_DT;
    assert!((shown_s - REACTION_S).abs() <= 2.0 * FRAME_DT, "{shown_s}");
    assert!(
        seen[first + playing.len()..]
            .iter()
            .all(|(_, r)| r.is_empty())
    );
}

#[test]
fn a_melt_that_puts_its_unit_down_plays_on_the_unit_not_its_tile() {
    let mut h = melt_on(field_with(false, |u| u.defeat = Defeat::GoesDown), false);
    let seen = frames(&mut h, |h| {
        let view = battle(h).view(h.game().ctx());
        let unit = view.scene.units.iter().find(|u| u.id == BRIGAND);
        let on_unit = unit.is_some_and(|u| u.reaction.is_some());
        (on_unit, view.reactions.is_empty())
    });
    assert_eq!(battle(&h).state().down().len(), 1, "the brigand went down");
    assert!(seen.iter().any(|(on_unit, _)| *on_unit), "the melt");
    assert!(seen.iter().all(|(_, none)| *none), "on its tile");
}

#[test]
fn a_fallen_units_reaction_names_itself_over_its_tile() {
    let mut h = melt_on(field(false), false);
    h.wait(FRAME_DT);
    let (screen, c) = (battle(&h), h.game().ctx());
    assert!(!screen.view(c).reactions.is_empty(), "the melt");
    let buf = render(screen, c);
    let (x, y) = tile_cell(screen, c, p(2, 4)).expect("on screen");
    let name: String = (0..4)
        .filter_map(|i| buf.get(x + i, y - 1))
        .map(|c| c.glyph)
        .collect();
    assert_eq!(name, "MELT");
    assert!(buf.glyph_style(x, y - 1).bold);
}

#[test]
fn a_reactions_name_rises_over_its_unit_in_its_hits_colour() {
    let mut h = melt(false);
    let playing = |h: &Harness| {
        let scene = battle(h).scene(h.game().ctx());
        scene
            .units
            .iter()
            .find(|u| u.id == BRIGAND)?
            .reaction
            .clone()
    };
    let mut rises = Vec::new();
    for _ in 0..THREE_SECONDS {
        h.wait(FRAME_DT);
        if playing(&h).is_none() {
            continue;
        }
        let (screen, c) = (battle(&h), h.game().ctx());
        let buf = render(screen, c);
        let (x, y) = tile_cell(screen, c, p(2, 4)).expect("on screen");
        let name: String = (0..4)
            .filter_map(|i| buf.get(x + i, y - 1))
            .map(|c| c.glyph)
            .collect();
        assert_eq!(name, "MELT");
        let style = buf.glyph_style(x, y - 1);
        // Every cell of the name, and none past it.
        for i in 0..4 {
            assert_eq!(buf.glyph_style(x + i, y - 1), style);
        }
        assert!(!buf.glyph_style(x + 4, y - 1).bold);
        assert!(style.bold);
        assert_eq!(
            buf.get(x, y - 1).unwrap().fg,
            c.palette.lookup("fire").unwrap()
        );
        rises.push(-i32::from(style.dy));
    }
    assert!(rises.len() > 10, "{rises:?}");
    assert!(rises.windows(2).all(|w| w[0] <= w[1]), "{rises:?}");
    assert!(
        rises
            .last()
            .is_some_and(|&r| r > 0 && r <= REACTION_RISE_PX),
        "{rises:?}"
    );
}
