//! Tests of the world map screen on the test world map
//! (`assets-test/worldmaps/test_world.ron`): the army starts in Millbrook
//! (a town with an Armory and a Vendor); the open places are the
//! lighthouse, the crossroads, the farm, Stone Mill (the story battle) and
//! Kingsgate (a capital with a Tailor and a Blacksmith).

use trpg_content::battle_campaign;
use trpg_core::{GameMode, LeadGender, LeadProfile};

use super::*;
use crate::audio::AudioRequest;
use crate::color::UiColor;
use crate::glyph_buffer::PxRect;
use crate::screen::tests::ctx;
use crate::screens::camp::music::Speaker;
use crate::screens::popped_with;

/// The test battle's army (the lead and the test knight) at the test world
/// map's first chapter, on its map, with 2 000 gold.
fn army(ctx: &Ctx) -> Campaign {
    let content = &ctx.game.content;
    let lead = LeadProfile::new("Mara", LeadGender::Female);
    let mut c = battle_campaign(content, &content.battles["test"], GameMode::Classic, lead);
    c.gold = 2000;
    c.chapter = "test_wm1".into();
    c.enter_world(&content.worldmaps["test_world"].map);
    c
}

fn screen(ctx: &Ctx) -> WorldMapScreen {
    WorldMapScreen::new(army(ctx), 0.0)
}

/// One frame with `actions`, `dt` seconds after the last.
fn frame(s: &mut WorldMapScreen, ctx: &mut Ctx, actions: &[Action], dt: f64) -> Transition {
    ctx.clock_s += dt;
    let input = FrameInput::new(actions.to_vec(), 0.0, vec![]);
    s.update(ctx, &input)
}

fn press(s: &mut WorldMapScreen, ctx: &mut Ctx, actions: &[Action]) -> Transition {
    frame(s, ctx, actions, 0.0)
}

/// Lets the army walk where it was sent: the transition at its arrival.
fn arrive(s: &mut WorldMapScreen, ctx: &mut Ctx) -> Transition {
    for _ in 0..40 {
        let t = frame(s, ctx, &[], STEP_S / 2.0);
        if !s.walking() {
            return t;
        }
    }
    panic!("the army never arrived");
}

fn at(s: &WorldMapScreen) -> &str {
    &s.campaign().world.as_ref().expect("on the map").at
}

/// Where a map `w` × `h` cells starts when centred in the map area.
fn centred((w, h): (i32, i32)) -> (i32, i32) {
    let area = crate::screens::battle::layout::MAP_VIEW;
    ((area.w - w) / 2, (area.h - h) / 2)
}

/// The screen cell of the test world map's cell `(x, y)`: the 70 × 30 map
/// is centred in the map area.
fn cell_of(ctx: &Ctx, (x, y): (i32, i32)) -> (i32, i32) {
    let (ox, oy) = glyph::origin(&ctx.game.content.worldmaps["test_world"]);
    assert_eq!((ox, oy), centred((70, 30)));
    (ox + x, oy + y)
}

/// The screen cell of the second test act's map's (40 × 12) cell
/// `(x, y)`, centred in the map area.
fn cell_of_2((x, y): (i32, i32)) -> (i32, i32) {
    let (ox, oy) = centred((40, 12));
    (ox + x, oy + y)
}

/// The 16 × 16 plate of the place on screen cell `(x, y)`, in console
/// pixels: centred on the cell.
fn plate_px((x, y): (i32, i32)) -> PxRect {
    PxRect::new(x * 8 - 4, y * 16, 16, 16)
}

/// The open places shown, with their marks and level markers; the army's
/// own isn't one (the army is drawn there).
#[test]
fn only_the_open_places_show_battles_with_their_level() {
    let ctx = ctx();
    let view = screen(&ctx).view(&ctx);
    let marks: Vec<(PlaceMark, Option<&str>)> = view
        .places
        .iter()
        .filter(|p| !p.locked)
        .map(|p| (p.mark, p.level.as_deref()))
        .collect();
    assert_eq!(
        marks,
        [
            (PlaceMark::Empty, None),
            (PlaceMark::Empty, None),
            (PlaceMark::Empty, None),
            (PlaceMark::StoryBattle, Some("Lv5")),
            (PlaceMark::Capital, None),
        ]
    );
    // One road from Stone Mill: Wolf Pass and Old Bridge, greyed; the
    // chapel is hidden.
    assert_eq!(view.places.iter().filter(|p| p.locked).count(), 2);
    assert_eq!(view.army, Pos::new(14, 20));
    assert_eq!(view.army_label, "Ma");
    // The roads between open places: none yet to Wolf Pass, the chapel or
    // Old Bridge; those to the first and last are shown dimmed.
    assert_eq!(view.roads.len(), 5);
    assert_eq!(view.locked_roads.len(), 2);
    assert_eq!(view.panel.title, "Millbrook");
    assert_eq!(view.panel.kind, "Town");
    assert_eq!(view.panel.lines, ["Armory", "Vendor", "Your army is here"]);
}

/// Once Stone Mill is the army's, the places one road from it show, greyed
/// (not the hidden chapel), with their roads dimmed: the cursor goes there,
/// the panel says what each is, but the army can't travel there.
#[test]
fn places_one_road_away_show_greyed_and_cant_be_reached() {
    let mut ctx = ctx();
    let mut s = screen(&ctx);
    press(
        &mut s,
        &mut ctx,
        &[Action::CursorRight, Action::CursorRight, Action::Confirm],
    );
    let t = arrive(&mut s, &mut ctx);
    let battle: WorldBattle = popped_with(t).expect("Stone Mill's battle");
    let mut s = WorldMapScreen::new(battle.campaign, 0.0);
    let view = s.view(&ctx);
    let locked: Vec<(Pos, PlaceMark)> = view
        .places
        .iter()
        .filter(|p| p.locked)
        .map(|p| (p.pos, p.mark))
        .collect();
    assert_eq!(
        locked,
        [
            (Pos::new(30, 5), PlaceMark::SideQuest),
            (Pos::new(47, 14), PlaceMark::StoryBattle)
        ]
    );
    assert!(
        view.places
            .iter()
            .filter(|p| p.locked)
            .all(|p| p.level.is_none())
    );
    assert_eq!(view.locked_roads.len(), 2);
    press(&mut s, &mut ctx, &[Action::CursorRight]);
    let view = s.view(&ctx);
    assert_eq!(view.panel.title, "Old Bridge");
    assert_eq!(view.panel.lines, ["Not open yet", "Enemy level 1"]);
    press(&mut s, &mut ctx, &[Action::Confirm]);
    assert!(!s.walking());
    assert_eq!(at(&s), "ford");
}

/// The cursor's keys follow the roads (1088): to the place a road from
/// here leads closest to that way, and the opposite key right after goes
/// back.
#[test]
fn the_cursor_follows_the_roads_that_way() {
    let mut ctx = ctx();
    let mut s = screen(&ctx);
    for (action, to) in [
        // Millbrook's roads: the lighthouse up, the crossroads right, and
        // Kingsgate down.
        (Action::CursorUp, "camp"),
        // Back the way it came, though the road runs down and right.
        (Action::CursorDown, "home"),
        (Action::CursorRight, "cross"),
        // The farm, up and left, is closer to up than Stone Mill, right.
        (Action::CursorUp, "farm"),
        // The farm's one road, down and right.
        (Action::CursorRight, "cross"),
        (Action::CursorRight, "ford"),
    ] {
        press(&mut s, &mut ctx, &[action]);
        assert_eq!(s.cursor(), to, "{action:?}");
    }
    let view = s.view(&ctx);
    assert_eq!(view.panel.title, "Stone Mill");
    assert_eq!(view.panel.lines, ["Enemy level 5"]);
    // Old Bridge, not open yet, along its greyed road.
    press(&mut s, &mut ctx, &[Action::CursorRight]);
    assert_eq!(s.cursor(), "bridge");
    press(&mut s, &mut ctx, &[Action::CursorLeft]);
    assert_eq!(s.cursor(), "ford");
    // From Millbrook, Left takes the lighthouse's road (up and left), Down
    // Kingsgate's.
    press(&mut s, &mut ctx, &[Action::WorldArmy, Action::CursorLeft]);
    assert_eq!(s.cursor(), "camp");
    press(&mut s, &mut ctx, &[Action::WorldArmy, Action::CursorDown]);
    assert_eq!(s.cursor(), "city");
}

