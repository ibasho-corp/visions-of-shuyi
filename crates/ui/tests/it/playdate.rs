//! The game as the Playdate's front end runs it (ticket 1033): its
//! 50 × 15 console, no keyboard, and only the D-pad, A (`East`) and B
//! (`West`) of a `PadKind::Playdate` pad. Screens keep their PC look until
//! their Playdate skins land (1037 on), so this mostly checks where the
//! buttons lead, not how it looks; and that the one-bit renderer draws those
//! frames as 1032's did, whole or only what changed (ticket 1055).

use crate::support::battle;
use insta::assert_snapshot;
use trpg_content::FontAtlasDef;
use trpg_content::font::ATLAS_1BIT_PATH;
use trpg_core::lead::DEFAULT_NAME;
use trpg_core::{Faction, Phase};
use trpg_ui::cinematic::Frame as Shot;
use trpg_ui::game::system_menu::SystemMenuEntry;
use trpg_ui::harness::Harness;
use trpg_ui::input::{
    Action, Button, ButtonChord, Device, PLAYDATE_KEY_ROWS, PadKind, RIGHT_HANDED,
};
use trpg_ui::onebit::{self, FRAME_BYTES, Frame};
use trpg_ui::platform::playdate_facts;
use trpg_ui::save::SUSPEND_KEY;
use trpg_ui::screens::battle::BattleScreen;
use trpg_ui::screens::battle::map_menu::MapEntry;
use trpg_ui::screens::battle::mode::Mode;
use trpg_ui::screens::battle::playdate::browsing;
use trpg_ui::screens::battle::rewind::RewindScreen;
use trpg_ui::screens::battle::view::{BattleView, DialogView, MenuPlace};
use trpg_ui::screens::key_bindings::view::SlotView;
use trpg_ui::screens::{
    FamiliarityScreen, KeyBindingsScreen, LeadSelectScreen, ModeSelectScreen, OptionsScreen,
};
use trpg_ui::widgets::help::key_name;
use trpg_ui::{
    ConsoleSizes, ConsoleSpec, Ctx, GlyphBuffer, KeyPrompt, Palette, RawInputEvent, ShuyiCtx,
    Storage, UiColor,
};

/// The context as `crates/playdate` sets it up (the tips and lessons
/// are turned on below), with the Playdate's own buttons (ticket 1034).
fn playdate(ctx: &mut Ctx) {
    ctx.console = ConsoleSpec::PLAYDATE;
    ctx.platform = playdate_facts().unwrap_or_else(|e| panic!("{e}"));
    ctx.device = Device::Pad(PadKind::Playdate);
    ctx.use_playdate_buttons();
    ctx.key_prompt = KeyPrompt::Waiting;
}

/// Skips every scene on screen: B, then A on "Skip scene?"; A takes the
/// lead's first element if asked (1441).
fn pad_through_scenes(h: &mut Harness) {
    for _ in 0..8 {
        // A chapter's title card first (0812): Confirm closes it.
        if matches!(h.top_screen(), "chapter_card" | "element_question") {
            h.pad("East");
            continue;
        }
        if h.top_screen() != "dialogue" {
            return;
        }
        h.pad("West East");
    }
    panic!("the scenes never end: {:?}", h.screens());
}

/// The ticket's walk-through: the title, New Game, the lead's name on the
/// letter grid, and into the first battle (the test chapter's, as every
/// test of this file but the last plays), with no layout ever
/// asked for.
#[test]
fn the_d_pad_a_and_b_play_from_the_title_into_the_first_battle() {
    let mut h = Harness::first_launch_and(playdate);
    h.use_pad(PadKind::Playdate).with_tips().with_lessons();
    assert_eq!(h.game().buffer().spec(), ConsoleSpec::PLAYDATE);
    // A ends the title's wait, then picks New Game, Classic and the
    // familiarity answer.
    h.pad("East East East East");
    assert_eq!(h.top_screen(), "lead_select");
    // The name: A on it opens the letter grid; B deletes a letter, A adds
    // the grid's first one (A), and A on Done (up, then left, from the
    // first letter) closes it.
    h.pad("DpadDown East West East DpadUp DpadLeft East");
    assert_eq!(h.top_screen(), "lead_select");
    // Then down to Start, and A.
    h.pad("DpadDown East");
    pad_through_scenes(&mut h);
    // The battle's banners (A, A: its objective's, turn 1's), then its
    // opening scene.
    h.pad("East East");
    pad_through_scenes(&mut h);
    assert_eq!(h.screens(), ["title", "game_flow", "battle"]);
    assert_eq!(h.game().ctx().layout(), None);
    assert_eq!(h.game().ctx().device, Device::Pad(PadKind::Playdate));
    let mut name = DEFAULT_NAME.to_owned();
    name.pop();
    name.push('A');
    assert_eq!(h.game().ctx().game.lead.name, name);
    // A closes the first guide; A on the empty tile above the lead opens
    // the map menu, whose seventh entry that can be chosen is Suspend
    // (after the shortcuts with no button, ticket 1035; Unit Info is
    // dimmed on an empty tile); A on it and A on "Suspend the battle?"
    // write the suspend save and go back to the title.
    h.wait(1.0);
    h.pad("East DpadUp East");
    for _ in 0..6 {
        h.pad("DpadDown");
    }
    h.pad("East East");
    assert_eq!(h.screens(), ["title"]);
    let saved = h.game().ctx().storage.read(SUSPEND_KEY);
    assert!(saved.is_ok_and(|s| s.is_some()), "no suspend save");
}

/// The context as `crates/playdate` sets it up, with its palette of inks.
fn playdate_with_inks(ctx: &mut Ctx) {
    playdate(ctx);
    let palette = trpg_content::palette::load()
        .and_then(|base| trpg_content::playdate_palette::load_playdate(&base))
        .ok()
        .and_then(|inks| Palette::new::<UiColor>(&inks).ok());
    let Some(palette) = palette else {
        panic!("the Playdate palette does not load");
    };
    ctx.palette = palette;
}

/// The context as `crates/playdate` sets it up, with its inks and its
/// screens' skins (ticket 1045).
pub(crate) fn playdate_skins(ctx: &mut Ctx) {
    playdate_with_inks(ctx);
    ctx.use_playdate_skins();
}

/// The top screen's view, of a screen of type `S`.
fn view_of<S: 'static, V>(h: &Harness, view: impl Fn(&S, &Ctx) -> V) -> V {
    let Some(screen) = h.screen::<S>() else {
        panic!("not on that screen: {:?}", h.screens());
    };
    view(screen, h.game().ctx())
}

