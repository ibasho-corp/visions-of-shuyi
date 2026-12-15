//! Scripted tests of the dialogue log (ticket 0729,
//! `docs/design/look-and-feel.md`, *Dialogue log*) over the test scene,
//! `test` (`assets-test/dialogue/test.dlg`, ADR-0118): what it lists,
//! jumping back and forward, a reply asked again, and its key.

use insta::assert_snapshot;
use trpg_core::LeadGender;
use trpg_ui::Ctx;
use trpg_ui::ShuyiCtx;
use trpg_ui::harness::Harness;
use trpg_ui::input::{Action, Chord, Layout};
use trpg_ui::input::{LEFT_HANDED, RIGHT_HANDED};
use trpg_ui::screens::DialogueScreen;
use trpg_ui::screens::dialogue::log::{LogView, RowKind};

/// The test scene from its first box, as `--scene` opens it, in `layout`.
/// Its boxes: a narration, the knight, the lord (happy), the knight, a
/// narration, the archer (surprised), the lord (sad), then the archer's
/// line the three replies answer.
fn intro_in(layout: Layout) -> Harness {
    let mut ctx = Ctx::embedded()
        .unwrap_or_else(|e| panic!("{e}"))
        .with_layout(layout);
    // The text box's keys as their words (ticket 0254).
    ctx.game.key_caps = false;
    let game = trpg_ui::game::start_on_scene(ctx, "test", LeadGender::Male)
        .unwrap_or_else(|e| panic!("{e}"));
    Harness::from_game(game)
}

/// [`intro_in`] the right-handed layout.
fn intro() -> Harness {
    intro_in(RIGHT_HANDED)
}

/// The dialogue screen on the stack.
fn dialogue(h: &Harness) -> &DialogueScreen {
    h.game()
        .screen::<DialogueScreen>()
        .unwrap_or_else(|| panic!("no scene is playing: {:?}", h.screens()))
}

/// The open log.
fn log(h: &Harness) -> LogView {
    dialogue(h)
        .log_view(h.game().ctx())
        .unwrap_or_else(|| panic!("the log isn't open"))
}

/// Moves on `n` text boxes: each is shown in full first, then Confirm.
fn read_on(h: &mut Harness, n: usize) {
    for _ in 0..n {
        h.wait(10.0);
        h.keys("f");
    }
}

/// The first line of the text box on screen.
fn on_screen(h: &Harness) -> String {
    dialogue(h)
        .page_lines()
        .first()
        .cloned()
        .unwrap_or_default()
}

/// The log's rows' texts.
fn texts(view: &LogView) -> Vec<&str> {
    view.rows.iter().map(|r| r.text.as_str()).collect()
}

/// The expression of the portrait on the left on screen.
fn left_expression(h: &Harness) -> String {
    let view = dialogue(h).player().current();
    view.left.map_or_default(|p| p.expression.to_owned())
}

#[test]
fn three_boxes_in_the_log_lists_the_three_lines_in_order() {
    let mut h = intro();
    read_on(&mut h, 2);
    assert!(!dialogue(&h).is_log_open());
    h.keys("b");
    let view = log(&h);
    let texts = texts(&view);
    assert_eq!(
        texts,
        [
            "The rain had not stopped for three days.",
            "You're late.",
            "Better late than... well."
        ]
    );
    // Narration: no name, no face; a speech has both.
    let kinds: Vec<RowKind> = view.rows.iter().map(|r| r.kind).collect();
    assert_eq!(
        kinds,
        [RowKind::Narration, RowKind::Speech, RowKind::Speech]
    );
    assert!(view.rows[0].name.is_none() && view.rows[0].face.is_none());
    assert_eq!(view.rows[1].name.as_deref(), Some("Test Knight"));
    assert!(view.rows[1].face.is_some());
    // Each knows its line, for its voice (ticket 0720).
    let lines: Vec<String> = view
        .rows
        .iter()
        .filter_map(|r| r.line.as_ref().map(ToString::to_string))
        .collect();
    assert!(lines[0].starts_with("test_"), "{lines:?}");
    assert_eq!(lines.len(), 3);
    // The cursor is on the line on screen.
    assert!(view.rows[2].focused);
    let focused = view.focused().map(|r| r.text.as_str());
    assert_eq!(focused, Some("Better late than... well."));
    assert_eq!(view.back_to_latest, None);
    assert_eq!(view.title, "Log");
    assert_eq!(
        view.help.plain(),
        "arrows move · f go to this line · d close"
    );
    // Ticket 0257: each key in a key span, in order.
    let keys =
        trpg_ui::widgets::help::spans_of(h.ctx().help_keys(), &["Cursor", "Confirm", "Cancel"]);
    assert_eq!(trpg_ui::widgets::help::key_spans(&view.help), keys);
    // The text box waits underneath: Cancel closes the log.
    h.keys("d");
    assert!(!dialogue(&h).is_log_open());
    assert!(on_screen(&h).starts_with("Better late than"));
}