/// Two roads exactly as close to the key: the first in the map's order
/// wins (here the crossroads and Kingsgate, moved to either side of
/// Millbrook's east).
#[test]
fn on_a_tie_the_first_road_in_the_maps_order_wins() {
    let mut ctx = ctx();
    let def = ctx
        .game
        .content
        .worldmaps
        .get_mut("test_world")
        .expect("a map");
    def.places.insert("cross".into(), Pos::new(18, 18));
    def.places.insert("city".into(), Pos::new(18, 22));
    let mut s = screen(&ctx);
    press(&mut s, &mut ctx, &[Action::CursorRight]);
    assert_eq!(s.cursor(), "cross");
}

/// The menu sounds the screen played since the last call.
fn sounds(ctx: &mut Ctx) -> Vec<String> {
    ctx.audio
        .take()
        .iter()
        .filter(|r| matches!(r, AudioRequest::PlaySound { .. }))
        .filter_map(|r| r.cue().map(str::to_owned))
        .collect()
}

/// A key with no road that way leaves the cursor where it is, and plays
/// Denied: on Old Bridge, whose one shown road runs left and a little up.
#[test]
fn no_road_that_way_leaves_the_cursor_with_denied() {
    let mut ctx = ctx();
    let mut s = screen(&ctx);
    s.cursor = "bridge".into();
    let denied = crate::audio::AUDIO.cue(MenuSound::Denied);
    for action in [Action::CursorRight, Action::CursorDown] {
        press(&mut s, &mut ctx, &[]);
        sounds(&mut ctx);
        press(&mut s, &mut ctx, &[action]);
        assert_eq!(s.cursor(), "bridge", "{action:?}");
        assert_eq!(sounds(&mut ctx), [denied], "{action:?}");
    }
}

/// The cursor's four keys and their opposites.
const STEPS: [(Action, Action); 4] = [
    (Action::CursorUp, Action::CursorDown),
    (Action::CursorDown, Action::CursorUp),
    (Action::CursorLeft, Action::CursorRight),
    (Action::CursorRight, Action::CursorLeft),
];

/// On `campaign`'s map: from every shown place, a key that moves the
/// cursor and then the opposite key bring it back; and from the army's
/// place, the cursor's keys alone reach every shown place.
fn the_keys_undo_and_reach_everywhere(ctx: &mut Ctx, campaign: Campaign) {
    let map = campaign.world.as_ref().expect("on a map").map.clone();
    let def = ctx.game.content.worldmaps[&map].clone();
    let shown: Vec<String> = def
        .map
        .shown_nodes(&campaign)
        .map(|n| n.id.clone())
        .collect();
    let mut s = WorldMapScreen::new(campaign, 0.0);
    for place in &shown {
        for (key, back) in STEPS {
            s.cursor.clone_from(place);
            s.last_step = None;
            press(&mut s, ctx, &[key]);
            if s.cursor() != place {
                let to = s.cursor().to_owned();
                press(&mut s, ctx, &[back]);
                assert_eq!(s.cursor(), place, "{map}: {place} {key:?} to {to}, back");
            }
        }
    }
    s.cursor = s.army_at().to_owned();
    s.last_step = None;
    let mut seen = vec![(s.cursor.clone(), s.last_step.clone())];
    let mut queue = vec![s];
    while let Some(s) = queue.pop() {
        for (key, _) in STEPS {
            let mut next = s.clone();
            press(&mut next, ctx, &[key]);
            let state = (next.cursor.clone(), next.last_step.clone());
            if !seen.contains(&state) {
                seen.push(state);
                queue.push(next);
            }
        }
    }
    for place in &shown {
        assert!(
            seen.iter().any(|(at, _)| at == place),
            "{map}: {place} can't be reached"
        );
    }
}

/// A campaign on Act 1's map at chapter `chapter`, the army at `at`,
/// `cleared` won.
fn on_act1(ctx: &Ctx, chapter: &str, at: &str, cleared: &[&str]) -> Campaign {
    let mut c = army(ctx);
    c.chapter = chapter.into();
    c.world = Some(trpg_core::WorldState {
        map: "act1".into(),
        at: at.into(),
        cleared: cleared.iter().map(|&s| s.to_owned()).collect(),
        ..trpg_core::WorldState::default()
    });
    c
}

/// The cursor's keys undo each other and reach every shown place, on the
/// test maps: at the start, after a place is won, and on the second map.
#[test]
fn the_cursors_keys_undo_each_other_and_reach_every_place() {
    let mut ctx = ctx();
    let start = army(&ctx);
    the_keys_undo_and_reach_everywhere(&mut ctx, start.clone());
    let mut won = start.clone();
    let def = ctx.game.content.worldmaps["test_world"].map.clone();
    won.clear_node(&def, "ford", Some("test_wm2"), None);
    the_keys_undo_and_reach_everywhere(&mut ctx, won);
    let mut second = start;
    second.chapter = "test_wm3".into();
    second.world = None;
    second.enter_world(&ctx.game.content.worldmaps["test_world_2"].map);
    the_keys_undo_and_reach_everywhere(&mut ctx, second);
}

/// The same on Act 1's world map (a test of the game's own map, ADR-0118):
/// at Chapter 4's start, after the `veyne_hall` place, and with every place
/// shown.
#[test]
fn act_1s_world_map_lets_the_cursor_reach_every_place() {
    if trpg_content::bundle::skip_without_the_game() {
        return;
    }
    let mut ctx = ctx();
    let act1 = on_act1(&ctx, "ch04", "greywater", &[]);
    the_keys_undo_and_reach_everywhere(&mut ctx, act1);
    let act1 = on_act1(&ctx, "ch05", "veyne_hall", &["aldwater", "veyne_hall"]);
    the_keys_undo_and_reach_everywhere(&mut ctx, act1);
    let every: Vec<String> = ctx.game.content.worldmaps["act1"]
        .map
        .nodes
        .iter()
        .map(|n| n.id.clone())
        .collect();
    let every: Vec<&str> = every.iter().map(String::as_str).collect();
    let act1 = on_act1(&ctx, "ch05", "greywater", &every);
    the_keys_undo_and_reach_everywhere(&mut ctx, act1);
}

/// Previous and Next unit go through the places in the map's order; Your
/// army jumps back to the army.
#[test]
fn next_and_previous_go_through_the_places_and_your_army_comes_back() {
    let mut ctx = ctx();
    let mut s = screen(&ctx);
    press(&mut s, &mut ctx, &[Action::NextUnit]);
    assert_eq!(s.cursor(), "camp");
    press(&mut s, &mut ctx, &[Action::PrevUnit, Action::PrevUnit]);
    assert_eq!(s.cursor(), "city");
    press(&mut s, &mut ctx, &[Action::WorldArmy]);
    assert_eq!(s.cursor(), "home");
}

/// Find: the highlighted kind's nearest place gets the cursor; Previous
/// and Next unit go through that kind while Find is open.
#[test]
fn find_jumps_to_a_kind_and_cycles_through_it() {
    let mut ctx = ctx();
    let mut s = screen(&ctx);
    press(&mut s, &mut ctx, &[Action::NextUnit]);
    press(&mut s, &mut ctx, &[Action::WorldFind]);
    assert_eq!(s.cursor(), "home", "Your army first");
    let view = s.view(&ctx);
    let list = view.list.expect("Find is open");
    assert_eq!(list.title, "Find");
    press(&mut s, &mut ctx, &[Action::CursorDown]);
    assert_eq!(s.cursor(), "home", "the nearest town is the army's");
    press(&mut s, &mut ctx, &[Action::NextUnit]);
    assert_eq!(s.cursor(), "city");
    press(&mut s, &mut ctx, &[Action::CursorDown]);
    assert_eq!(s.cursor(), "ford");
    press(&mut s, &mut ctx, &[Action::Confirm]);
    assert!(s.view(&ctx).list.is_none());
    assert_eq!(s.cursor(), "ford");
}