/// Ticket 1045: New Game to the first scene on the Playdate's skins: the
/// mode, the familiarity, the lead (the name spelled on the letter grid),
/// each screen as the Playdate shows it, then the first chapter's opening
/// scene.
#[test]
fn new_game_to_the_first_scene_on_the_playdates_skins() {
    let mut h = Harness::first_launch_and(playdate_skins);
    h.use_pad(PadKind::Playdate);
    let mut one_bit = OneBit::new(&h);
    // A ends the title's wait, then picks New Game (on its release: the
    // game flow pushes its first screen on the next frame).
    h.pad("East East").wait(trpg_ui::harness::FRAME_DT);
    let Some(mode) = h.screen::<ModeSelectScreen>() else {
        panic!("no game mode screen: {:?}", h.screens());
    };
    let view = mode.view(h.game().ctx());
    assert_eq!(
        view.menu
            .focused()
            .map(|i| h.game().ctx().label(&i.label))
            .as_deref(),
        Some("Classic")
    );
    assert_snapshot!("playdate_mode_select", h.snapshot());
    one_bit.check(&h);
    h.pad("East");
    let Some(familiarity) = h.screen::<FamiliarityScreen>() else {
        panic!("no familiarity screen: {:?}", h.screens());
    };
    assert_eq!(familiarity.view(h.game().ctx()).menu.items.len(), 3);
    assert_snapshot!("playdate_familiarity", h.snapshot());
    one_bit.check(&h);
    h.pad("East");
    assert_eq!(h.top_screen(), "lead_select");
    assert_snapshot!("playdate_lead_select", h.snapshot());
    one_bit.check(&h);
    // A on the name opens the grid; B deletes a letter, A types the first.
    h.pad("DpadDown East West East");
    let Some(lead) = h.screen::<LeadSelectScreen>() else {
        panic!("no lead screen: {:?}", h.screens());
    };
    let view = lead.view(h.game().ctx());
    let mut name = DEFAULT_NAME.to_owned();
    name.pop();
    name.push('A');
    assert_eq!(view.grid.map(|g| g.spelled), Some(name.clone()));
    assert_snapshot!("playdate_letter_grid", h.snapshot());
    one_bit.check(&h);
    // Done (up, then left), down to Start, A: the opening scene.
    h.pad("DpadUp DpadLeft East DpadDown East");
    for _ in 0..40 {
        if h.top_screen() == "dialogue" {
            break;
        }
        h.wait(0.25);
    }
    assert_eq!(h.top_screen(), "dialogue");
    assert_eq!(h.game().ctx().game.lead.name, name);
}

/// Ticket 1045: Options from the title and from the system menu, as the
/// Playdate shows it (no layout, window, colour theme or map look); its
/// Key bindings has the controller side alone, a slot takes a button chord
/// (B + down) and Restore defaults puts the buttons back.
#[test]
fn options_and_a_chord_rebound_and_restored_on_the_playdate() {
    use trpg_ui::screens::options::Row;
    let mut h = Harness::first_launch_and(playdate_skins);
    h.use_pad(PadKind::Playdate);
    // The title's Options: third in its menu.
    h.pad("East DpadDown DpadDown East");
    assert_eq!(h.screens(), ["title", "options"]);
    let rows = |h: &Harness| -> Vec<&'static str> {
        let view = view_of(h, |s: &OptionsScreen, c| s.view(c));
        view.rows.iter().map(|r| r.key).collect()
    };
    let shown = rows(&h);
    for hidden in [Row::Layout, Row::Fullscreen, Row::Theme, Row::MapLook] {
        assert!(!shown.contains(&hidden.key()), "{hidden:?} shown");
    }
    assert!(shown.contains(&Row::KeyBindings.key()));
    assert_snapshot!("playdate_options", h.snapshot());
    // B leaves; the system menu's Options opens the same screen.
    h.pad("West");
    h.system_menu(SystemMenuEntry::Options);
    assert_eq!(h.screens(), ["title", "options"]);
    assert_eq!(rows(&h), shown);
    // Key bindings: up from the first row, past Restore defaults and Reset
    // tips.
    h.pad("DpadUp DpadUp DpadUp East");
    let kb = |h: &Harness| {
        view_of(h, |s: &KeyBindingsScreen, c| {
            (s.is_controller_only(), s.view(c))
        })
    };
    let (controller_only, view) = kb(&h);
    assert!(controller_only && view.switch.is_none());
    assert!(view.row(Action::RewindBack).is_some());
    assert_snapshot!("playdate_key_bindings", h.snapshot());
    one_bit_frame(&h);
    // Danger zone's first slot: Change, then B and down together.
    let rows_down = PLAYDATE_KEY_ROWS
        .iter()
        .position(|r| r.0 == Action::DangerZone);
    for _ in 0..rows_down.unwrap_or(0) {
        h.pad("DpadDown");
    }
    h.pad("East East");
    assert!(view_of(&h, |s: &KeyBindingsScreen, _| s.is_capturing()));
    // Hold B, press down, let go of down, then of B (B is Cancel when let
    // go: not here, after the capture).
    let frame = |h: &mut Harness, event: RawInputEvent| {
        h.frame(&[event], 1.0 / 30.0);
    };
    let pad = PadKind::Playdate;
    frame(&mut h, RawInputEvent::PadDown(Button::West, pad, 0));
    frame(&mut h, RawInputEvent::PadDown(Button::DpadDown, pad, 0));
    frame(&mut h, RawInputEvent::PadUp(Button::DpadDown, 0));
    frame(&mut h, RawInputEvent::PadUp(Button::West, 0));
    assert_eq!(h.top_screen(), "key_bindings");
    let (_, view) = kb(&h);
    let chord = |h: &Harness| h.game().ctx().pad_bindings().slots(Action::DangerZone)[0];
    let named = view.row(Action::DangerZone).map(|r| r.slots[0].clone());
    assert_eq!(named, Some(SlotView::Bound("B+↓".to_owned())));
    // B leaves Key bindings: saved.
    h.pad("West");
    assert_eq!(h.top_screen(), "options");
    assert_eq!(chord(&h), ButtonChord::pair(Button::West, Button::DpadDown));
    // Again, and Restore defaults (up from the first row): A, then A.
    h.pad("East DpadUp East East West");
    assert_eq!(h.top_screen(), "options");
    assert_eq!(chord(&h), None);
}

/// Checks the frame on screen draws as 1032's reference renderer does.
fn one_bit_frame(h: &Harness) {
    OneBit::new(h).check(h);
}

/// Draws each frame it is shown as the Playdate's front end does: whole
/// the first time, then only what changed since the last; and checks
/// each against 1032's reference renderer.
struct OneBit {
    atlas: FontAtlasDef,
    shown: Option<GlyphBuffer>,
    frame: Box<Frame>,
    checked: usize,
}

impl OneBit {
    fn new(h: &Harness) -> Self {
        Self {
            atlas: h.game().ctx().game.content.font.clone(),
            shown: None,
            frame: Box::new([0; FRAME_BYTES]),
            checked: 0,
        }
    }

