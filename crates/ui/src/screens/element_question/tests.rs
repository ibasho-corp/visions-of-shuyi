use insta::assert_snapshot;
use trpg_core::Element::{Fire, Oil, Water};

use super::*;
use crate::harness::Harness;
use crate::input::Action;
use crate::screen::tests::ctx;
use crate::screens::popped_with;

fn question() -> ElementQuestionScreen {
    ElementQuestionScreen::new(&ctx(), "Ellery", &[Fire, Water, Oil])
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
    assert_eq!(view.question, "Pick Ellery's element for this battle.");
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

/// No backing out: the battle needs the answer.
#[test]
fn it_has_no_cancel() {
    let s = question();
    let actions = Screen::actions(&s).unwrap_or_default();
    assert!(!actions.contains(&Action::Cancel), "{actions:?}");
}

#[test]
fn element_question_snapshot() {
    let h = Harness::with_screen(Box::new(question()));
    assert_snapshot!(h.snapshot());
}