/// Find's nearest place is the nearest to the army, across and down
/// (here Kingsgate, moved beside Stone Mill, beats Millbrook); with three
/// towns, Next and Previous go opposite ways round them.
#[test]
fn find_picks_the_nearest_and_cycles_both_ways() {
    let mut ctx = ctx();
    let def = ctx
        .game
        .content
        .worldmaps
        .get_mut("test_world")
        .expect("a map");
    def.places.insert("city".into(), Pos::new(36, 20));
    let farm = def
        .map
        .nodes
        .iter_mut()
        .find(|n| n.id == "farm")
        .expect("the farm");
    farm.kind = NodeKind::Town {
        shops: Vec::new(),
        later: Vec::new(),
        capital: false,
    };
    let mut c = army(&ctx);
    c.world.as_mut().expect("on the map").at = "ford".into();
    let mut s = WorldMapScreen::new(c, 0.0);
    press(&mut s, &mut ctx, &[Action::WorldFind, Action::CursorDown]);
    assert_eq!(s.cursor(), "city");
    // The towns in the map's order: Millbrook, the farm, Kingsgate.
    press(&mut s, &mut ctx, &[Action::NextUnit]);
    assert_eq!(s.cursor(), "home");
    press(&mut s, &mut ctx, &[Action::PrevUnit, Action::PrevUnit]);
    assert_eq!(s.cursor(), "farm");
}

#[test]
fn the_cursor_pulses_from_full_to_half_and_back() {
    assert!((pulse(0.0) - 1.0).abs() < 1e-4);
    assert!((pulse(0.5) - 0.5).abs() < 1e-4);
    assert!((pulse(1.0) - 1.0).abs() < 1e-4);
    assert!((pulse(10.5) - 0.5).abs() < 1e-3);
}

/// The help line: `enter` with the cursor on the army, `travel` elsewhere.
#[test]
fn the_help_says_enter_on_the_army_and_travel_elsewhere() {
    let mut ctx = ctx();
    let mut s = screen(&ctx);
    assert!(
        s.view(&ctx).help.plain().contains("f enter"),
        "{}",
        s.view(&ctx).help
    );
    press(&mut s, &mut ctx, &[Action::CursorRight]);
    assert!(
        s.view(&ctx).help.plain().contains("f travel"),
        "{}",
        s.view(&ctx).help
    );
}

/// The Find key again closes Find.
#[test]
fn the_find_key_again_closes_it() {
    let mut ctx = ctx();
    let mut s = screen(&ctx);
    press(&mut s, &mut ctx, &[Action::WorldFind]);
    assert!(s.view(&ctx).list.is_some());
    press(&mut s, &mut ctx, &[Action::WorldFind]);
    assert!(s.view(&ctx).list.is_none());
}

/// A side quest not open yet says what it is in the panel.
#[test]
fn a_side_quest_says_so_in_the_panel() {
    let mut ctx = ctx();
    let mut s = screen(&ctx);
    // The places in the map's order: home, camp, cross, farm, ford, pass.
    for _ in 0..5 {
        press(&mut s, &mut ctx, &[Action::NextUnit]);
    }
    assert_eq!(s.cursor(), "pass");
    let panel = s.view(&ctx).panel;
    assert_eq!(panel.kind, "Side quest");
    assert_eq!(panel.lines, ["Not open yet", "Enemy level 1"]);
}

/// A capital says so in the panel, a town not.
#[test]
fn a_capital_says_so_in_the_panel() {
    let ctx = ctx();
    let mut s = screen(&ctx);
    s.cursor = "city".into();
    assert_eq!(s.view(&ctx).panel.kind, "Capital");
    s.cursor = "home".into();
    assert_eq!(s.view(&ctx).panel.kind, "Town");
}

/// A battle won shows as won, whatever its kind.
#[test]
fn a_battle_won_shows_as_won() {
    let ctx = ctx();
    let mut c = army(&ctx);
    c.world
        .as_mut()
        .expect("on the map")
        .cleared
        .insert("ford".into());
    let view = WorldMapScreen::new(c, 0.0).view(&ctx);
    let ford = view.places.iter().find(|p| p.pos == Pos::new(34, 13));
    assert_eq!(ford.map(|p| p.mark), Some(PlaceMark::Cleared));
    assert_eq!(ford.and_then(|p| p.level.clone()), None);
}

/// A place's neighbours on its row give way to its plate: a place put
/// where the ground shows glyphs on both sides of it clears them (a look
/// test).
#[test]
fn the_ground_gives_way_beside_a_plate() {
    use crate::console::{ConsoleSizes, ConsoleSpec};
    use crate::glyph_buffer::Cell;
    let ctx = ctx();
    let mut view = screen(&ctx).view(&ctx);
    let black = crate::color::Rgb::new(0, 0, 0);
    let paint = |view: &WorldMapView| {
        let mut buf = GlyphBuffer::with_spec(ConsoleSpec::PC, Cell::new(' ', black, black));
        glyph::paint(&ctx, view, &mut buf);
        buf
    };
    let before = paint(&view);
    let glyph = |buf: &GlyphBuffer, x, y| buf.get(x, y).map_or(' ', |c| c.glyph);
    let (ox, oy) = cell_of(&ctx, (0, 0));
    let (x, y) = (oy + 1..oy + 29)
        .flat_map(|y| (ox + 1..ox + 69).map(move |x| (x, y)))
        .find(|&(x, y)| glyph(&before, x - 1, y) != ' ' && glyph(&before, x + 1, y) != ' ')
        .expect("ground with glyphs");
    view.places.push(PlaceView {
        pos: Pos::new(x - ox, y - oy),
        mark: PlaceMark::Town,
        level: None,
        locked: false,
    });
    let after = paint(&view);
    assert_eq!(
        (glyph(&after, x - 1, y), glyph(&after, x + 1, y)),
        (' ', ' ')
    );
}

/// A level marker is centred over its place, a longer one too: "Lv12"
/// over Stone Mill (34, 13, cell (41, 13)) starts a cell to its left (a
/// look test).
#[test]
fn the_glyph_looks_level_marker_is_centred() {
    use crate::console::{ConsoleSizes, ConsoleSpec};
    use crate::glyph_buffer::Cell;
    let mut ctx = ctx();
    let def = ctx
        .game
        .content
        .worldmaps
        .get_mut("test_world")
        .expect("a map");
    let ford = def
        .map
        .nodes
        .iter_mut()
        .find(|n| n.id == "ford")
        .expect("the ford");
    ford.level = Some(12);
    let view = screen(&ctx).view(&ctx);
    let black = crate::color::Rgb::new(0, 0, 0);
    let mut buf = GlyphBuffer::with_spec(ConsoleSpec::PC, Cell::new(' ', black, black));
    glyph::paint(&ctx, &view, &mut buf);
    let (x, y) = cell_of(&ctx, (33, 12));
    let label: String = (x..x + 4)
        .filter_map(|x| buf.get(x, y).map(|c| c.glyph))
        .collect();
    assert_eq!(label, "Lv12");
}

/// A picture-look buffer of the screen's view on map `map` at `chapter`,
/// with the map's picture missing (so only the look's own items).
fn paint_pictures(ctx: &Ctx, s: &WorldMapScreen) -> GlyphBuffer {
    use crate::console::{ConsoleSizes, ConsoleSpec};
    use crate::glyph_buffer::Cell;
    let view = s.view(ctx);
    let black = crate::color::Rgb::new(0, 0, 0);
    let mut buf = GlyphBuffer::with_spec(ConsoleSpec::PC, Cell::new(' ', black, black));
    picture::paint(ctx, &view, "images/none.png", &mut buf);
    buf
}