    fn check(&mut self, h: &Harness) {
        let bits = trpg_content::bundle::lent_bytes(ATLAS_1BIT_PATH);
        let Some(font) = bits.and_then(|bits| onebit::Font::new(&self.atlas, bits).ok()) else {
            panic!("no one-bit font");
        };
        let map = onebit::playdate_map().unwrap_or_else(|e| panic!("{e}"));
        let buffer = h.game().buffer();
        match &self.shown {
            Some(old) => onebit::render_changed(old, buffer, &font, &(), &map, &mut self.frame),
            None => onebit::render(buffer, &font, &(), &map, &mut self.frame),
        }
        let mut whole = Box::new([0; FRAME_BYTES]);
        onebit::render(buffer, &font, &(), &map, &mut whole);
        let mut reference = Box::new([0; FRAME_BYTES]);
        onebit::reference::render(buffer, &font, &(), &map, &mut reference);
        let screen = h.top_screen();
        assert!(whole == reference, "{screen}: not as the reference drew it");
        assert!(self.frame == whole, "{screen}: what changed, drawn wrong");
        self.shown = Some(buffer.clone());
        self.checked += 1;
    }

    /// `check` after each of `frames` frames of `seconds`.
    fn frames(&mut self, h: &mut Harness, frames: usize, seconds: f32) {
        for _ in 0..frames {
            h.wait(seconds);
            self.check(h);
        }
    }
}

/// The title, the opening scene's lines typing out, and the first
/// battle with its cursor moving, on the Playdate's console and palette.
#[test]
fn the_one_bit_frames_are_the_references_whole_or_changed() {
    let mut h = Harness::first_launch_and(playdate_with_inks);
    h.use_pad(PadKind::Playdate).with_tips().with_lessons();
    let mut one_bit = OneBit::new(&h);
    one_bit.check(&h);
    // The title, then its menu.
    h.pad("East");
    one_bit.frames(&mut h, 3, 0.2);
    // New Game, Classic, the familiarity answer, then Start.
    h.pad("East East East");
    one_bit.check(&h);
    h.pad("DpadDown DpadDown East");
    one_bit.check(&h);
    // The chapter's title card (0812), then the opening scene, a line
    // typing out a frame at a time.
    let mut saw_dialogue = false;
    for _ in 0..140 {
        h.wait(1.0 / 30.0);
        one_bit.check(&h);
        saw_dialogue |= h.top_screen() == "dialogue";
    }
    assert!(saw_dialogue, "no scene: {:?}", h.screens());
    pad_through_scenes(&mut h);
    one_bit.check(&h);
    // The battle's banner, its scene, then the map.
    h.pad("East");
    one_bit.check(&h);
    pad_through_scenes(&mut h);
    one_bit.frames(&mut h, 3, 0.4);
    assert_eq!(h.screens(), ["title", "game_flow", "battle"]);
    // The guide closed, the cursor around the lead.
    for step in [
        "East",
        "DpadUp",
        "DpadRight",
        "DpadDown",
        "DpadDown",
        "DpadLeft",
    ] {
        h.pad(step);
        one_bit.frames(&mut h, 2, 1.0 / 30.0);
    }
    assert!(one_bit.checked > 60);
}

/// Ticket 1034: on the Playdate, A + B together ends the turn (its
/// question shows, as on the PC) and holding B while pressing right or
/// left picks the next or previous ready unit, in the first
/// battle; B alone still cancels.
#[test]
fn a_and_b_end_the_turn_and_hold_b_with_left_or_right_picks_a_unit() {
    let mut h = Harness::first_launch_and(playdate);
    h.use_pad(PadKind::Playdate);
    // A to New Game, Classic and the familiarity answer, the name as it
    // is, Start; past the scenes and the banners.
    h.pad("East East East East DpadDown DpadDown East");
    pad_through_scenes(&mut h);
    h.pad("East East");
    pad_through_scenes(&mut h);
    h.wait(1.0);
    assert_eq!(h.screens(), ["title", "game_flow", "battle"]);
    let battle = |h: &Harness| h.battle().map(|b| b.mode().clone());
    let idle = |h: &Harness| matches!(battle(h), Some(Mode::Idle { .. }));
    let on_a_ready_unit = |h: &Harness| {
        let unit = h.cursor_tile().and_then(|at| h.unit_at(at));
        unit.is_some_and(|u| u.faction == Faction::Player && !u.acted)
    };
    assert!(idle(&h) && on_a_ready_unit(&h));
    let start = h.cursor_tile();
    // Hold B, press right: the next ready unit, and B cancels nothing.
    h.pad("West+DpadRight");
    assert!(idle(&h) && on_a_ready_unit(&h));
    assert_ne!(h.cursor_tile(), start);
    // And left: back to the first.
    h.pad("West+DpadLeft");
    assert_eq!(h.cursor_tile(), start);
    assert!(idle(&h));
    // Help text names the chords through the keymap.
    let keys = h.game().ctx().help_keys();
    assert_eq!(key_name(keys, Action::EndTurn), "A+B");
    assert_eq!(key_name(keys, Action::NextUnit), "B+→");
    // A + B: the question, as on the PC.
    h.pad("East+West");
    assert!(matches!(battle(&h), Some(Mode::EndTurnPrompt { .. })));
    // B alone backs out of it; A + B again, then A, ends the turn.
    h.pad("West");
    assert!(idle(&h));
    assert_eq!(h.cursor_tile(), start, "B cancels, it doesn't move");
    h.pad("East+West East");
    let phase = h.battle().map(|b| b.state().phase());
    assert_ne!(phase, Some(Phase::Player));
}

/// The first battle on the Playdate, lessons off: New Game,
/// Classic, the familiarity answer, the name as it is, Start, past the
/// scenes and the banners, with the cursor on the lead.
fn first_battle() -> Harness {
    first_battle_and(|_| {})
}

/// [`first_battle`], with `setup` changing the context first.
fn first_battle_and(setup: impl FnOnce(&mut Ctx)) -> Harness {
    let mut h = Harness::first_launch_and(|ctx| {
        playdate(ctx);
        setup(ctx);
    });
    h.use_pad(PadKind::Playdate);
    h.pad("East East East East DpadDown DpadDown East");
    pad_through_scenes(&mut h);
    h.pad("East East");
    pad_through_scenes(&mut h);
    h.wait(1.0);
    assert_eq!(h.screens(), ["title", "game_flow", "battle"]);
    h
}

/// Ends the turn (A + B, then A on its question) and plays on to the
/// player's turn 2: the enemy's phase at the held speed, its banners and
/// scenes closed.
fn to_turn_two(h: &mut Harness) {
    h.pad("East+West East");
    for _ in 0..200 {
        pad_through_scenes(h);
        let b = battle(h);
        let state = b.state();
        if state.turn() == 2 && state.phase() == Phase::Player && b.banner().is_none() {
            h.wait(0.1);
            return;
        }
        if b.banner().is_some() {
            h.pad("East");
        } else {
            h.hold_pad("East", 0.5);
        }
    }
    panic!("turn 2 never came");
}

