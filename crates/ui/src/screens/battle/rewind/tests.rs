use trpg_core::Pos;

use super::*;
use crate::screen::tests::ctx;
use crate::screens::battle::testing::{battle_packed, quick_units, skirmish};

fn screen(lines: usize, focus: usize) -> RewindScreen {
    let before = skirmish(&ctx(), 20);
    let entries = (0..lines)
        .map(|i| Entry {
            line: format!("e{i}"),
            point: lines - 1 - i,
            before: before.clone(),
        })
        .collect();
    RewindScreen {
        cursor: ListCursor::new(lines).at(focus),
        entries,
        asking: None,
        charges_left: 3,
        charges: 3,
        frame: MapFrame {
            camera: Camera::default(),
            view: (10, 8),
            cursor: Pos::new(0, 0),
            look: MapLook::default(),
        },
        now: before,
        lesson: None,
    }
}

#[test]
fn the_view_lists_the_entries_and_asks_before_a_rewind() {
    let mut r = screen(3, 0);
    let v = r.list_view(Words::ENGLISH);
    assert_eq!(v.title, "Rewind");
    assert_eq!(
        (v.charges.as_str(), v.spent),
        ("3 of 3 charges left", false)
    );
    assert_eq!(
        (v.entries.as_slice(), v.focus),
        (["e0", "e1", "e2"].map(String::from).as_slice(), 0)
    );
    assert_eq!((v.nothing, v.prompt), (None, None));
    r.step(Action::CursorDown);
    r.step(Action::Confirm);
    let v = r.list_view(Words::ENGLISH);
    assert_eq!(v.focus, 1);
    assert_eq!(v.prompt.as_deref(), Some("Use 1 of 3 charges?"));
    // One charge left; then none.
    r.charges_left = 1;
    let v = r.list_view(Words::ENGLISH);
    assert_eq!(v.prompt.as_deref(), Some("Use 1 of 1 charge?"));
    r.charges_left = 0;
    let v = r.list_view(Words::ENGLISH);
    assert_eq!((v.charges.as_str(), v.spent), ("No charges left", true));
    // Nothing to go back to.
    let empty = screen(0, 0).list_view(Words::ENGLISH);
    assert_eq!(empty.nothing.as_deref(), Some("Nothing to rewind yet"));
    assert_eq!(empty.entries, [] as [std::string::String; 0]);
}

#[test]
fn the_prompt_freezes_the_choice() {
    let mut r = screen(3, 0);
    assert_eq!(r.step(Action::CursorDown), RewindEffect::None);
    assert_eq!(r.step(Action::Confirm), RewindEffect::None);
    assert!(r.is_confirming());
    // Up and down do nothing while it's up.
    r.step(Action::CursorDown);
    assert_eq!(r.focused().map(|e| e.point), Some(1));
    r.step(Action::CursorUp);
    assert_eq!(r.focused().map(|e| e.point), Some(1));
    assert_eq!(r.step(Action::Confirm), RewindEffect::Rewind(1));
}

/// Ticket 1185: the question is a yes/no `Ask`: Cancel says no and goes
/// back to the list, Confirm then asks again and says yes.
#[test]
fn the_question_answers_no_to_cancel_and_yes_to_confirm() {
    let mut r = screen(3, 0);
    r.step(Action::Confirm);
    assert!(r.is_confirming());
    assert_eq!(r.step(Action::Cancel), RewindEffect::None);
    assert!(!r.is_confirming(), "no: back to the list");
    r.step(Action::CursorDown);
    assert_eq!(r.focused().map(|e| e.point), Some(1));
    r.step(Action::Confirm);
    assert_eq!(r.step(Action::Confirm), RewindEffect::Rewind(1));
}

/// Ticket 1035: the crank's notches move the highlight as down and up
/// do, never past either end and never while the prompt is up, and close
/// nothing.
#[test]
fn crank_notches_step_back_and_towards_the_present() {
    let mut r = screen(3, 0);
    let focus = |r: &RewindScreen| r.focused().map(|e| e.point);
    for _ in 0..4 {
        assert_eq!(r.step(Action::RewindBack), RewindEffect::None);
    }
    assert_eq!(focus(&r), Some(0), "the oldest, not past it");
    r.step(Action::RewindForward);
    assert_eq!(focus(&r), Some(1));
    for _ in 0..3 {
        assert_eq!(r.step(Action::RewindForward), RewindEffect::None);
    }
    assert_eq!(focus(&r), Some(2), "the newest, and still open");
    r.step(Action::RewindBack);
    r.step(Action::Confirm);
    r.step(Action::RewindBack);
    r.step(Action::RewindForward);
    assert_eq!(focus(&r), Some(1));
    assert_eq!(r.step(Action::Confirm), RewindEffect::Rewind(1));
}

#[test]
fn getting_off_and_back_on_are_named() {
    let before = skirmish(&ctx(), 20);
    let set = |on_foot| Replayed {
        before: before.clone(),
        command: Command::SetMount {
            unit: UnitId(1),
            on_foot,
        },
        events: vec![],
    };
    assert_eq!(
        describe(&set(true), Words::ENGLISH),
        "Turn 1 · Test Lord got off the horse"
    );
    assert_eq!(
        describe(&set(false), Words::ENGLISH),
        "Turn 1 · Test Lord got back on the horse"
    );
}