/// The picture look's dots: one every 8 pixels from each turn of a road to
/// the next, centred in the cells, 4 × 4 inside a dark edge (a look test).
#[test]
fn the_picture_looks_dots_run_from_turn_to_turn() {
    use std::collections::BTreeSet;
    let ctx = ctx();
    let s = screen(&ctx);
    let view = s.view(&ctx);
    let buf = paint_pictures(&ctx, &s);
    let (ox, oy) = cell_of(&ctx, (0, 0));
    let centre = |p: Pos| ((ox + p.x) * 8 + 4, (oy + p.y) * 16 + 8);
    let mut want = BTreeSet::new();
    for pair in view.roads.iter().flat_map(|r| r.windows(2)) {
        let ((mut x, mut y), end) = (centre(pair[0]), centre(pair[1]));
        loop {
            want.insert((x, y));
            if (x, y) == end {
                break;
            }
            x += 8 * (end.0 - x).signum();
            y += 8 * (end.1 - y).signum();
        }
    }
    let path = ctx.palette.get(UiColor::Path);
    let dark = ctx.palette.get(UiColor::Black);
    let overlays = buf.overlays();
    let got: BTreeSet<_> = overlays
        .iter()
        .filter(|o| o.color == path)
        .map(|o| {
            assert_eq!((o.rect.w, o.rect.h), (4, 4));
            (o.rect.x + 2, o.rect.y + 2)
        })
        .collect();
    assert_eq!(got, want);
    for &(x, y) in &want {
        let edge = PxRect::new(x - 3, y - 3, 6, 6);
        assert!(
            overlays.iter().any(|o| o.rect == edge && o.color == dark),
            "({x}, {y})"
        );
    }
}

/// The picture look on a map smaller than the screen: its places where
/// the map is centred (cell (22, 9)), each plate inside a dark edge, the
/// symbol in the plate's ink (an empty place's in its own colour), the
/// level marker centred above (a look test).
#[test]
fn the_picture_look_puts_a_small_maps_places_where_it_is_centred() {
    let mut ctx = ctx();
    let def = ctx
        .game
        .content
        .worldmaps
        .get_mut("test_world_2")
        .expect("a map");
    let keep = def
        .map
        .nodes
        .iter_mut()
        .find(|n| n.id == "keep")
        .expect("the keep");
    keep.level = Some(12);
    let mut c = army(&ctx);
    c.chapter = "test_wm3".into();
    c.world = None;
    c.enter_world(&ctx.game.content.worldmaps["test_world_2"].map);
    let s = WorldMapScreen::new(c, 0.0);
    // The map's picture stretched over the map where it is centred:
    // 40 × 12 cells.
    {
        use crate::console::{ConsoleSizes, ConsoleSpec};
        use crate::glyph_buffer::Cell;
        let black = crate::color::Rgb::new(0, 0, 0);
        let mut buf = GlyphBuffer::with_spec(ConsoleSpec::PC, Cell::new(' ', black, black));
        picture::paint(&ctx, &s.view(&ctx), "images/test_card.png", &mut buf);
        let ground = buf.sprites().into_iter().next().expect("the picture");
        let (x, y) = cell_of_2((0, 0));
        assert_eq!(ground.dest, PxRect::new(x * 8, y * 16, 320, 192));
    }
    let buf = paint_pictures(&ctx, &s);
    // Salt Keep at (30, 6): its plate 16 × 16 on its cell, "Lv12" from the
    // cell before it, above it.
    let ink = ctx.palette.lookup("panel_bg").expect("a color");
    let (x, y) = cell_of_2((30, 6));
    let symbol = buf.get(x, y).copied().expect("a cell");
    assert_eq!((symbol.glyph, symbol.fg), ('‼', ink));
    let label: String = (x - 1..x + 3)
        .filter_map(|x| buf.get(x, y - 1).map(|c| c.glyph))
        .collect();
    assert_eq!(label, "Lv12");
    let dark = ctx.palette.get(UiColor::Black);
    let plate = plate_px((x, y));
    let edge = PxRect::new(plate.x - 1, plate.y - 1, 18, 18);
    assert!(
        buf.overlays()
            .iter()
            .any(|o| o.rect == edge && o.color == dark)
    );
    // The army at Grey Harbor (6, 6), on a blue plate when the game has
    // no unit pictures.
    let player = ctx.palette.get(UiColor::Player);
    let army = plate_px(cell_of_2((6, 6)));
    assert!(
        buf.overlays()
            .iter()
            .any(|o| o.rect == army && o.color == player)
    );
}

/// The picture look: Stone Mill's "Lv5" centred over it, the help line
/// on the bottom row (a look test).
#[test]
fn the_picture_look_centres_a_short_level_and_ends_with_the_help() {
    let ctx = ctx();
    let s = screen(&ctx);
    let buf = paint_pictures(&ctx, &s);
    let (x, y) = cell_of(&ctx, (33, 12));
    let label: String = (x..x + 3)
        .filter_map(|x| buf.get(x, y).map(|c| c.glyph))
        .collect();
    assert_eq!(label, "Lv5");
    let bottom = i32::from(buf.height()) - 1;
    let help: String = (1..40)
        .filter_map(|x| buf.get(x, bottom).map(|c| c.glyph))
        .collect();
    let want = s.view(&ctx).help.plain();
    assert!(
        want.starts_with(help.trim_end()) && !help.trim().is_empty(),
        "{help:?}"
    );
}

/// The picture look's symbol of an empty place is in its own colour.
#[test]
fn the_picture_looks_empty_place_is_a_dot_in_its_colour() {
    let ctx = ctx();
    let s = screen(&ctx);
    let buf = paint_pictures(&ctx, &s);
    // The crossroads at (24, 16).
    let (x, y) = cell_of(&ctx, (24, 16));
    let cross = buf.get(x, y).copied().expect("a cell");
    let path = ctx.palette.lookup("path").expect("a color");
    assert_eq!((cross.glyph, cross.fg), ('●', path));
}

/// The picture look's cursor: two arms at each corner of the plate, inside
/// a dark edge (a look test).
#[test]
fn the_picture_looks_cursor_has_two_arms_at_each_corner() {
    use crate::glyph_buffer::Layer;
    use std::collections::BTreeSet;
    let ctx = ctx();
    let s = screen(&ctx);
    let buf = paint_pictures(&ctx, &s);
    // Millbrook at (14, 20): the plate on its cell.
    let plate = plate_px(cell_of(&ctx, (14, 20)));
    let (x, y) = (plate.x, plate.y);
    assert_eq!(cell_of(&ctx, (14, 20)), ((x + 8) / 8, y / 16));
    let rect = |dx, dy, w, h| (x + dx, y + dy, w, h);
    let want: BTreeSet<_> = [
        rect(-2, -2, 6, 4),
        rect(-2, -2, 4, 6),
        rect(12, -2, 6, 4),
        rect(14, -2, 4, 6),
        rect(-2, 14, 6, 4),
        rect(-2, 12, 4, 6),
        rect(12, 14, 6, 4),
        rect(14, 12, 4, 6),
        rect(-1, -1, 4, 2),
        rect(-1, -1, 2, 4),
        rect(13, -1, 4, 2),
        rect(15, -1, 2, 4),
        rect(-1, 15, 4, 2),
        rect(-1, 13, 2, 4),
        rect(13, 15, 4, 2),
        rect(15, 13, 2, 4),
    ]
    .into_iter()
    .collect();
    let got: BTreeSet<_> = buf
        .overlays()
        .iter()
        .filter(|o| o.layer == Layer::Over)
        .map(|o| (o.rect.x, o.rect.y, o.rect.w, o.rect.h))
        .filter(|&(ox, oy, _, _)| (x - 2..x + 18).contains(&ox) && (y - 2..y + 18).contains(&oy))
        .collect();
    assert_eq!(got, want);
    // At full brightness the arms are the cursor's own colour.
    assert!((s.view(&ctx).cursor_brightness - 1.0).abs() < 1e-4);
    let cursor = ctx.palette.get(UiColor::Cursor);
    let arm = PxRect::new(x - 1, y - 1, 4, 2);
    assert!(
        buf.overlays()
            .iter()
            .any(|o| o.rect == arm && o.color == cursor)
    );
}