/// The battle's view, as its skin paints it.
fn battle_view(h: &Harness) -> BattleView {
    view_of(h, BattleScreen::view)
}

/// Ticket 1038: the first battle on the Playdate's skins, read
/// from the battle's view: the map fills the screen, the corner pop-ups
/// tell of what is under the cursor and give way to the menus, which open
/// beside their tile, and the turn ends through its question (its buttons
/// named in it) and the enemy's banner.
#[test]
fn the_playdates_battle_screen_browses_opens_its_menus_and_ends_the_turn() {
    let mut h = first_battle_and(playdate_skins);
    let lead = h.cursor_tile().unwrap_or_else(|| panic!("no cursor"));
    // The map over the whole screen, the lead and its tile in the pop-ups.
    let view = battle_view(&h);
    assert_eq!(view.scene.size, (24, 15));
    let panel = view.panel.clone().unwrap_or_else(|| panic!("no pop-ups"));
    assert_eq!(panel.unit.map(|u| u.faction), Some(Faction::Player));
    assert!(panel.terrain.is_some() && browsing(&view));
    assert_snapshot!("playdate_battle", h.snapshot());
    // An empty tile: its terrain alone.
    h.pad("DpadUp");
    let panel = battle_view(&h)
        .panel
        .unwrap_or_else(|| panic!("no pop-ups"));
    assert!(panel.unit.is_none() && panel.terrain.is_some());
    // B opens the map menu beside the cursor, over the pop-ups; B closes it.
    h.pad("West");
    let view = battle_view(&h);
    let place = view.menu.as_ref().map(|m| m.place);
    assert_eq!(place, h.cursor_tile().map(MenuPlace::Beside));
    assert!(!browsing(&view));
    h.pad("West");
    assert!(browsing(&battle_view(&h)));
    // The lead moved a tile right: its action menu beside where it stands.
    h.pad("DpadDown East DpadRight East").wait(1.0);
    assert!(matches!(battle(&h).mode(), Mode::ActionMenu { .. }));
    let place = battle_view(&h).menu.map(|m| m.place);
    let moved = trpg_core::Pos::new(lead.x + 1, lead.y);
    assert_eq!(place, Some(MenuPlace::Beside(moved)));
    // Backed out to the map, A + B asks, naming the Playdate's buttons.
    for _ in 0..3 {
        if matches!(battle(&h).mode(), Mode::Idle { .. }) {
            break;
        }
        h.pad("West");
    }
    assert!(matches!(battle(&h).mode(), Mode::Idle { .. }));
    h.pad("East+West");
    let Some(DialogView::Question(question)) = battle_view(&h).dialog else {
        panic!("no question: {:?}", battle(&h).mode());
    };
    assert_eq!(
        question.keys.map(|k| k.plain()).as_deref(),
        Some("A yes / B no")
    );
    // A: the enemy's phase, its banner over the map.
    h.pad("East");
    let banner = battle_view(&h).banner.map(|b| b.title);
    assert_eq!(banner.as_deref(), Some("ENEMY PHASE"));
}

/// The rewind screen's past actions (their points), newest first, and the
/// one highlighted.
fn rewind_points(h: &Harness) -> Option<(Vec<usize>, Option<usize>)> {
    let r = h.screen::<RewindScreen>()?;
    let points = r.entries().iter().map(|e| e.point).collect();
    Some((points, r.focused().map(|e| e.point)))
}

/// Ticket 1035: in the first battle, the crank wound back opens
/// the rewind and steps back one action per notch; wound forwards it
/// steps towards the present; B closes it; A asks "Use 1 of N charges?"
/// and A again rewinds, as on the PC.
#[test]
fn winding_the_crank_back_rewinds_one_action_per_notch() {
    let mut h = first_battle();
    // Wound forwards on the map: nothing.
    h.crank(30.0);
    assert!(h.screen::<RewindScreen>().is_none());
    assert!(matches!(battle(&h).mode(), Mode::Idle { .. }));
    to_turn_two(&mut h);
    let charges = battle(&h).history().charges_left();
    // Three notches back: open on the newest, then two further back.
    h.crank(-30.0);
    let Some((points, focus)) = rewind_points(&h) else {
        panic!("the crank did not open the rewind");
    };
    assert!(points.len() >= 3, "{points:?}");
    assert_eq!(focus, Some(points[0]));
    h.crank(-30.0).crank(-30.0);
    assert_eq!(rewind_points(&h), Some((points.clone(), Some(points[2]))));
    // One forward: the second newest.
    h.crank(30.0);
    assert_eq!(rewind_points(&h), Some((points.clone(), Some(points[1]))));
    // Half a notch is nothing yet; the other half is a notch.
    h.crank(-15.0);
    assert_eq!(rewind_points(&h), Some((points.clone(), Some(points[1]))));
    h.crank(-15.0);
    assert_eq!(rewind_points(&h), Some((points.clone(), Some(points[2]))));
    // A big wind: several notches in one frame, never past the oldest.
    h.crank(-3600.0);
    let oldest = points.last().copied();
    assert_eq!(rewind_points(&h), Some((points.clone(), oldest)));
    // B closes it, the battle as it was.
    h.pad("West");
    assert!(h.screen::<RewindScreen>().is_none());
    assert_eq!(battle(&h).history().len(), points.len());
    // Again: the newest. A asks, and the crank does nothing meanwhile.
    h.crank(-30.0).pad("East");
    let asking = |h: &Harness| {
        h.screen::<RewindScreen>()
            .is_some_and(RewindScreen::is_confirming)
    };
    assert!(asking(&h));
    h.crank(-30.0);
    assert_eq!(rewind_points(&h), Some((points.clone(), Some(points[0]))));
    // B backs out of the question; A, A rewinds for one charge (to the
    // enemy's phase, which plays on).
    h.pad("West");
    assert!(!asking(&h) && h.screen::<RewindScreen>().is_some());
    h.pad("East East");
    assert!(h.screen::<RewindScreen>().is_none());
    assert_eq!(battle(&h).history().charges_left(), charges - 1);
}

/// Ticket 1035: a notch is as far as the keymap file's `crank` says.
#[test]
fn a_notch_is_the_keymaps() {
    let mut h = first_battle_and(|ctx| ctx.game.content.keymap.crank.notch_degrees = 90);
    h.crank(-60.0);
    assert!(
        h.screen::<RewindScreen>().is_none(),
        "60 of 90 degrees: no notch yet"
    );
    h.crank(-30.0);
    assert!(h.screen::<RewindScreen>().is_some());
}

