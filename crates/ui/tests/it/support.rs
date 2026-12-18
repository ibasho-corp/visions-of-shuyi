//! The drivers the integration tests share (ticket 1237).

use trpg_core::BattleState;
use trpg_ui::harness::Harness;
use trpg_ui::input::RIGHT_HANDED;
use trpg_ui::screens::battle::BattleScreen;

/// The title screen, with Nick's right-handed keys.
pub fn title() -> Harness {
    Harness::with_layout(RIGHT_HANDED)
}

/// Plays through the chapter title card and the scenes before or after
/// a battle, and takes the first element the lead is offered before a
/// battle with no Preparations (1441).
pub fn skip_scenes(h: &mut Harness) {
    for _ in 0..12 {
        // A chapter's title card first (0812): Confirm closes it; the
        // lead's element question: Confirm takes the first.
        if matches!(h.top_screen(), "chapter_card" | "element_question") {
            h.keys("f");
            continue;
        }
        if h.top_screen() != "dialogue" {
            return;
        }
        h.keys("d f");
    }
    panic!("the scenes never end: {:?}", h.screens());
}

/// The battle screen on the stack.
pub fn battle(h: &Harness) -> &BattleScreen {
    h.battle()
        .unwrap_or_else(|| panic!("no battle: {:?}", h.screens()))
}

/// The battle's state, cloned.
pub fn state(h: &Harness) -> BattleState {
    battle(h).state().clone()
}

/// Takes the first element the lead is offered (1441), if the question is
/// up: before a battle with no Preparations, when the lead has none of its
/// elements (Chapter 1's).
pub fn pick_element(h: &mut Harness) {
    if h.top_screen() == "element_question" {
        h.keys("f");
    }
}