/// The picture look with unit pictures: the lead's map sprite, twice its
/// size, standing on the army's plate (a look test).
#[test]
fn the_picture_looks_army_is_the_leads_sprite_on_its_plate() {
    let mut ctx = ctx();
    let units = ctx.game.content.tilesets["test_units"].clone();
    ctx.game
        .content
        .tilesets
        .insert(crate::map_view::GAME_TILESET.into(), units);
    let s = screen(&ctx);
    let buf = paint_pictures(&ctx, &s);
    let sprite = buf.sprites().into_iter().next().expect("the lead's sprite");
    let (w, h) = (sprite.src.w * 2, sprite.src.h * 2);
    assert!(w > 0 && h > 0);
    // Millbrook's plate, at (14, 20), 16 × 16.
    let plate = plate_px(cell_of(&ctx, (14, 20)));
    let dest = PxRect::new(plate.x + 8 - w / 2, plate.y + 16 - h, w, h);
    assert_eq!(sprite.dest, dest);
}

/// The picture look's list: its title on a tab one cell into the list.
#[test]
fn the_picture_looks_list_title_sits_one_cell_in() {
    let mut ctx = ctx();
    let mut s = screen(&ctx);
    press(&mut s, &mut ctx, &[Action::WorldFind]);
    let title = s.view(&ctx).list.expect("Find").title;
    let buf = paint_pictures(&ctx, &s);
    let first = title.chars().next().expect("a title");
    assert_eq!(buf.get(37, 4).map(|c| c.glyph), Some(' '));
    assert_eq!(buf.get(38, 4).map(|c| c.glyph), Some(first));
}

/// The army walks one place every `STEP_S`: halfway, it is at the
/// crossroads, not yet at the farm.
#[test]
fn the_army_walks_one_place_a_step() {
    let mut ctx = ctx();
    let mut s = screen(&ctx);
    press(
        &mut s,
        &mut ctx,
        &[Action::NextUnit, Action::NextUnit, Action::NextUnit],
    );
    assert_eq!(s.cursor(), "farm");
    press(&mut s, &mut ctx, &[Action::Confirm]);
    frame(&mut s, &mut ctx, &[], STEP_S * 1.1);
    assert!(s.walking());
    assert_eq!(s.view(&ctx).army, Pos::new(24, 16));
    frame(&mut s, &mut ctx, &[], STEP_S);
    assert!(!s.walking());
    assert_eq!(s.view(&ctx).army, Pos::new(18, 11));
}

#[test]
fn distance_counts_a_cell_down_as_twice_one_across() {
    assert_eq!(distance(Pos::new(0, 0), Pos::new(1, 2)), 8 + 32);
    assert_eq!(distance(Pos::new(3, 4), Pos::new(1, 1)), 16 + 48);
}

/// A map smaller than the screen's map area is drawn centred: the second
/// test act (40 × 12).
#[test]
fn a_small_map_is_drawn_where_it_is_centred() {
    use crate::console::{ConsoleSizes, ConsoleSpec};
    use crate::glyph_buffer::Cell;
    let ctx = ctx();
    let mut c = army(&ctx);
    c.chapter = "test_wm3".into();
    c.world = None;
    c.enter_world(&ctx.game.content.worldmaps["test_world_2"].map);
    let view = WorldMapScreen::new(c, 0.0).view(&ctx);
    let black = crate::color::Rgb::new(0, 0, 0);
    let mut buf = GlyphBuffer::with_spec(ConsoleSpec::PC, Cell::new(' ', black, black));
    glyph::paint(&ctx, &view, &mut buf);
    // Salt Keep at (30, 6), the army at Grey Harbor (6, 6), its flag above.
    let at = |p| {
        let (x, y) = cell_of_2(p);
        buf.get(x, y).map(|c| c.glyph)
    };
    assert_eq!(at((30, 6)), Some('‼'));
    assert_eq!(at((6, 6)), Some('M'));
    assert_eq!(at((6, 5)), Some('▼'));
}

/// A road running down is wider than its cell: the ground's glyphs beside
/// it give way (a look test).
#[test]
fn the_ground_gives_way_beside_a_road_running_down() {
    use crate::console::{ConsoleSizes, ConsoleSpec};
    use crate::glyph_buffer::Cell;
    let ctx = ctx();
    let view = screen(&ctx).view(&ctx);
    let black = crate::color::Rgb::new(0, 0, 0);
    let mut buf = GlyphBuffer::with_spec(ConsoleSpec::PC, Cell::new(' ', black, black));
    glyph::paint(&ctx, &view, &mut buf);
    let mut checked = 0;
    let (ox, oy) = cell_of(&ctx, (0, 0));
    for pair in view.roads.iter().flat_map(|r| r.windows(2)) {
        let (a, b) = (pair[0], pair[1]);
        if a.x != b.x {
            continue;
        }
        for y in oy + a.y.min(b.y) + 1..oy + a.y.max(b.y) {
            for x in [ox + a.x - 1, ox + a.x + 1] {
                assert_eq!(buf.get(x, y).map(|c| c.glyph), Some(' '), "({x}, {y})");
                checked += 1;
            }
        }
    }
    assert!(checked > 20, "{checked}");
}

/// Confirm on another place sends the army there, one place at a time;
/// the campaign has it there at once.
#[test]
fn the_army_walks_to_where_it_is_sent() {
    let mut ctx = ctx();
    let mut s = screen(&ctx);
    press(&mut s, &mut ctx, &[Action::CursorRight]);
    assert_eq!(s.cursor(), "cross");
    press(&mut s, &mut ctx, &[Action::Confirm]);
    assert!(s.walking());
    assert_eq!(at(&s), "cross");
    assert_eq!(s.view(&ctx).army, Pos::new(14, 20), "still at its start");
    let t = arrive(&mut s, &mut ctx);
    assert!(matches!(t, Transition::None));
    assert_eq!(s.view(&ctx).army, Pos::new(24, 16));
    assert_eq!(s.view(&ctx).panel.title, "Crossroads");
}

/// Confirm while walking finishes the walk at once.
#[test]
fn confirm_finishes_the_walk() {
    let mut ctx = ctx();
    let mut s = screen(&ctx);
    press(&mut s, &mut ctx, &[Action::CursorRight, Action::Confirm]);
    press(&mut s, &mut ctx, &[Action::Confirm]);
    assert!(!s.walking());
    assert_eq!(s.view(&ctx).army, Pos::new(24, 16));
}

/// Arriving at a battle not yet won starts it (Nick: forced).
#[test]
fn arriving_at_a_battle_pops_with_it() {
    let mut ctx = ctx();
    let mut s = screen(&ctx);
    press(
        &mut s,
        &mut ctx,
        &[Action::CursorRight, Action::CursorRight],
    );
    assert_eq!(s.cursor(), "ford");
    press(&mut s, &mut ctx, &[Action::Confirm]);
    assert_eq!(ctx.game.ambience.cue(), Some("bed_meadow_river"));
    let t = arrive(&mut s, &mut ctx);
    // The map's bed fades out with it (1332).
    assert_eq!(ctx.game.ambience.cue(), None);
    let battle: WorldBattle = popped_with(t).expect("a battle");
    assert_eq!(battle.node, "ford");
    let world = battle.campaign.world.expect("on the map");
    assert_eq!(world.at, "ford");
}

/// Confirm on a battle the army already stands at (a campaign loaded
/// there) starts it.
#[test]
fn confirm_on_an_unwon_battle_the_army_is_at_starts_it() {
    let mut ctx = ctx();
    let mut c = army(&ctx);
    c.world.as_mut().expect("on the map").at = "ford".into();
    let mut s = WorldMapScreen::new(c, 0.0);
    let t = press(&mut s, &mut ctx, &[Action::Confirm]);
    let battle: WorldBattle = popped_with(t).expect("a battle");
    assert_eq!(battle.node, "ford");
}