/// The map menu's entries, with whether each can be chosen.
fn map_menu_entries(h: &Harness) -> Vec<(MapEntry, bool)> {
    let Mode::MapMenu { menu } = battle(h).mode() else {
        panic!("no map menu: {:?}", battle(h).mode());
    };
    menu.items().iter().map(|i| (i.value, i.enabled)).collect()
}

/// The entries alone.
fn map_menu_shown(h: &Harness) -> Vec<MapEntry> {
    map_menu_entries(h).iter().map(|&(e, _)| e).collect()
}

/// Opens the map menu (B, with nothing to cancel) and chooses `entry`.
fn choose(h: &mut Harness, entry: MapEntry) {
    h.pad("West");
    let at = map_menu_shown(h).iter().position(|&e| e == entry);
    let Some(at) = at else {
        panic!("no {entry:?} in the map menu");
    };
    for _ in 0..at {
        h.pad("DpadDown");
    }
    h.pad("East");
}

/// Ticket 1035: with no keyboard, the map menu lists Danger Zone,
/// Auto-End and Unit Info after Objective while they have no button, and
/// each does what its key does; Unit Info is dimmed on an empty tile.
#[test]
fn the_playdates_map_menu_lists_the_shortcuts_with_no_button() {
    use MapEntry::{AutoEnd, DangerZone, UnitInfo};
    let mut h = first_battle();
    let lead = h.cursor_tile();
    h.pad("West");
    let shown = map_menu_shown(&h);
    assert_eq!(&shown[..2], &MapEntry::ALL[..2]);
    assert_eq!(&shown[2..5], &[DangerZone, AutoEnd, UnitInfo]);
    assert_eq!(&shown[5..], &MapEntry::ALL[2..]);
    assert!(map_menu_entries(&h).iter().all(|&(_, enabled)| enabled));
    h.pad("West");
    // Danger Zone: the menu closes and the zone shows; again, it hides.
    choose(&mut h, DangerZone);
    assert!(matches!(battle(&h).mode(), Mode::Idle { .. }));
    assert!(battle(&h).danger().is_some());
    choose(&mut h, DangerZone);
    assert!(battle(&h).danger().is_none());
    // Auto-End: on, then off.
    let auto_end = battle(&h).auto_end();
    choose(&mut h, AutoEnd);
    assert_eq!(battle(&h).auto_end(), !auto_end);
    choose(&mut h, AutoEnd);
    assert_eq!(battle(&h).auto_end(), auto_end);
    // Unit Info: the lead's.
    choose(&mut h, UnitInfo);
    let units = battle(&h).state().units();
    let lead_id = units.iter().find(|u| Some(u.pos) == lead).map(|u| u.id);
    assert!(lead_id.is_some());
    assert!(matches!(battle(&h).mode(), Mode::Info { unit, .. } if Some(*unit) == lead_id));
    h.pad("West");
    assert_eq!(h.cursor_tile(), lead);
    // On an empty tile (above the lead) it is dimmed.
    h.pad("DpadUp");
    assert!(h.cursor_tile().and_then(|at| h.unit_at(at)).is_none());
    h.pad("West");
    let unit_info = map_menu_entries(&h)
        .into_iter()
        .find(|&(e, _)| e == UnitInfo);
    assert_eq!(unit_info, Some((UnitInfo, false)));
    h.pad("West");
    // Danger Zone given a button by the player (A + down here): gone.
    let mut buttons = h.game().ctx().pad_bindings();
    let Some(chord) = ButtonChord::pair(Button::East, Button::DpadDown) else {
        panic!("not a chord");
    };
    assert!(buttons.bind(Action::DangerZone, 0, chord).is_ok());
    assert!(h.ctx_mut().set_pad_bindings(buttons).is_ok());
    h.pad("West");
    let shown = map_menu_shown(&h);
    assert!(!shown.contains(&DangerZone), "{shown:?}");
    assert!(shown.contains(&AutoEnd) && shown.contains(&UnitInfo));
}

/// Ticket 1035: the PC's map menu is unchanged, with the keyboard or a
/// controller.
#[test]
fn the_pcs_map_menu_has_no_shortcut_entries() {
    let mut h = Harness::with_layout(RIGHT_HANDED);
    h.keys("f f f Up f");
    for _ in 0..9 {
        if matches!(h.top_screen(), "chapter_card" | "element_question") {
            h.keys("f");
        } else if h.top_screen() == "dialogue" {
            h.keys("d f");
        } else if h.battle().is_some() {
            h.keys("f");
        }
    }
    h.wait(1.0);
    assert_eq!(h.screens(), ["title", "game_flow", "battle"]);
    assert!(matches!(battle(&h).mode(), Mode::Idle { .. }));
    h.keys("d");
    assert_eq!(map_menu_shown(&h), MapEntry::ALL);
    h.keys("d").pad("East");
    assert_eq!(h.game().ctx().device, Device::Pad(PadKind::Generic));
    assert_eq!(map_menu_shown(&h), MapEntry::ALL);
}

/// Ticket 1035: the system menu's Danger Zone, Dialogue Log and Options
/// each do what the same thing does in the game where it can, and
/// nothing elsewhere.
#[test]
fn the_system_menu_entries_work_where_they_can() {
    let mut h = Harness::first_launch_and(playdate);
    h.use_pad(PadKind::Playdate);
    // The title waiting for a button: nothing opens over it.
    h.system_menu(SystemMenuEntry::Options);
    assert_eq!(h.screens(), ["title"]);
    // Its menu: Options opens, B closes it.
    h.pad("East");
    h.system_menu(SystemMenuEntry::Options);
    assert_eq!(h.screens(), ["title", "options"]);
    h.pad("West");
    assert_eq!(h.screens(), ["title"]);
    // No danger zone or log there.
    h.system_menu(SystemMenuEntry::DangerZone)
        .system_menu(SystemMenuEntry::DialogueLog);
    assert_eq!(h.screens(), ["title"]);
    // Into the opening scene: the log opens once a line has shown.
    h.pad("East East East DpadDown DpadDown East");
    for _ in 0..40 {
        if h.top_screen() == "dialogue" {
            break;
        }
        h.wait(0.25);
    }
    assert_eq!(h.top_screen(), "dialogue");
    // The chapter's scene, over the game flow.
    let log_open = |h: &Harness| {
        let scene = h.screen::<trpg_ui::screens::DialogueScreen>();
        scene.is_some_and(trpg_ui::screens::DialogueScreen::is_log_open)
    };
    h.wait(3.0);
    h.system_menu(SystemMenuEntry::DialogueLog);
    assert!(log_open(&h));
    // Options does not open over a scene.
    h.system_menu(SystemMenuEntry::Options);
    assert_eq!(h.top_screen(), "dialogue");
    h.pad("West");
    assert!(!log_open(&h));
    pad_through_scenes(&mut h);
    h.pad("East East");
    pad_through_scenes(&mut h);
    h.wait(1.0);
    assert_eq!(h.screens(), ["title", "game_flow", "battle"]);
    // The battle map: the danger zone toggles; no log.
    h.system_menu(SystemMenuEntry::DangerZone);
    assert!(battle(&h).danger().is_some());
    h.system_menu(SystemMenuEntry::DangerZone);
    assert!(battle(&h).danger().is_none());
    h.system_menu(SystemMenuEntry::DialogueLog);
    assert_eq!(h.screens(), ["title", "game_flow", "battle"]);
    // Options over the map, and over the open map menu.
    h.system_menu(SystemMenuEntry::Options);
    assert_eq!(h.screens(), ["title", "game_flow", "battle", "options"]);
    h.pad("West");
    h.pad("West");
    assert!(matches!(battle(&h).mode(), Mode::MapMenu { .. }));
    h.system_menu(SystemMenuEntry::Options);
    assert_eq!(h.screens(), ["title", "game_flow", "battle", "options"]);
    h.pad("West");
    assert!(matches!(battle(&h).mode(), Mode::MapMenu { .. }));
    // A unit selected: Options waits for the map.
    h.pad("West East");
    assert!(matches!(battle(&h).mode(), Mode::Selected(_)));
    h.system_menu(SystemMenuEntry::Options);
    assert_eq!(h.screens(), ["title", "game_flow", "battle"]);
}