#[test]
fn jumping_back_shows_the_first_box_and_back_to_latest_the_third() {
    let mut h = intro();
    read_on(&mut h, 2);
    h.keys("b Up Up f");
    assert!(!dialogue(&h).is_log_open());
    assert!(on_screen(&h).starts_with("The rain had not stopped"));
    // As it was: no portraits yet, under the caption.
    let view = dialogue(&h).player().current();
    assert_eq!((view.left, view.right), (None, None));
    assert_eq!(view.caption.as_deref(), Some("Village of Heth, dusk"));
    // The lines past it are kept, dimmer, with Back to latest after them.
    h.keys("b");
    let view = log(&h);
    let ahead: Vec<bool> = view.rows.iter().map(|r| r.ahead).collect();
    assert_eq!(ahead, [false, true, true]);
    assert!(view.rows[0].focused);
    assert_eq!(
        view.back_to_latest.as_ref().map(|b| b.label.as_str()),
        Some("Back to latest")
    );
    h.keys("Down Down Down");
    assert!(log(&h).back_to_latest.is_some_and(|b| b.focused));
    assert_eq!(log(&h).focused(), None, "on Back to latest, no line");
    // Down at the last row stays there.
    h.keys("Down f");
    assert!(on_screen(&h).starts_with("Better late than"));
    h.keys("b");
    assert_eq!(log(&h).back_to_latest, None);
}

#[test]
fn a_jump_back_shows_the_portraits_as_they_were_and_reading_on_keeps_the_lines() {
    let mut h = intro();
    // Box 7: the lord, sad, on the left.
    read_on(&mut h, 6);
    assert!(on_screen(&h).starts_with("It's always about you."));
    assert_eq!(left_expression(&h), "sad");
    h.keys("b");
    let view = log(&h);
    let faces: Vec<_> = view.rows[4..7]
        .iter()
        .map(|r| r.face.as_ref().map(|f| f.expression.as_str()))
        .collect();
    // The narration, the archer surprised, then the lord sad.
    assert_eq!(faces, [None, Some("surprised"), Some("sad")]);
    assert_eq!(view.rows[6].name.as_deref(), Some("Test Lord"));
    assert_eq!(view.rows[5].name.as_deref(), Some("Test Archer"));
    assert_eq!(
        view.rows[6].face.as_ref().map(|f| f.portrait.as_str()),
        Some("test_lord")
    );
    // Back four lines, to box 3: the lord as he was then.
    h.keys("Up Up Up Up f");
    assert!(on_screen(&h).starts_with("Better late than"));
    assert_eq!(left_expression(&h), "happy");
    let caption = dialogue(&h)
        .player()
        .current()
        .caption
        .map(std::borrow::Cow::into_owned);
    assert_eq!(caption.as_deref(), Some("Village of Heth, dusk"));
    // Reading on goes through the lines kept; nothing is added.
    read_on(&mut h, 4);
    assert!(on_screen(&h).starts_with("It's always about you."));
    assert_eq!(left_expression(&h), "sad");
    assert_eq!(dialogue(&h).history().seen().len(), 7);
    assert_eq!(dialogue(&h).history().at(), 6);
}

#[test]
fn a_reply_passed_on_the_way_back_is_asked_again() {
    let mut h = intro();
    // The archer's line, then the replies.
    read_on(&mut h, 8);
    assert!(dialogue(&h).menu().is_some());
    h.keys("Down f");
    assert!(on_screen(&h).starts_with("I carry my own arrows"));
    h.keys("b");
    let view = log(&h);
    let reply = &view.rows[8];
    assert_eq!(reply.kind, RowKind::Reply);
    assert_eq!(reply.text, "Someone has to carry your arrows.");
    assert_eq!(reply.name.as_deref(), Some("Ellery"));
    assert!(reply.face.is_some(), "the lead's face");
    let line = reply.line.as_ref().map(ToString::to_string);
    assert!(line.is_some_and(|l| l.starts_with("test_")));
    // Back to the line it answers: the reply and what follows are gone.
    h.keys("Up Up f");
    assert!(on_screen(&h).ends_with("You came back for us."));
    h.keys("b");
    let view = log(&h);
    assert_eq!(view.rows.len(), 8);
    assert_eq!(view.back_to_latest, None, "forward stops before the reply");
    // Reading on asks again, and another answer is kept.
    h.keys("d");
    read_on(&mut h, 1);
    let replies = dialogue(&h).menu().map(trpg_ui::widgets::Menu::focus);
    assert_eq!(replies, Some(0), "the replies are up again");
    h.keys("f");
    assert!(on_screen(&h).starts_with("You do."));
    h.keys("b");
    let view = log(&h);
    assert_eq!(view.rows[8].kind, RowKind::Reply);
    assert_eq!(view.rows[8].text, "I said I would. I keep my word.");
    assert_eq!(view.rows.len(), 10);
}