/// Arriving at a town opens it, with the setting on (the default); with
/// it off, only Confirm on it does.
#[test]
fn a_town_opens_on_arrival_unless_the_setting_is_off() {
    let mut ctx = ctx();
    let mut s = screen(&ctx);
    press(&mut s, &mut ctx, &[Action::CursorDown, Action::Confirm]);
    arrive(&mut s, &mut ctx);
    let list = s.view(&ctx).list.expect("Kingsgate's shops");
    assert_eq!(list.title, "Kingsgate");
    let rows: Vec<String> = list
        .menu
        .items
        .iter()
        .map(|i| crate::widgets::menu::text_of(&i.label).to_string())
        .collect();
    assert_eq!(rows, ["Tailor", "Blacksmith"]);
    press(&mut s, &mut ctx, &[Action::Cancel]);
    assert!(s.view(&ctx).list.is_none());

    let mut ctx = crate::screen::tests::ctx();
    ctx.preview_settings(|s| s.game.towns = crate::settings::TownsOpen::OnConfirm);
    let mut s = screen(&ctx);
    press(&mut s, &mut ctx, &[Action::CursorDown, Action::Confirm]);
    arrive(&mut s, &mut ctx);
    assert!(s.view(&ctx).list.is_none());
    press(&mut s, &mut ctx, &[Action::Confirm]);
    assert_eq!(s.view(&ctx).list.map(|l| l.title), Some("Kingsgate".into()));
}

/// A town's shop opens over the map; the campaign comes back from it.
#[test]
fn a_shop_opens_from_a_town_and_its_campaign_comes_back() {
    let mut ctx = ctx();
    let mut s = screen(&ctx);
    press(&mut s, &mut ctx, &[Action::Confirm]);
    let t = press(&mut s, &mut ctx, &[Action::CursorDown, Action::Confirm]);
    let Transition::Push(shop) = t else {
        panic!("no shop");
    };
    assert_eq!(shop.name(), "town_shop");
    let mut richer = s.campaign().clone();
    richer.gold = 1;
    s.uncovered(&mut ctx, Some(ScreenResult::new(richer)));
    assert_eq!(s.campaign().gold, 1);
    assert!(s.view(&ctx).list.is_none());
}

/// Cancel opens the menu: Save, Camp, Options; Save opens the slot picker.
#[test]
fn the_menu_saves_camps_and_opens_options() {
    let mut ctx = ctx();
    let mut s = screen(&ctx);
    press(&mut s, &mut ctx, &[Action::Cancel]);
    let list = s.view(&ctx).list.expect("the menu");
    assert_eq!(list.menu.items.len(), 3);
    let t = press(&mut s, &mut ctx, &[Action::Confirm]);
    let Transition::Push(picker) = t else {
        panic!("no slot picker");
    };
    assert_eq!(picker.name(), "save_slots");
    press(&mut s, &mut ctx, &[Action::Cancel]);
    let t = press(&mut s, &mut ctx, &[Action::CursorDown, Action::Confirm]);
    assert!(matches!(t, Transition::Push(ref camp) if camp.name() == "camp"));
    press(&mut s, &mut ctx, &[Action::Cancel]);
    let t = press(&mut s, &mut ctx, &[Action::CursorUp, Action::Confirm]);
    assert!(matches!(t, Transition::Push(ref o) if o.name() == "options"));
}

/// The music requests the screen made since the last call: without the
/// place's bed (1332), whose fades ask every frame.
fn music(ctx: &mut Ctx) -> Vec<AudioRequest> {
    let mut asked = ctx.audio.take();
    asked.retain(|r| {
        !matches!(
            r,
            AudioRequest::StartSound { .. }
                | AudioRequest::SoundVolume { .. }
                | AudioRequest::StopSound { .. }
        )
    });
    asked
}

/// The bed (1332): the map's on the map and in a town with none of its
/// own, a town's own while it is open, and the map's again after it.
#[test]
fn the_maps_bed_plays_and_a_towns_own_while_it_is_open() {
    let mut ctx = ctx();
    let worlds = &mut ctx.game.content.worldmaps;
    let world = worlds.get_mut("test_world").unwrap();
    world.place_ambience.insert("city".into(), "hall".into());
    let table = &mut ctx.game.content.ambience;
    let hall = [("noon".to_owned(), "hall_bed".to_owned())].into();
    table.ambiences.insert("hall".into(), hall);
    let mut s = screen(&ctx);
    press(&mut s, &mut ctx, &[]);
    assert_eq!(ctx.game.ambience.cue(), Some("bed_meadow_river"));
    // Millbrook has none of its own: the map's goes on.
    press(&mut s, &mut ctx, &[Action::Confirm]);
    assert!(matches!(s.open, Open::Town(..)));
    assert_eq!(ctx.game.ambience.cue(), Some("bed_meadow_river"));
    press(&mut s, &mut ctx, &[Action::Cancel]);
    // Kingsgate's own while it is open, then the map's again.
    s.open = Open::Town("city".into(), Menu::new(Vec::new()));
    press(&mut s, &mut ctx, &[]);
    assert_eq!(ctx.game.ambience.cue(), Some("hall_bed"));
    s.open = Open::Nothing;
    press(&mut s, &mut ctx, &[]);
    assert_eq!(ctx.game.ambience.cue(), Some("bed_meadow_river"));
}

/// Music: the map's track on the map, a town's own cue while it is open
/// (Nick: "while interacting with a town"), the map's again once it
/// closes, and after a screen over the map.
#[test]
fn a_towns_music_while_it_is_open_then_the_maps() {
    let mut ctx = ctx();
    let mut s = screen(&ctx);
    press(&mut s, &mut ctx, &[]);
    let map = Speaker::faded_in(&ctx, "world_map");
    assert_eq!(music(&mut ctx), std::slice::from_ref(&map));
    // Confirm on Millbrook, where the army stands: its shops and its cue,
    // an ordinary switch (the manifest's: the map's track fades out over
    // its fade, then the town's starts at full gain).
    press(&mut s, &mut ctx, &[Action::Confirm]);
    music(&mut ctx);
    press(&mut s, &mut ctx, &[]);
    let village = AudioRequest::play_music("village", None);
    assert_eq!(music(&mut ctx), std::slice::from_ref(&village));
    let mut speaker = Speaker::new(&ctx);
    ctx.audio.play_music("world_map");
    speaker.play(&mut ctx, 0.0);
    ctx.audio.play_music("village");
    let fade = f32::from(u16::try_from(ctx.game.content.audio.music_fade_ms).unwrap()) / 1000.0;
    speaker.play(&mut ctx, fade / 2.0);
    assert!((speaker.gain("world_map") - 0.5).abs() < 0.01);
    assert_eq!(speaker.gain("village"), 0.0);
    speaker.play(&mut ctx, fade / 2.0 + 0.01);
    speaker.play(&mut ctx, 0.0);
    assert_eq!(speaker.gain("world_map"), 0.0);
    assert_eq!(speaker.gain("village"), 1.0, "{:?}", speaker.commands());
    press(&mut s, &mut ctx, &[Action::Cancel]);
    music(&mut ctx);
    press(&mut s, &mut ctx, &[]);
    assert_eq!(music(&mut ctx), std::slice::from_ref(&map));
    s.uncovered(&mut ctx, None);
    frame(&mut s, &mut ctx, &[], 0.01);
    assert_eq!(music(&mut ctx), [map]);
}

/// The map's track plays to its end, fades, the map is quiet 30 s, then
/// it starts again (`audio.md`, *The world map*).
#[test]
fn the_maps_track_rests_between_rounds() {
    let mut ctx = ctx();
    let mut s = screen(&ctx);
    press(&mut s, &mut ctx, &[Action::CursorUp, Action::Confirm]);
    arrive(&mut s, &mut ctx);
    ctx.audio.take();
    let manifest = &ctx.game.content.audio;
    let length = f64::from(manifest.music["world_map"].length_ms) / 1000.0;
    let fade = f64::from(FADE_OUT_MS) / 1000.0;
    frame(&mut s, &mut ctx, &[], length - fade);
    let stop = AudioRequest::stop_music_with(FADE_OUT_MS);
    assert_eq!(ctx.audio.take(), [stop]);
    frame(&mut s, &mut ctx, &[], fade + QUIET_S - 1.0);
    assert_eq!(ctx.audio.take(), []);
    frame(&mut s, &mut ctx, &[], 1.0);
    let again = Speaker::faded_in(&ctx, "world_map");
    assert_eq!(ctx.audio.take(), [again]);
}