/// The debug Quick Battle on the Playdate's skins, past its objective's
/// banner and its phase banner, the cursor on the lord.
fn quick_battle_on_the_playdate() -> Harness {
    let mut h = Harness::first_launch_and(playdate_skins);
    h.use_pad(PadKind::Playdate);
    // A ends the title's wait; Quick Battle, then Preparations: left wraps
    // to `Fight!`; A closes the objective's banner, A the phase banner.
    h.pad("East DpadDown East").wait(trpg_ui::harness::FRAME_DT);
    assert_eq!(h.screens(), ["title", "game_flow", "preparations"]);
    h.pad("DpadLeft East").wait(trpg_ui::harness::FRAME_DT);
    assert_eq!(h.screens(), ["title", "game_flow", "battle"]);
    h.pad("East East");
    h
}

/// Ticket 1039: the forecast, the unit info screen, the EXP bar and the
/// rewind screen on the Playdate's skins, read from their views: the map menu has the turn and the charges; Unit info turns its
/// pages with left and right; the forecast goes on the side away from the
/// two units; the rewind screen's map is the Playdate's whole screen.
#[test]
fn the_playdates_forecast_info_exp_and_rewind_read_from_their_views() {
    use trpg_ui::screens::battle::layout::map_area;
    use trpg_ui::screens::battle::playdate::{forecast, info};
    let mut h = quick_battle_on_the_playdate();
    let lord = h.cursor_tile().unwrap_or_else(|| panic!("no cursor"));
    // The map menu: the turn and the rewind charges, for its frame.
    h.pad("West");
    let shown = battle_view(&h)
        .map_info
        .unwrap_or_else(|| panic!("no info"));
    assert_eq!(shown.turn, "Turn 1");
    assert!(shown.charges.contains("charges left"), "{}", shown.charges);
    h.pad("West");
    assert!(battle_view(&h).map_info.is_none());
    // Unit info on the lord: page 1; right and left turn the pages,
    // wrapping.
    choose(&mut h, MapEntry::UnitInfo);
    let page = |h: &Harness| battle_view(h).info.map(|i| i.page);
    assert_eq!(page(&h), Some(0));
    h.pad("DpadRight");
    assert_eq!(page(&h), Some(1));
    h.pad("DpadRight DpadRight DpadRight");
    assert_eq!(page(&h), Some(0));
    h.pad("DpadLeft");
    assert_eq!(page(&h), Some(info::PAGES - 1));
    // Down shows the next unit on the same page; B closes, and it opens
    // again on its first page.
    let first = battle_view(&h).info.map(|i| i.name);
    h.pad("DpadDown");
    assert_ne!(battle_view(&h).info.map(|i| i.name), first);
    assert_eq!(page(&h), Some(info::PAGES - 1));
    h.pad("West");
    assert!(battle_view(&h).info.is_none());
    h.pad("DpadUp");
    assert_eq!(h.cursor_tile(), Some(lord));
    choose(&mut h, MapEntry::UnitInfo);
    assert_eq!(page(&h), Some(0));
    h.pad("West");
    // The lord beside the brigand, then Attack: the forecast, on the half
    // of the screen away from the two (with one on either half, away
    // from the brigand).
    h.pad("East DpadRight DpadRight DpadRight DpadUp East")
        .wait(0.5)
        .pad("East");
    let view = battle_view(&h);
    let Some(f) = &view.forecast else {
        panic!("no forecast: {:?}", battle(&h).mode());
    };
    let ctx = h.game().ctx();
    let area = map_area(ctx);
    let at = forecast::rect(ctx, &view.scene, f, area);
    let [attacker, target] = f.tiles.map(|pos| {
        let tile = ctx.game.map_skin.tile_cells(&view.scene, area, pos);
        tile.unwrap_or_else(|| panic!("{pos:?} off screen"))
    });
    let under = |t: trpg_ui::Rect| t.x < at.x + at.w && at.x < t.x + t.w;
    let left = |t: trpg_ui::Rect| t.x < area.w / 2;
    eprintln!(
        "DEBUG at {at:?} attacker {attacker:?} target {target:?} tiles {:?}",
        f.tiles
    );
    assert!(!under(target), "the target under {at:?}");
    let split = left(attacker) != left(target);
    assert!(!under(attacker) || split, "the attacker under {at:?}");
    // A: the fight (B skips it), then the lord's EXP bar.
    h.pad("East").wait(0.5);
    assert!(
        matches!(battle(&h).mode(), Mode::Combat(_)),
        "{:?}",
        battle(&h).mode()
    );
    h.pad("West").wait(1.0);
    let progress = battle_view(&h).progress;
    assert!(
        matches!(
            progress,
            Some(trpg_ui::screens::battle::view::ProgressView::Exp(_))
        ),
        "{progress:?}"
    );
    h.pad("East").wait(1.0);
    // The crank wound back: the rewind screen, its map the whole screen,
    // its newest entry the fight; A asks, B backs out, B closes.
    h.crank(-30.0);
    let rewind = view_of(&h, RewindScreen::view);
    assert_eq!(rewind.scene.size, (24, 15));
    assert!(!rewind.list.entries.is_empty() && rewind.list.prompt.is_none());
    h.pad("East");
    let rewind = view_of(&h, RewindScreen::view);
    assert!(rewind.list.prompt.is_some());
    assert_eq!(rewind.help.plain(), "A rewind · B back");
    h.pad("West West");
    assert!(h.screen::<RewindScreen>().is_none());
}