/// 1441: the lead's pick is named with its element.
#[test]
fn picking_an_element_is_named() {
    let picked = Replayed {
        before: skirmish(&ctx(), 20),
        command: Command::PickElement {
            unit: UnitId(1),
            element: trpg_core::Element::Oil,
        },
        events: vec![],
    };
    assert_eq!(
        describe(&picked, Words::ENGLISH),
        "Turn 1 · Test Lord took Oil as an element"
    );
}

#[test]
fn using_an_item_names_the_target_unless_it_is_the_user() {
    let before = skirmish(&ctx(), 20);
    let used = |target| Replayed {
        before: before.clone(),
        command: Command::act(
            UnitId(1),
            Pos::new(6, 2),
            UnitAction::UseItem {
                pack_index: 0,
                target: UnitId(target),
            },
        ),
        events: vec![],
    };
    assert_eq!(
        describe(&used(1), Words::ENGLISH),
        "Turn 1 · Test Lord used an item"
    );
    assert_eq!(
        describe(&used(2), Words::ENGLISH),
        "Turn 1 · Test Lord used an item on Test Knight"
    );
}

#[test]
fn an_item_is_named_from_the_pack_or_the_green_units_own() {
    let c = ctx();
    let (map, mut units) = quick_units(&c);
    units[1].faction = trpg_core::Faction::Ally;
    units[1].carried = vec![trpg_core::ItemId::new("elixir")];
    let pack = trpg_core::BattlePack::bring(vec![trpg_core::ItemId::new("potion")], 6).unwrap();
    let rout = trpg_core::Objective::Rout { turn_limit: None };
    let before = battle_packed(&c, map, units, rout, 0, pack);
    let used = |unit, action| Replayed {
        before: before.clone(),
        command: Command::act(UnitId(unit), Pos::new(0, 0), action),
        events: vec![],
    };
    let from_pack = UnitAction::UseItem {
        pack_index: 0,
        target: UnitId(1),
    };
    assert_eq!(
        describe(&used(1, from_pack), Words::ENGLISH),
        "Turn 1 · Test Lord used Potion"
    );
    let own = UnitAction::UseOwnItem {
        index: 0,
        target: UnitId(2),
    };
    assert_eq!(
        describe(&used(2, own), Words::ENGLISH),
        "Turn 1 · Test Knight used Elixir"
    );
}

#[test]
fn an_art_used_as_an_action_is_named() {
    let before = skirmish(&ctx(), 20);
    let used = |art: &str| Replayed {
        before: before.clone(),
        command: Command::act(
            UnitId(3),
            Pos::new(8, 4),
            UnitAction::UseArt {
                art: trpg_core::ArtId::new(art),
                slot: 0,
            },
        ),
        events: vec![],
    };
    assert_eq!(
        describe(&used("overwatch"), Words::ENGLISH),
        "Turn 1 · Test Archer used Overwatch"
    );
    assert_eq!(
        describe(&used("no_such_art"), Words::ENGLISH),
        "Turn 1 · Test Archer used a skill"
    );
}

#[test]
fn phase_names() {
    let ended = |phase| Words::ENGLISH.text(phase_ended(phase));
    assert_eq!(ended(Phase::Player), "Player phase ended");
    assert_eq!(ended(Phase::Enemy), "Enemy phase ended");
    assert_eq!(ended(Phase::Other), "Ally phase ended");
}

#[test]
fn rewind_declares_its_actions() {
    let screen = screen(1, 0);
    crate::screens::actions::assert_declares(&screen, crate::screens::actions::REWIND);
}

/// Ticket 1282: the charges line is one plural message, its English as
/// before for 0, 1, 2 and 5 charges.
#[test]
fn the_charges_message_reads_as_before_for_each_count() {
    let line = |charges: u8| charges_text(Words::ENGLISH, charges.min(1), charges);
    assert_eq!(line(0), "No charges left");
    assert_eq!(line(1), "1 of 1 charge left");
    assert_eq!(line(2), "1 of 2 charges left");
    assert_eq!(line(5), "1 of 5 charges left");
}

/// Ticket 1282: the rewind question is one plural message, its English as
/// before for 0, 1, 2 and 5 charges left.
#[test]
fn the_use_message_reads_as_before_for_each_count() {
    let ask = |left: u8| Words::ENGLISH.text_with("battle.rewind.use", &[("left", &left)]);
    assert_eq!(ask(0), "Use 1 of 0 charges?");
    assert_eq!(ask(1), "Use 1 of 1 charge?");
    assert_eq!(ask(2), "Use 1 of 2 charges?");
    assert_eq!(ask(5), "Use 1 of 5 charges?");
}

/// Ticket 1282: a combat's hits are one plural message, its English as
/// before for 0, 1, 2 and 5 hits.
#[test]
fn the_hits_message_reads_as_before_for_each_count() {
    let hits = |n: usize| {
        let counts = [("n", &n as &dyn ToArg), ("dmg", &7)];
        Words::ENGLISH.text_with("battle.rewind.hits", &counts)
    };
    assert_eq!(hits(0), "missed");
    assert_eq!(hits(1), "hit, 7 dmg");
    assert_eq!(hits(2), "2 hits, 7 dmg");
    assert_eq!(hits(5), "5 hits, 7 dmg");
}