/// `secs` seconds of the map in frames of 0.1 s, each heard by `speaker`.
fn play(s: &mut WorldMapScreen, ctx: &mut Ctx, speaker: &mut Speaker, secs: f64) {
    let mut left = secs;
    while left > 0.05 {
        left -= 0.1;
        frame(s, ctx, &[], 0.1);
        speaker.play(ctx, 0.1);
    }
}

/// How many times the map's track has started, each at zero gain.
fn starts(speaker: &Speaker) -> usize {
    let start = crate::audio::MusicCommand::start("world_map", 0.0);
    speaker.commands().iter().filter(|c| **c == start).count()
}

/// The whole cycle by the clock (ticket 1080, `audio.md`, *Starting
/// values*): the map's track fades in over 3 s, fades out over the 3 s
/// that end it (not the manifest's 500 ms), the map is silent 30 s, then it starts again at zero gain and reaches full
/// gain over 3 s.
#[test]
fn the_maps_track_fades_in_again_after_thirty_seconds_of_quiet() {
    let mut ctx = ctx();
    let mut speaker = Speaker::new(&ctx);
    let mut s = screen(&ctx);
    press(&mut s, &mut ctx, &[]);
    speaker.play(&mut ctx, 0.0);
    let audio = &ctx.game.content.audio;
    let length = f64::from(audio.music["world_map"].length_ms) / 1000.0;
    let fade = f64::from(FADE_OUT_MS) / 1000.0;
    assert_eq!(starts(&speaker), 1, "{:?}", speaker.commands());
    play(&mut s, &mut ctx, &mut speaker, 1.5);
    assert!((speaker.gain("world_map") - 0.5).abs() < 0.05);
    play(&mut s, &mut ctx, &mut speaker, 1.6);
    assert!(speaker.gain("world_map") > 0.99);
    // Full gain until 3 s before the end, half way down 1.5 s before it,
    // silent at it.
    play(&mut s, &mut ctx, &mut speaker, length - fade - 3.1 - 0.1);
    assert!(speaker.gain("world_map") > 0.99);
    play(&mut s, &mut ctx, &mut speaker, fade / 2.0 + 0.1);
    let gain = speaker.gain("world_map");
    assert!((gain - 0.5).abs() < 0.05, "{gain}");
    play(&mut s, &mut ctx, &mut speaker, fade / 2.0 + 0.1);
    assert_eq!(speaker.gain("world_map"), 0.0);
    play(&mut s, &mut ctx, &mut speaker, QUIET_S - 0.3);
    assert_eq!(starts(&speaker), 1, "the quiet is silent");
    play(&mut s, &mut ctx, &mut speaker, 0.3);
    assert_eq!(starts(&speaker), 2, "{:?}", speaker.commands());
    assert!(speaker.gain("world_map") < 0.1);
    play(&mut s, &mut ctx, &mut speaker, 3.0);
    assert!(speaker.gain("world_map") > 0.99);
}

/// The glyph look: each place's plate and the army's in pixels under the
/// glyphs, and the roads as bands (a look test: it reads overlays).
#[test]
fn the_glyph_look_draws_plates_and_road_bands() {
    use crate::console::{ConsoleSizes, ConsoleSpec};
    use crate::glyph_buffer::{Cell, Layer};
    let ctx = ctx();
    let view = screen(&ctx).view(&ctx);
    let mut buf = GlyphBuffer::with_spec(
        ConsoleSpec::PC,
        Cell::new(
            ' ',
            crate::color::Rgb::new(0, 0, 0),
            crate::color::Rgb::new(0, 0, 0),
        ),
    );
    glyph::paint(&ctx, &view, &mut buf);
    let story = ctx.palette.lookup("text_highlight").expect("a color");
    let under: Vec<_> = buf
        .overlays()
        .into_iter()
        .filter(|o| o.layer == Layer::Under)
        .collect();
    // Stone Mill's plate: 16 × 16, centred on its cell (34, 13).
    let plate = under.iter().find(|o| o.color == story).expect("a plate");
    assert_eq!(plate.rect, plate_px(cell_of(&ctx, (34, 13))));
    let at = |p| {
        let (x, y) = cell_of(&ctx, p);
        buf.get(x, y).map(|c| c.glyph)
    };
    assert_eq!(at((34, 13)), Some('‼'));
    assert_eq!(at((33, 12)), Some('L'), "Lv1 above");
    // The army's flag.
    assert_eq!(at((14, 19)), Some('▼'));
}

/// The picture look, for a map with a picture: the picture under the
/// places, stretched over the map; the roads as dots; the same plates;
/// no flag (Nick). A look test: it reads the sprites and overlays.
#[test]
fn the_picture_look_draws_the_maps_picture_dotted_roads_and_no_flag() {
    use crate::console::{ConsoleSizes, ConsoleSpec};
    use crate::glyph_buffer::{Cell, Layer};
    let mut ctx = ctx();
    let def = ctx
        .game
        .content
        .worldmaps
        .get_mut("test_world")
        .expect("a map");
    def.picture = Some("images/test_card.png".into());
    let view = screen(&ctx).view(&ctx);
    let black = crate::color::Rgb::new(0, 0, 0);
    let mut buf = GlyphBuffer::with_spec(ConsoleSpec::PC, Cell::new(' ', black, black));
    picture::paint(&ctx, &view, "images/test_card.png", &mut buf);
    let sprites = buf.sprites();
    let card = ctx
        .game
        .content
        .images
        .id("images/test_card.png")
        .expect("the card");
    let ground = sprites
        .iter()
        .find(|s| s.image == card)
        .expect("the picture");
    // Over the 70 × 30 map's cells, where it is centred.
    let (x, y) = cell_of(&ctx, (0, 0));
    assert_eq!(
        (ground.dest.x, ground.dest.y, ground.dest.w, ground.dest.h),
        (x * 8, y * 16, 560, 480)
    );
    let info = ctx.game.content.images.info(card).expect("its size");
    let (w, h) = (i32::try_from(info.width), i32::try_from(info.height));
    assert_eq!(
        ground.src,
        PxRect::new(0, 0, w.unwrap_or(0), h.unwrap_or(0))
    );
    assert!(ground.src.w > 1 && ground.src.h > 1);
    assert_eq!(ground.layer, Layer::Under);
    // Dots: 4 × 4 squares in the path colour.
    let path = ctx.palette.get(UiColor::Path);
    let dots = buf
        .overlays()
        .into_iter()
        .filter(|o| o.color == path && o.rect.w == 4 && o.rect.h == 4)
        .count();
    assert!(dots > 20, "{dots} dots");
    // Stone Mill's plate, and no flag over the army.
    let story = ctx.palette.lookup("text_highlight").expect("a color");
    assert!(
        buf.overlays()
            .iter()
            .any(|o| o.color == story && o.rect.w == 16)
    );
    let at = |p| {
        let (x, y) = cell_of(&ctx, p);
        buf.get(x, y).map(|c| c.glyph)
    };
    assert_eq!(at((34, 13)), Some('‼'));
    assert_ne!(at((14, 19)), Some('▼'));
}

/// The screen paints with pictures only when the player's look is
/// pictures and the map has a picture.
#[test]
fn pictures_need_the_look_and_a_picture() {
    use crate::console::{ConsoleSizes, ConsoleSpec};
    use crate::glyph_buffer::Cell;
    let mut ctx = ctx();
    let black = crate::color::Rgb::new(0, 0, 0);
    let painted = |ctx: &Ctx| {
        let mut buf = GlyphBuffer::with_spec(ConsoleSpec::PC, Cell::new(' ', black, black));
        screen(ctx).draw(ctx, &mut buf);
        buf.sprites().len()
    };
    ctx.preview_settings(|s| s.game.map_look = MapLook::Pictures);
    assert_eq!(painted(&ctx), 0, "no picture: glyphs");
    let def = ctx
        .game
        .content
        .worldmaps
        .get_mut("test_world")
        .expect("a map");
    def.picture = Some("images/test_card.png".into());
    assert!(painted(&ctx) > 0);
    ctx.preview_settings(|s| s.game.map_look = MapLook::Glyphs);
    assert_eq!(painted(&ctx), 0, "glyphs chosen");
}