/// Ticket 1041: a fight on the Playdate's skins plays its combat picture
/// to the end, read from the stage's view: the lord on the left, its
/// strike's result over the brigand, the brigand's HP drained, then the
/// lord's EXP bar. The screen shows it with the Playdate's paint: the
/// plates along its bottom rows.
#[test]
fn a_fight_plays_its_combat_picture_to_the_end_on_the_playdate() {
    use trpg_ui::screens::battle::view::ProgressView;
    let mut h = quick_battle_on_the_playdate();
    // The lord beside the brigand, Attack, the forecast, then A: the fight.
    h.pad("East DpadRight DpadRight DpadRight DpadUp East")
        .wait(0.5)
        .pad("East");
    assert!(battle_view(&h).forecast.is_some(), "no forecast");
    h.pad("East");
    let (mut frames, mut results, mut lowest) = (0, Vec::new(), None);
    while let Some(stage) = battle_view(&h).stage {
        let [left, right] = [stage.left, 1 - stage.left].map(|i| &stage.fighters[i]);
        assert_eq!(
            (left.faction, right.faction),
            (Faction::Player, Faction::Enemy)
        );
        if let Some((on, text)) = stage.result
            && results.last() != Some(&(on, text.clone()))
        {
            results.push((on, text));
        }
        lowest = Some(right.hp.min(lowest.unwrap_or(right.hp)));
        if frames == 0 {
            let buf = h.game().buffer();
            let corner = buf.get(0, 12).map(|c| c.glyph);
            assert!(matches!(corner, Some('┌' | '╔')), "{corner:?}");
        }
        frames += 1;
        assert!(frames < 600, "the fight never ends");
        h.wait(trpg_ui::harness::FRAME_DT);
    }
    assert!(frames > 30, "the fight was over in {frames} frames");
    // The lord's strike first, over the brigand (the attacker is first).
    let Some((on, first)) = results.first() else {
        panic!("no result shown");
    };
    assert_eq!(*on, 1);
    assert!(first.starts_with("HIT") || first.starts_with("MISS") || first.starts_with("CRIT"));
    if first.starts_with("HIT") {
        assert!(lowest < Some(20), "the brigand's HP never drained");
    }
    let progress = battle_view(&h).progress;
    assert!(
        matches!(progress, Some(ProgressView::Exp(_))),
        "{progress:?}"
    );
}

/// The title's view on the Playdate.
fn title_view(h: &Harness) -> trpg_ui::screens::title::TitleView {
    view_of(h, trpg_ui::screens::TitleScreen::view)
}

/// What the title's cinematic shows now on the Playdate's screen, and the
/// time it is at, in seconds; `None` while it isn't showing alone.
fn cinematic_frame(h: &Harness) -> Option<(Shot, f32)> {
    let shot = title_view(h).cinematic.filter(|s| s.brightness == 255)?;
    #[allow(clippy::cast_precision_loss)] // far below 2^24 ms
    let t = shot.t_ms as f32 / 1000.0;
    let screen = trpg_ui::glyph_buffer::Rect::new(0, 0, 50, 15);
    Some((shot.player.frame(h.game().ctx(), t, screen), t))
}

/// Waits, a quarter second at a time, until `seen` says so (at most
/// `seconds`).
fn wait_for(h: &mut Harness, seconds: f32, mut seen: impl FnMut(&Harness) -> bool) {
    let mut waited = 0.0;
    while !seen(h) {
        assert!(
            waited < seconds,
            "not seen in {seconds} s: {:?}",
            h.screens()
        );
        h.wait(0.25);
        waited += 0.25;
    }
}

/// The test files' `test_title` as the title's cinematic
/// ([`with_test_title`](crate::title_cinematic::with_test_title)), with a
/// shot of every kind: the test chapter's opening lines from 15 s, the
/// lead's and the test knight's faces from 30.75 s, its own pan again from
/// 48 s, then its fight at 69.95 s and its logo.
fn with_every_kind_of_shot(ctx: &mut Ctx) {
    use trpg_content::cinematic::{Shot as Kind, ShotDef};
    use trpg_content::dialogue::Side;
    use trpg_core::{CharacterId, LEAD_ID};
    use trpg_ui::screens::title::TITLE_CINEMATIC;
    crate::title_cinematic::with_test_title(ctx);
    let title = ctx.game.content.cinematics.get_mut(TITLE_CINEMATIC);
    let title = title.unwrap_or_else(|| panic!("no title cinematic"));
    let pan = title.shots[0].shot.clone();
    let talk = Kind::Talk {
        scene: "test_intro".into(),
        first: 0,
        count: 2,
    };
    let faces = Kind::Characters {
        who: vec![
            CharacterId(LEAD_ID.into()),
            CharacterId("test_knight".into()),
        ],
        expression: "neutral".into(),
        from: Side::Right,
    };
    let shots = [(15_000, talk), (30_750, faces), (48_000, pan)];
    let shots = shots.map(|(at_ms, shot)| ShotDef::new(at_ms, shot));
    title.shots.splice(1..1, shots);
}

