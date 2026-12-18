use insta::assert_snapshot;
use trpg_core::Element::{Fire, Oil, Water};

use super::*;
use crate::harness::Harness;
use crate::input::Action;
use crate::screen::tests::ctx;
use crate::screens::popped_with;

fn question() -> ElementQuestionScreen {
    ElementQuestionScreen::new(&ctx(), &[Fire, Water, Oil])
}

fn update(s: &mut ElementQuestionScreen, actions: &[Action]) -> Transition {
    let input = FrameInput::new(actions.to_vec(), 0.0, vec![]);
    s.update(&mut ctx(), &input)
}

/// The battle's elements in order, the first focused; Confirm pops with
/// the one picked.
#[test]
fn it_pops_with_the_element_picked() {
    let c = ctx();
    let s = question();
    let view = s.view(&c);
    assert_eq!(view.question, "Choose your element for this battle.");
    let labels: Vec<_> = view
        .menu
        .items
        .iter()
        .map(|i| crate::widgets::menu::text_of(&i.label))
        .collect();
    assert_eq!(labels, ["Fire", "Water", "Oil"]);
    let mut s = question();
    assert_eq!(popped_with(update(&mut s, &[Action::Confirm])), Some(Fire));
    let mut s = question();
    let picked = update(&mut s, &[Action::CursorDown, Action::Confirm]);
    assert_eq!(popped_with(picked), Some(Water));
}

/// No backing out: the battle needs the answer. The game flow finds it
/// by its type.
#[test]
fn it_has_no_cancel_and_can_be_found_by_its_type() {
    let s = question();
    let actions = Screen::actions(&s);
    let up_down_confirm = vec![Action::CursorUp, Action::CursorDown, Action::Confirm];
    assert_eq!(actions, Some(up_down_confirm));
    assert_eq!(s.name(), "element_question");
    let any = Screen::as_any(&s).expect("opts into as_any");
    assert!(any.downcast_ref::<ElementQuestionScreen>().is_some());
}

#[test]
fn element_question_snapshot() {
    let h = Harness::with_screen(Box::new(question()));
    assert_snapshot!(h.snapshot());
}