#[test]
fn skirmish_marks_levels_find_rows_and_hover_work_in_both_skins() {
    use crate::console::{ConsoleSizes, ConsoleSpec};
    use trpg_core::RandomSkirmish;
    let ctx = ctx();
    let mut s = screen(&ctx);
    s.campaign.flags.insert("test_skirmishes".into(), true);
    let w = s.campaign.world.as_mut().expect("world");
    w.cleared.insert("ford".into());
    w.skirmishes.insert(
        "ford".into(),
        RandomSkirmish {
            battle: "test_random_wood".into(),
            level: 4,
            size: 5,
            seed: 12,
            reward: None,
        },
    );
    s.cursor = "guard".into();
    let fixed = s.view(&ctx);
    assert!(
        fixed
            .panel
            .lines
            .iter()
            .any(|s| s == "Blocks the path until won")
    );
    s.cursor = "ford".into();
    let random = s.view(&ctx);
    assert_eq!(random.panel.kind, "Random skirmish");
    assert_eq!(random.panel.lines, ["Enemy level 4"]);
    assert_eq!(s.cycle(&ctx, Some(FindKind::RandomSkirmishes)), ["ford"]);
    assert_eq!(
        s.cycle(&ctx, Some(FindKind::FixedSkirmishes)),
        ["guard", "training"]
    );
    assert!(
        !s.cycle(&ctx, Some(FindKind::StoryBattles))
            .contains(&"ford".into())
    );
    insta::assert_debug_snapshot!((fixed.places, fixed.panel, random.panel));
    for pictures in [false, true] {
        let view = s.view(&ctx);
        let mut buf = GlyphBuffer::with_spec(
            ConsoleSpec::PC,
            crate::glyph_buffer::Cell::new(
                ' ',
                ctx.palette.get(UiColor::Text),
                ctx.palette.get(UiColor::Black),
            ),
        );
        if pictures {
            picture::paint(&ctx, &view, "test_world.png", &mut buf);
        } else {
            glyph::paint(&ctx, &view, &mut buf);
        }
        let at = |p| {
            let (x, y) = cell_of(&ctx, p);
            buf.get(x, y)
        };
        assert_eq!(at((54, 20)).map(|c| c.glyph), Some('!'));
        assert_eq!(at((34, 13)).map(|c| c.glyph), Some('?'));
        assert_eq!(at((53, 19)).map(|c| c.glyph), Some('L'));
        assert_eq!(at((33, 12)).map(|c| c.glyph), Some('L'));
        assert_eq!(at((53, 19)).map(|c| c.fg), ctx.palette.lookup("enemy"));
        assert_eq!(at((33, 12)).map(|c| c.fg), ctx.palette.lookup("text_dim"));
        assert_eq!(glyph::plate(PlaceMark::FixedSkirmish), ("enemy", '!'));
        assert_eq!(glyph::plate(PlaceMark::RandomSkirmish), ("text_dim", '?'));
    }
}

#[test]
fn winning_a_fixed_skirmish_shows_a_cleared_mark_without_a_level_or_blocked_path() {
    let ctx = ctx();
    let mut s = screen(&ctx);
    s.campaign.flags.insert("test_skirmishes".into(), true);
    let def = &ctx.game.content.worldmaps["test_world"];
    s.campaign.clear_node(&def.map, "guard", None, None);
    s.cursor = "guard".into();
    let view = s.view(&ctx);
    let place = view
        .places
        .iter()
        .find(|p| p.pos == def.places["guard"])
        .expect("guard");
    assert_eq!(place.mark, PlaceMark::Cleared);
    assert_eq!(place.level, None);
    assert_eq!(view.panel.kind, "Fixed skirmish");
    assert_eq!(view.panel.lines, ["Won"]);
}

#[test]
fn world_map_declares_its_actions() {
    let screen = screen(&crate::screen::tests::ctx());
    crate::screens::actions::assert_declares(&screen, crate::screens::actions::WORLD_MAP);
}

/// The cursor pulses from when it last moved while idle motion is on, and
/// holds at full brightness while it is off, as in a test's frame (1290).
#[test]
fn the_cursor_pulses_from_its_last_move_only_with_idle_motion() {
    use crate::screen::IdleMotion;
    let mut ctx = ctx();
    let mut s = screen(&ctx);
    ctx.clock_s = 2.25;
    s.point(&mut ctx, "bridge");
    // Half a second after the move: the pulse at its faintest (a whole
    // second, or one and a fifth, would be bright).
    ctx.clock_s = 2.75;
    let faintest = pulse(0.5);
    assert!(faintest < 0.9, "{faintest}");
    ctx.idle_motion = IdleMotion::On;
    assert!((s.view(&ctx).cursor_brightness - faintest).abs() < 1e-4);
    ctx.idle_motion = IdleMotion::Off;
    assert!((s.view(&ctx).cursor_brightness - 1.0).abs() < 1e-4);
}

/// Ticket 0257: the help line names its keys, each key in a key span, in the order
/// `key_name` names them.
#[test]
fn the_help_line_holds_its_keys_in_order() {
    use crate::widgets::help::{key_spans, spans_of};
    let ctx = ctx();
    let s = screen(&ctx);
    let names = [
        "Cursor",
        "Confirm",
        "PrevUnit",
        "NextUnit",
        "WorldArmy",
        "WorldFind",
        "Cancel",
    ];
    let want = spans_of(ctx.help_keys(), &names);
    assert_eq!(key_spans(&s.view(&ctx).help), want);
}

/// Ticket 1296: without voice clips (the Playdate) the map looks for no
/// battle's lines.
#[test]
fn without_clips_the_map_looks_for_no_lines() {
    let mut ctx = ctx();
    assert!(!ctx.has_voices());
    let mut s = screen(&ctx);
    press(&mut s, &mut ctx, &[]);
    assert_eq!(s.voices_at, None);
}

/// Ticket 1296: with clips, the map looks for the battles' lines from
/// where the army stands, and again once it has moved.
#[test]
fn the_map_looks_again_once_the_army_moves() {
    let (mut ctx, _) = crate::tips::voice::testing::voiced();
    let mut s = screen(&ctx);
    press(&mut s, &mut ctx, &[]);
    assert_eq!(s.voices_at.as_deref(), Some("home"));
    press(
        &mut s,
        &mut ctx,
        &[Action::CursorRight, Action::CursorRight],
    );
    press(&mut s, &mut ctx, &[Action::Confirm]);
    press(&mut s, &mut ctx, &[]);
    assert_eq!(s.voices_at.as_deref(), Some("ford"));
}

/// Both looks of the world map frame its panel and the list beside it,
/// the list's title on its plate (1381).
#[test]
fn the_picture_look_frames_the_panel_and_the_list() {
    use crate::frames::tests::{assert_framed, assert_menus_framed, assert_plated, bought_frames};
    let mut c = ctx();
    c.game.content.frames = bought_frames();
    let mut s = screen(&c);
    // A row down and shorter in the picture look (1460), as the
    // battle's side panel: its title's plate whole on the screen.
    let glyphs = crate::frames::tests::drawn(&s, &c);
    let rows = crate::screens::battle::layout::MAP_VIEW.h - 2;
    let framed = crate::glyph_buffer::Rect::new(glyph::PANEL.x, 1, 30, rows);
    assert_eq!(glyph::PANEL_FRAMED, framed);
    assert_framed(&glyphs, "ui/panel.png", glyph::PANEL_FRAMED);
    assert_framed(&paint_pictures(&c, &s), "ui/panel.png", glyph::PANEL_FRAMED);
    crate::frames::guard_tests::assert_apart(&glyphs, &[]);
    press(&mut s, &mut c, &[Action::WorldFind]);
    let view = s.view(&c);
    let list = view.list.as_ref().expect("a list");
    for buf in [crate::frames::tests::drawn(&s, &c), paint_pictures(&c, &s)] {
        assert_menus_framed(&buf);
        let title = buf.text_cells(&list.title);
        assert_plated(
            &buf,
            crate::glyph_buffer::Rect::new(glyph::LIST.0 + 2, glyph::LIST.1, title, 1),
        );
        crate::frames::guard_tests::assert_apart(&buf, &[]);
    }
}
