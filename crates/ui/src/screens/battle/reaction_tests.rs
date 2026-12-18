//! A pair reaction played back (ticket 1536; `look-and-feel.md`, *When a
//! reaction fires*): the Quick Battle's mage casts Fire at a brigand
//! marked with Ice, a melt. With combat animations on it plays on the
//! fight's stage, its burst over the hit's and its name in the hit text;
//! with them off, on the map, the mark showing until the hit. Read from
//! the stage's view and the map scene, never from cells.

use trpg_core::element::Mark;
use trpg_core::{BattleState, CastTarget, Command, Element, Objective, SpellId, UnitId};

use super::glyph::REACTION_RISE_PX;
use super::magic::cast;
use super::mode::Mode;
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
/// (out of its axe's reach: no counter), everyone else out of the way.
fn field() -> BattleState {
    let c = ctx();
    let (map, mut units) = quick_units(&c);
    units[7].pos = p(0, 4);
    units[3].pos = p(2, 4);
    units[3].mark = Some(Mark {
        element: Element::Ice,
        phases_left: 1,
        slow: 0,
    });
    units[6].pos = p(6, 0);
    battle_with(&c, map, units, Objective::Rout { turn_limit: None })
}

/// The mage's Fire sent on the brigand, combat animations `on` or off.
fn melt(on: bool) -> Harness {
    let mut screen = BattleScreen::new(field());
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
    let seen = through(&mut h, |h| {
        let scene = battle(h).scene(h.game().ctx());
        let unit = scene.units.iter().find(|u| u.id == BRIGAND).cloned();
        unit.map(|u| (u.mark, u.reaction))
    });
    let seen: Vec<(Option<Element>, Option<ReactionView>)> = seen.into_iter().flatten().collect();
    // The mark shows until the hit; then the melt plays, its time running.
    let first = seen
        .iter()
        .position(|(_, r)| r.is_some())
        .expect("the melt");
    assert!(first > 0);
    assert!(seen[..first].iter().all(|(m, _)| *m == Some(Element::Ice)));
    let playing: Vec<&ReactionView> = seen.iter().filter_map(|(_, r)| r.as_ref()).collect();
    assert_eq!(
        (playing[0].id.as_str(), playing[0].name.as_str()),
        ("melt", "MELT")
    );
    assert_eq!(playing[0].element, Element::Fire);
    assert!(playing.windows(2).all(|w| w[0].ms <= w[1].ms));
    assert!(seen[first..].iter().all(|(m, _)| m.is_none()));
    // Over once the playback is: the map shows nothing more.
    let scene = battle(&h).scene(h.game().ctx());
    assert!(scene.units.iter().all(|u| u.reaction.is_none()));
    // And the stage never came up.
    assert_eq!(battle(&h).stage_view(h.game().ctx()), None);
}

/// The look of the name: the battle screen paints it a row over its unit,
/// bold, in the hit's element's colour, rising as it shows.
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
    while matches!(battle(&h).mode(), Mode::Combat(_)) {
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