#[test]
fn going_to_a_reply_opens_its_replies_again() {
    let mut h = intro();
    read_on(&mut h, 8);
    h.keys("Down f b Up f");
    let d = dialogue(&h);
    assert!(d.menu().is_some(), "the replies are up");
    assert!(on_screen(&h).ends_with("You came back for us."));
    assert_eq!(d.history().seen().len(), 8);
}

#[test]
fn the_log_waits_for_a_line_and_not_at_skip_scene() {
    let mut h = intro();
    // Cancel asks to skip; the log key does nothing then.
    h.keys("d b");
    assert!(!dialogue(&h).is_log_open());
    assert!(dialogue(&h).is_asking_skip());
    h.keys("d b");
    assert!(dialogue(&h).is_log_open());
    // While it is open the text doesn't type on.
    let shown = dialogue(&h).is_revealed();
    h.wait(10.0);
    assert_eq!(dialogue(&h).is_revealed(), shown);
}

#[test]
fn on_a_key_the_scene_uses_the_scene_wins() {
    let mut h = intro();
    let layout = RIGHT_HANDED;
    let mut b = h.game().ctx().layout_bindings(layout);
    let up = Chord::parse("Up").unwrap_or_else(|e| panic!("{e}"));
    // Another group's key: it stays on Cursor up too.
    assert_eq!(b.bind(Action::DialogueLog, 0, up), Ok(None));
    if let Err(e) = h.ctx_mut().set_layout_bindings(layout, b) {
        panic!("saving key bindings: {e}");
    }
    // Reading, Up opens the log, and moves in it.
    read_on(&mut h, 1);
    h.keys("Up");
    assert!(dialogue(&h).is_log_open());
    h.keys("Up");
    assert!(log(&h).rows[0].focused);
    h.keys("d");
    // At the replies, Up moves between them.
    read_on(&mut h, 7);
    h.keys("Down");
    assert_eq!(
        dialogue(&h).menu().map(trpg_ui::widgets::Menu::focus),
        Some(1)
    );
    h.keys("Up");
    assert!(!dialogue(&h).is_log_open());
    assert_eq!(
        dialogue(&h).menu().map(trpg_ui::widgets::Menu::focus),
        Some(0)
    );
}

#[test]
fn the_controller_opens_it_with_the_left_face_button() {
    let mut h = intro();
    read_on(&mut h, 1);
    h.pad("West");
    assert!(dialogue(&h).is_log_open());
    h.pad("DpadUp South");
    assert!(on_screen(&h).starts_with("The rain had not stopped"));
}

#[test]
fn the_text_box_names_the_log_key_only_while_it_has_one() {
    let mut h = intro();
    h.wait(10.0);
    let bottom = |h: &Harness| {
        let buf = h.game().buffer();
        (0..trpg_ui::console::PC_COLS)
            .map(|x| {
                buf.get(x, trpg_ui::console::PC_ROWS - 2)
                    .map_or(' ', |c| c.glyph)
            })
            .collect::<String>()
    };
    assert!(bottom(&h).contains("b log   f ▼"), "{}", bottom(&h));
    let layout = RIGHT_HANDED;
    let mut b = h.game().ctx().layout_bindings(layout);
    b.clear(Action::DialogueLog, 0);
    if let Err(e) = h.ctx_mut().set_layout_bindings(layout, b) {
        panic!("saving key bindings: {e}");
    }
    h.wait(0.1);
    assert!(!bottom(&h).contains("log"), "{}", bottom(&h));
    h.keys("b");
    assert!(!dialogue(&h).is_log_open());
}

#[test]
fn log_snapshot_right_handed() {
    let mut h = intro();
    read_on(&mut h, 8);
    h.keys("Down f b Up Up Up");
    assert_snapshot!(h.snapshot());
}

#[test]
fn log_snapshot_left_handed() {
    let mut h = intro_in(LEFT_HANDED);
    for _ in 0..8 {
        h.wait(10.0);
        h.keys("j");
    }
    h.keys("n w w j n");
    assert_snapshot!(h.snapshot());
}