/// Ticket 1044: on the Playdate's skins, with no music, left alone the
/// title's cinematic plays: its map shots at half the file's zoom (3×
/// becomes 2×), its fights on the combat picture, then the logo with the
/// menu, which works. Read from the title's view; a few frames are drawn
/// one-bit as the front end draws them. On the test cinematic, with a shot
/// of every kind ([`with_every_kind_of_shot`]).
#[test]
fn the_title_cinematic_plays_to_its_menu_on_the_playdate() {
    let mut h = Harness::first_launch_and(|ctx| {
        playdate_skins(ctx);
        with_every_kind_of_shot(ctx);
    });
    h.use_pad(PadKind::Playdate);
    h.without_music();
    let mut one_bit = OneBit::new(&h);
    assert_eq!(title_view(&h).prompt.as_deref(), Some("Press any button"));
    one_bit.check(&h);
    h.pad("East");
    assert!(title_view(&h).menu.is_some());
    one_bit.check(&h);
    // The opening lines (from 15 s) in the dialogue's Playdate look
    // (ticket 1043): the text box across the bottom of the screen.
    wait_for(
        &mut h,
        60.0,
        |h| matches!(cinematic_frame(h), Some((Shot::Talk { shown, .. }, _)) if shown > 10),
    );
    let rows = screen_rows(&h);
    assert!(
        rows[14].starts_with('╚') && rows[14].ends_with('╝'),
        "{rows:#?}"
    );
    assert!(rows[11].chars().any(char::is_alphabetic), "{rows:#?}");
    one_bit.check(&h);
    // The characters (from 30.75 s): in the Playdate's dialogue frames, 18
    // cells wide, half as far apart as on the PC; a face (the lead's, in a
    // build without the bought art) at 2×.
    wait_for(
        &mut h,
        30.0,
        |h| matches!(cinematic_frame(h), Some((Shot::Characters { .. }, t)) if t > 38.0),
    );
    let Some((Shot::Characters { step, .. }, _)) = cinematic_frame(&h) else {
        panic!("no faces: {:?}", cinematic_frame(&h));
    };
    assert_eq!(step.abs(), 25);
    let rows = screen_rows(&h);
    let frame = format!("╔{}╗", "═".repeat(16));
    assert!(rows.iter().any(|r| r.contains(&frame)), "{rows:#?}");
    let sprites = h.game().buffer().sprites();
    assert!(sprites.iter().all(|s| s.dest.h == 128), "{sprites:?}");
    one_bit.check(&h);
    // The pan again (from 48 s).
    wait_for(&mut h, 40.0, |h| {
        cinematic_frame(h).is_some_and(|(_, t)| t > 60.0)
    });
    let Some((Shot::MapPan { zoom, .. }, _)) = cinematic_frame(&h) else {
        panic!("no map shot: {:?}", cinematic_frame(&h));
    };
    assert_eq!(zoom, 2);
    one_bit.check(&h);
    // The lead attacks the brigand (from 69.95 s): the combat picture.
    wait_for(&mut h, 15.0, |h| {
        matches!(cinematic_frame(h), Some((Shot::Combat { .. }, _)))
    });
    let shot = title_view(&h)
        .cinematic
        .unwrap_or_else(|| panic!("no shot"));
    #[allow(clippy::cast_precision_loss)]
    let t = shot.t_ms as f32 / 1000.0;
    assert!(shot.player.stage(h.game().ctx(), t).is_some());
    one_bit.frames(&mut h, 3, 0.5);
    // The logo (from 115.8 s), with the menu back.
    wait_for(&mut h, 60.0, |h| title_view(h).cinematic.is_none());
    let view = title_view(&h);
    let menu = view.menu.unwrap_or_else(|| panic!("no menu"));
    let focused = menu.focused().map(|i| h.game().ctx().label(&i.label));
    assert_eq!(focused.as_deref(), Some("New Game"));
    one_bit.check(&h);
    // Its New Game works.
    wait_for(&mut h, 1.0, |h| title_view(h).menu_opacity == 255);
    h.pad("East").wait(trpg_ui::harness::FRAME_DT);
    assert!(
        h.screen::<ModeSelectScreen>().is_some(),
        "{:?}",
        h.screens()
    );
}

/// The Playdate's screen, a row of glyphs a line.
fn screen_rows(h: &Harness) -> Vec<String> {
    let buffer = h.game().buffer();
    (0..i32::from(buffer.height()))
        .map(|y| {
            (0..i32::from(buffer.width()))
                .map(|x| buffer.get(x, y).map_or(' ', |c| c.glyph))
                .collect()
        })
        .collect()
}

/// Ticket 1043: Chapter 1's scenes before its first battle, on the
/// Playdate's skins, played to their end with A: every page fits the
/// Playdate's text box (47 letters a line), the faces are at 2×, and the
/// log opens from the system menu and closes with B. Frames are drawn
/// one-bit as the front end draws them.
#[test]
fn chapter_ones_scenes_play_to_their_end_on_the_playdates_skins() {
    if trpg_content::bundle::skip_without_the_game() {
        return;
    }
    let mut h = Harness::first_launch_and(playdate_skins).with_shipped_story();
    h.use_pad(PadKind::Playdate);
    let mut one_bit = OneBit::new(&h);
    h.pad("East East East East DpadDown DpadDown East");
    wait_for(&mut h, 10.0, |h| h.top_screen() == "dialogue");
    let dialogue = |h: &Harness| view_of(h, trpg_ui::screens::DialogueScreen::view);
    let (mut presses, mut logged) = (0, false);
    while h.top_screen() == "dialogue" {
        assert!(presses < 600, "the scenes never end");
        let view = dialogue(&h);
        for line in &view.text.lines {
            assert!(line.chars().count() <= 47, "{line:?}");
        }
        if !logged && view.opening.is_none() && view.speaker.is_some() {
            let sprites = h.game().buffer().sprites();
            assert!(sprites.iter().any(|s| s.dest.h == 128), "{sprites:?}");
            one_bit.check(&h);
            h.system_menu(SystemMenuEntry::DialogueLog);
            let log = dialogue(&h).log.unwrap_or_else(|| panic!("no log"));
            assert_ne!(log.rows.len(), 0);
            assert!(screen_rows(&h)[0].contains(&log.title));
            one_bit.check(&h);
            h.pad("West");
            assert!(dialogue(&h).log.is_none());
            logged = true;
        }
        h.pad("East");
        presses += 1;
    }
    assert!(logged, "no line was spoken");
    // The lead's element (1441), in the one-bit palette too: A takes the
    // first.
    assert_eq!(h.top_screen(), "element_question");
    one_bit.check(&h);
    h.pad("East");
    assert!(h.screens().contains(&"battle"), "{:?}", h.screens());
}

/// Ticket 0487: in Preparations' Loadouts, B + right steps to the next
/// unit and B + left back, keeping a unit's slots; the chord's B doesn't
/// back out. The help line names the chords and fits the Playdate's width.
#[test]
fn b_with_left_or_right_steps_the_unit_in_the_loadouts() {
    use trpg_ui::screens::PreparationsScreen;
    use trpg_ui::screens::preparations::{Focus, PrepBody};
    let mut h = Harness::first_launch_and(playdate_skins);
    h.use_pad(PadKind::Playdate);
    h.pad("East DpadDown East").wait(trpg_ui::harness::FRAME_DT);
    assert_eq!(h.screens(), ["title", "game_flow", "preparations"]);
    // Loadouts, the lord's slots.
    h.pad("East East");
    let shown = |h: &Harness| {
        view_of(h, |s: &PreparationsScreen, c: &Ctx| {
            let v = s.view(c);
            let unit = match &v.body {
                PrepBody::Loadouts(l) => l.gear.as_ref().map(|g| g.slots.title.clone()),
                _ => None,
            };
            (s.focus(), unit.unwrap_or_default(), v.help.plain())
        })
    };
    let (focus, unit, help) = shown(&h);
    assert_eq!(focus, Focus::Slots);
    assert!(unit.starts_with("Test Lord"), "{unit}");
    assert!(help.contains("B+← B+→ unit"), "{help}");
    assert!(help.chars().count() <= 50, "{help}");
    h.pad("West+DpadRight");
    let (focus, unit, _) = shown(&h);
    assert_eq!(focus, Focus::Slots, "B in the chord doesn't back out");
    assert!(unit.starts_with("Test Knight"), "{unit}");
    h.pad("West+DpadLeft");
    let (focus, unit, _) = shown(&h);
    assert_eq!(focus, Focus::Slots);
    assert!(unit.starts_with("Test Lord"), "{unit}");
    // B alone still backs out.
    h.pad("West");
    assert_eq!(shown(&h).0, Focus::Units);
}
