//! Tests of the dialogue player: the embedded test scene box by box, and
//! every text step shown once, in order, for random scenes.

use proptest::prelude::*;

use std::borrow::Cow;

use trpg_content::{ChoiceOption, Names, Step};
use trpg_core::CharacterId;

use super::*;

fn id(s: &str) -> CharacterId {
    CharacterId(s.into())
}

/// A lead named Ellery, male.
fn lead() -> LeadProfile {
    LeadProfile::new("Ellery", trpg_core::LeadGender::Male)
}

/// A names table: the king is Aldric.
fn names() -> Names {
    Names::new(
        [("king", "Aldric"), ("place.thornmarch", "the Fenwold")]
            .map(|(id, name)| (id.to_owned(), name.to_owned()))
            .into(),
    )
}

/// Plays `scene` with [`lead`] and everyone there.
fn play(scene: &Scene) -> DialoguePlayer {
    DialoguePlayer::new(scene, lead(), names(), &Present::Everyone)
}

/// Plays `scene` with [`lead`] and only `there`.
fn play_with(scene: &Scene, there: &[&str]) -> DialoguePlayer {
    let present = Present::only(there.iter().map(|c| id(c)));
    DialoguePlayer::new(scene, lead(), names(), &present)
}

/// More text boxes than any scene in these tests has.
const MAX_BOXES: usize = 100;

/// The embedded `test` scene (`assets-test/dialogue/test.dlg`).
fn test_scene() -> Scene {
    let content = trpg_content::load_embedded().unwrap_or_else(|e| panic!("{e}"));
    content
        .dialogue
        .get("test")
        .cloned()
        .unwrap_or_else(|| panic!("no test scene"))
}

/// An owned copy of a [`View`], so a whole walk can be compared at once.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Shown {
    left: Option<(String, String)>,
    right: Option<(String, String)>,
    speaker: Option<Side>,
    text: Option<String>,
    caption: Option<String>,
    narration: bool,
    choices: Option<Vec<String>>,
}

fn shown(v: View<'_>) -> Shown {
    let p = |p: Option<Portrait<'_>>| p.map(|p| (p.character.0.clone(), p.expression.to_owned()));
    Shown {
        left: p(v.left),
        right: p(v.right),
        speaker: v.speaker,
        text: v.text.map(Into::into),
        caption: v.caption.map(Into::into),
        narration: v.narration,
        choices: v.choices.map(|c| c.into_iter().map(Into::into).collect()),
    }
}

fn portrait(character: &str, expression: &str) -> (String, String) {
    (character.into(), expression.into())
}

/// Views from now until the player finishes, picking reply `pick` at each
/// choice (the choice itself is one view). Bounded, so a player that never
/// finishes fails instead of hanging.
fn walk(player: &mut DialoguePlayer, pick: usize) -> Vec<Shown> {
    let mut views = Vec::new();
    for _ in 0..MAX_BOXES {
        if player.is_finished() {
            break;
        }
        views.push(shown(player.current()));
        if player.is_choosing() {
            player.choose(pick);
        } else {
            player.advance();
        }
    }
    assert!(player.is_finished());
    views.push(shown(player.current()));
    views
}

const CAPTION: &str = "Village of Heth, dusk";

fn says(
    left: Option<(String, String)>,
    right: Option<(String, String)>,
    speaker: Side,
    text: &str,
) -> Shown {
    Shown {
        left,
        right,
        speaker: Some(speaker),
        text: Some(text.into()),
        caption: Some(CAPTION.into()),
        narration: false,
        choices: None,
    }
}

fn narrates(left: Option<(String, String)>, right: Option<(String, String)>, text: &str) -> Shown {
    Shown {
        left,
        right,
        speaker: None,
        text: Some(text.into()),
        caption: Some(CAPTION.into()),
        narration: true,
        choices: None,
    }
}

#[test]
fn walks_the_test_scene() {
    let mut player = play(&test_scene());
    assert_eq!(player.scene_id(), "test");
    let views = walk(&mut player, 0);
    let lord = |e| Some(portrait("test_lord", e));
    let knight = Some(portrait("test_knight", "angry"));
    let archer = |e| Some(portrait("test_archer", e));
    let ellery = Some(portrait("lead", "neutral"));
    let came_back = says(
        ellery.clone(),
        archer("surprised"),
        Side::Right,
        "Ellery! You came back for us.",
    );
    assert_eq!(
        views,
        [
            narrates(None, None, "The rain had not stopped for three days."),
            says(lord("neutral"), knight.clone(), Side::Right, "You're late."),
            says(
                lord("happy"),
                knight.clone(),
                Side::Left,
                "Better late than... well."
            ),
            says(
                lord("happy"),
                knight,
                Side::Right,
                "Than never. Say it. I've heard it from you often enough."
            ),
            narrates(lord("happy"), None, "The knight stamps off into the rain."),
            says(
                lord("happy"),
                archer("surprised"),
                Side::Right,
                "Was that about me?"
            ),
            says(
                lord("sad"),
                archer("surprised"),
                Side::Left,
                "It's always about you."
            ),
            came_back.clone(),
            // The choice: the archer's line stays up under the replies.
            Shown {
                choices: Some(vec![
                    "I said I would. I keep my word.".into(),
                    "Someone has to carry your arrows.".into(),
                    "Get moving. We're not safe here.".into(),
                ]),
                ..came_back
            },
            says(
                ellery.clone(),
                archer("happy"),
                Side::Right,
                "You do. It's why we follow you."
            ),
            // Rejoined: the script sets the archer's expression.
            says(ellery.clone(), archer("neutral"), Side::Left, "Let's move."),
            narrates(
                ellery.clone(),
                archer("neutral"),
                "Ellery tightens his grip on the sword. He won't lose anyone today."
            ),
            // Finished: the last portraits stay, no text.
            Shown {
                left: ellery,
                right: archer("neutral"),
                speaker: None,
                text: None,
                caption: Some(CAPTION.into()),
                narration: false,
                choices: None,
            },
        ]
    );
}

// engine-friction: engine#3207, moves (game 1218 deletes it)
/// Each reply plays its own reaction, then every one shows the same view
/// from the rejoin on.
#[test]
fn every_reply_rejoins_the_same_way() {
    let mut player = play(&test_scene());
    player.skip_to_choice();
    assert!(player.is_choosing());
    let reactions = [
        vec!["You do. It's why we follow you."],
        vec![
            "I carry my own arrows, thank you.",
            "The archer's ears go red anyway.",
        ],
        vec!["Right. Moving."],
    ];
    let mut rejoined = Vec::new();
    for (pick, reaction) in reactions.iter().enumerate() {
        let mut p = player.clone();
        let views = walk(&mut p, pick);
        let texts: Vec<Option<&str>> = views.iter().map(|v| v.text.as_deref()).collect();
        let n = reaction.len();
        // The choice view, the reaction, then the rest of the scene.
        assert_eq!(
            texts[1..=n],
            reaction.iter().map(|&t| Some(t)).collect::<Vec<_>>()[..]
        );
        assert_eq!(texts[n + 1], Some("Let's move."));
        rejoined.push(views[n + 1..].to_vec());
    }
    assert_eq!(rejoined[0], rejoined[1]);
    assert_eq!(rejoined[0], rejoined[2]);
}

// engine-friction: engine#3207, moves (game 1218 deletes it)
#[test]
fn advancing_a_finished_scene_does_nothing() {
    let mut player = play(&Scene::new(
        "s",
        vec![Step::Narrate {
            direction: None,
            text: "x".into(),
            line: trpg_content::LineId::default(),
        }],
    ));
    assert!(!player.is_finished());
    player.advance();
    assert!(player.is_finished());
    let before = player.clone();
    player.advance();
    assert_eq!(player, before);
}

// engine-friction: engine#3207, moves (game 1218 deletes it)
#[test]
fn a_scene_without_text_starts_finished() {
    let player = play(&Scene::new(
        "s",
        vec![
            Step::Caption { text: "c".into() },
            Step::Place {
                side: Side::Left,
                character: id("a"),
                expression: "sad".into(),
            },
        ],
    ));
    assert!(player.is_finished());
    assert_eq!(
        shown(player.current()),
        Shown {
            left: Some(portrait("a", "sad")),
            right: None,
            speaker: None,
            text: None,
            caption: Some("c".into()),
            narration: false,
            choices: None,
        }
    );
}

// engine-friction: engine#3207, moves (game 1218 deletes it)
/// A speaker's expression change applies only to the speaker, and a
/// speaker who isn't on screen (a script the validator would reject) has no
/// side.
#[test]
fn expression_changes_and_offscreen_speakers() {
    let say = |who: &str, e: Option<&str>| Step::Say {
        direction: None,
        speaker: id(who),
        expression: e.map(Into::into),
        text: "t".into(),
        line: trpg_content::LineId::default(),
    };
    let place = |side, who: &str| Step::Place {
        side,
        character: id(who),
        expression: "neutral".into(),
    };
    let mut player = play(&Scene::new(
        "s",
        vec![
            place(Side::Left, "a"),
            place(Side::Right, "b"),
            say("b", Some("angry")),
            say("c", Some("sad")),
            say("a", None),
        ],
    ));
    let v = shown(player.current());
    assert_eq!(
        (v.left, v.right),
        (Some(portrait("a", "neutral")), Some(portrait("b", "angry")))
    );
    assert_eq!(v.speaker, Some(Side::Right));
    player.advance();
    let v = shown(player.current());
    assert_eq!(
        (v.left, v.right),
        (Some(portrait("a", "neutral")), Some(portrait("b", "angry")))
    );
    assert_eq!((v.speaker, v.narration), (None, false));
    player.advance();
    assert_eq!(player.current().speaker, Some(Side::Left));
}

fn option(text: &str, steps: Vec<Step>) -> ChoiceOption {
    ChoiceOption::new("t", text, steps)
}

fn narration(text: &str) -> Step {
    Step::Narrate {
        direction: None,
        text: text.into(),
        line: trpg_content::LineId::default(),
    }
}

// engine-friction: engine#3207, moves (game 1218 deletes it)
#[test]
fn a_choice_waits_for_a_reply() {
    let mut player = play(&Scene::new(
        "s",
        vec![
            Step::Choice {
                options: vec![
                    option("{They} goes.", vec![narration("a")]),
                    option("{lead} stays.", vec![]),
                ],
            },
            narration("after"),
        ],
    ));
    // A choice with no text box before it shows no text.
    let v = player.current();
    assert_eq!(v.text, None);
    assert_eq!(
        v.choices,
        Some(vec![Cow::from("He goes."), Cow::from("Ellery stays.")])
    );
    assert!(player.is_choosing() && !player.is_finished());
    let before = player.clone();
    player.advance();
    player.skip_to_choice();
    player.choose(2);
    assert_eq!(player, before);
    // An empty reaction goes straight on.
    player.choose(1);
    assert!(!player.is_choosing());
    assert_eq!(player.current().text.as_deref(), Some("after"));
    // Choosing with no choice open does nothing.
    let before = player.clone();
    player.choose(0);
    assert_eq!(player, before);
    player.skip_to_choice();
    assert!(player.is_finished());
}

// engine-friction: engine#3207, moves (game 1218 deletes it)
#[test]
fn a_choice_without_replies_is_passed_over() {
    let player = play(&Scene::new(
        "s",
        vec![Step::Choice { options: vec![] }, narration("after")],
    ));
    assert_eq!(player.current().text.as_deref(), Some("after"));
}

// engine-friction: engine#3207, moves (game 1218 deletes it)
/// At the rejoin, portraits stay as the reaction left them: the script,
/// not the player, decides any change.
#[test]
fn the_reaction_leaves_the_portraits_as_they_are() {
    let place = |side, who: &str, expression: &str| Step::Place {
        side,
        character: id(who),
        expression: expression.into(),
    };
    let mut player = play(&Scene::new(
        "s",
        vec![
            place(Side::Left, "a", "sad"),
            place(Side::Right, "b", "angry"),
            narration("before"),
            Step::Choice {
                options: vec![option(
                    "x",
                    vec![
                        place(Side::Left, "b", "happy"),
                        place(Side::Right, "c", "surprised"),
                        narration("reaction"),
                    ],
                )],
            },
            narration("after"),
        ],
    ));
    player.advance();
    player.choose(0);
    let during = shown(player.current());
    player.advance();
    let v = shown(player.current());
    assert_eq!(v.text.as_deref(), Some("after"));
    assert_eq!(
        (v.left.clone(), v.right.clone()),
        (
            Some(portrait("b", "happy")),
            Some(portrait("c", "surprised"))
        )
    );
    assert_eq!((during.left, during.right), (v.left, v.right));
}

fn music(cue: &str) -> Step {
    Step::Music(MusicLine::Cue(cue.into()))
}

fn cue(cue: &str) -> MusicLine {
    MusicLine::Cue(cue.into())
}

// engine-friction: engine#3207, moves (game 1218 deletes it)
/// A `@music` line is handed over when the scene reaches it: with the text
/// box after it, not before, and once.
#[test]
fn music_is_asked_for_when_its_line_is_reached() {
    let mut player = play(&Scene::new(
        "m",
        vec![
            music("village"),
            narration("One."),
            narration("Two."),
            music("talk_calm"),
            narration("Three."),
            Step::Music(MusicLine::Stop),
        ],
    ));
    // The line before the first text box is reached at once.
    assert_eq!(player.take_music(), Some(cue("village")));
    assert_eq!(player.take_music(), None);
    player.advance();
    assert_eq!(player.current().text.as_deref(), Some("Two."));
    assert_eq!(player.take_music(), None);
    player.advance();
    assert_eq!(player.current().text.as_deref(), Some("Three."));
    assert_eq!(player.take_music(), Some(cue("talk_calm")));
    // A line after the last text box is reached as the scene ends.
    player.advance();
    assert!(player.is_finished());
    assert_eq!(player.take_music(), Some(MusicLine::Stop));
    player.advance();
    assert_eq!(player.take_music(), None);
}

// engine-friction: engine#3207, moves (game 1218 deletes it)
/// Several `@music` lines passed at once (a skip, or two in a row) leave
/// only the last.
#[test]
fn only_the_last_music_line_passed_counts() {
    let steps = vec![
        music("village"),
        music("talk_calm"),
        narration("One."),
        Step::Music(MusicLine::Stop),
        narration("Two."),
        music("scene_sad"),
        narration("Three."),
    ];
    let mut player = play(&Scene::new("m", steps.clone()));
    assert_eq!(player.take_music(), Some(cue("talk_calm")));
    player.skip_to_choice();
    assert!(player.is_finished());
    assert_eq!(player.take_music(), Some(cue("scene_sad")));
    // Not taking the first one doesn't change what a skip leaves.
    let mut player = play(&Scene::new("m", steps));
    player.skip_to_choice();
    assert_eq!(player.take_music(), Some(cue("scene_sad")));
    // A scene without @music asks for nothing.
    let mut player = play(&test_scene());
    player.skip_to_choice();
    assert_eq!(player.take_music(), None);
}

// engine-friction: engine#3207, moves (game 1218 deletes it)
/// A reply's reaction may change the music; the other replies don't.
#[test]
fn music_in_a_reaction_plays_only_for_that_reply() {
    let scene = Scene::new(
        "m",
        vec![
            narration("Well?"),
            Step::Choice {
                options: vec![
                    option("Yes.", vec![music("scene_sad"), narration("Oh.")]),
                    option("No.", vec![narration("Good.")]),
                ],
            },
            narration("After."),
        ],
    );
    let mut player = play(&scene);
    player.advance();
    assert!(player.is_choosing());
    assert_eq!(player.take_music(), None);
    player.choose(0);
    assert_eq!(player.current().text.as_deref(), Some("Oh."));
    assert_eq!(player.take_music(), Some(cue("scene_sad")));
    let mut player = play(&scene);
    player.advance();
    player.choose(1);
    player.skip_to_choice();
    assert!(player.is_finished());
    assert_eq!(player.take_music(), None);
}

// engine-friction: engine#3207, moves (game 1218 deletes it)
/// Skipping stops at each choice, and at the end.
#[test]
fn skipping_stops_at_choices() {
    let mut player = play(&test_scene());
    player.skip_to_choice();
    assert!(player.is_choosing());
    assert_eq!(
        player.current().text.as_deref(),
        Some("Ellery! You came back for us.")
    );
    player.skip_to_choice();
    assert!(player.is_choosing());
    player.choose(2);
    player.skip_to_choice();
    assert!(player.is_finished());
}

#[test]
fn tokens_follow_the_lead() {
    let scene = Scene::new(
        "s",
        vec![
            Step::Caption {
                text: "{lead}'s camp".into(),
            },
            narration("{They} fed {themself}."),
        ],
    );
    let player = DialoguePlayer::new(
        &scene,
        LeadProfile::new("Isolde", trpg_core::LeadGender::Female),
        names(),
        &Present::Everyone,
    );
    let v = player.current();
    assert_eq!(v.caption.as_deref(), Some("Isolde's camp"));
    assert_eq!(v.text.as_deref(), Some("She fed herself."));
    // The scene itself is unchanged.
    assert_eq!(*player.scene(), scene);
}

#[test]
fn name_tokens_are_filled_in() {
    let options = ["For {n:king}!", "{N:place.thornmarch} first."]
        .map(|text| ChoiceOption::new("a", text, vec![narration("Fine.")]))
        .to_vec();
    let scene = Scene::new(
        "s",
        vec![
            Step::Caption {
                text: "{n:place.thornmarch}".into(),
            },
            narration("{n:king} rode out, and {n:king} rode home. {They} waited."),
            Step::Choice { options },
        ],
    );
    let mut player = DialoguePlayer::new(&scene, lead(), names(), &Present::Everyone);
    let v = player.current();
    assert_eq!(v.caption.as_deref(), Some("the Fenwold"));
    assert_eq!(
        v.text.as_deref(),
        Some("Aldric rode out, and Aldric rode home. He waited.")
    );
    player.advance();
    assert_eq!(
        player.current().choices,
        Some(vec![
            Cow::Borrowed("For Aldric!"),
            Cow::Borrowed("The Fenwold first.")
        ])
    );
    // A rename reaches every use; the scene keeps its tokens.
    let mut renamed = names();
    renamed.names.insert("king".into(), "Osric".into());
    let player = DialoguePlayer::new(&scene, lead(), renamed, &Present::Everyone);
    assert_eq!(
        player.current().text.as_deref(),
        Some("Osric rode out, and Osric rode home. He waited.")
    );
    assert_eq!(*player.scene(), scene);
}

fn arb_step() -> impl Strategy<Value = Step> {
    let side = || prop_oneof![Just(Side::Left), Just(Side::Right)];
    let who = || prop_oneof![Just("a"), Just("b"), Just("c")].prop_map(id);
    let expression = || prop_oneof![Just("sad".to_owned()), Just("happy".to_owned())];
    prop_oneof![
        "[a-z]{1,6}".prop_map(|text| Step::Caption { text }),
        (side(), who(), expression()).prop_map(|(side, character, expression)| Step::Place {
            side,
            character,
            expression,
        }),
        side().prop_map(|side| Step::Clear { side }),
        (who(), proptest::option::of(expression()), "[a-z]{1,6}").prop_map(
            |(speaker, expression, text)| Step::Say {
                direction: None,
                speaker,
                expression,
                text,
                line: trpg_content::LineId::default(),
            }
        ),
        "[a-z]{1,6}".prop_map(|text| Step::Narrate {
            direction: None,
            text,
            line: trpg_content::LineId::default()
        }),
        prop_oneof![
            Just(MusicLine::Stop),
            Just(MusicLine::Cue("talk_calm".into())),
            Just(MusicLine::Cue("scene_sad".into())),
        ]
        .prop_map(Step::Music),
    ]
}

/// The last `@music` line of `steps`, if any.
fn last_music(steps: &[Step]) -> Option<MusicLine> {
    steps.iter().rev().find_map(|s| match s {
        Step::Music(music) => Some(music.clone()),
        _ => None,
    })
}

/// A scene step, or a choice of up to 3 replies whose reactions are
/// simple steps.
fn arb_step_or_choice() -> impl Strategy<Value = Step> {
    let reply = ("[a-z]{1,6}", proptest::collection::vec(arb_step(), 0..4))
        .prop_map(|(text, steps)| option(&text, steps));
    prop_oneof![
        3 => arb_step(),
        1 => proptest::collection::vec(reply, 1..4).prop_map(|options| Step::Choice { options }),
    ]
}

/// The text boxes of `steps` in order, playing reply `picks[k] % n` at
/// the k-th choice.
fn expected_texts(steps: &[Step], picks: &[usize]) -> Vec<String> {
    let mut picks = picks.iter().cycle();
    let mut out = Vec::new();
    for step in steps {
        match step {
            Step::Choice { options } => {
                let pick = picks.next().copied().unwrap_or(0) % options.len();
                out.extend(
                    options[pick]
                        .steps
                        .iter()
                        .filter_map(Step::text)
                        .map(str::to_owned),
                );
            }
            _ => out.extend(step.text().map(str::to_owned)),
        }
    }
    out
}

// engine-friction: engine#3207, moves (game 1218 deletes it)
proptest! {
    /// Whatever replies are picked, every text box outside the choices is
    /// shown exactly once, in order, with the picked reactions between.
    #[test]
    fn every_reply_path_visits_the_rest_once_in_order(
        steps in proptest::collection::vec(arb_step_or_choice(), 0..16),
        picks in proptest::collection::vec(0..3usize, 1..6),
    ) {
        let expected = expected_texts(&steps, &picks);
        let choices = steps.iter().filter(|s| matches!(s, Step::Choice { .. })).count();
        let mut player = play(&Scene::new("s", steps));
        let mut picked = picks.iter().cycle();
        let mut seen = Vec::new();
        let mut asked = 0;
        for _ in 0..MAX_BOXES {
            if player.is_finished() {
                break;
            }
            let v = player.current();
            if let Some(options) = v.choices {
                let n = options.len();
                asked += 1;
                let pick = picked.next().copied().unwrap_or(0) % n;
                player.choose(pick);
            } else {
                seen.push(v.text.unwrap_or_default().into_owned());
                player.advance();
            }
        }
        prop_assert!(player.is_finished());
        prop_assert_eq!(asked, choices);
        prop_assert_eq!(seen, expected);
    }

    /// Advancing until finished shows every speech and narration exactly
    /// once, in script order.
    #[test]
    /// Read or skipped, a scene leaves the same music: its last `@music`.
    #[test]
    fn reading_and_skipping_leave_the_same_music(steps in proptest::collection::vec(arb_step(), 0..20)) {
        let scene = Scene::new("p", steps.clone());
        let mut read = play(&scene);
        let mut heard = read.take_music();
        for _ in 0..=steps.len() {
            read.advance();
            heard = read.take_music().or(heard);
        }
        prop_assert!(read.is_finished());
        let mut skipped = play(&scene);
        skipped.skip_to_choice();
        prop_assert!(skipped.is_finished());
        prop_assert_eq!(&heard, &last_music(&steps));
        prop_assert_eq!(skipped.take_music(), heard);
    }

    #[test]
    fn visits_every_text_step_once_in_order(steps in proptest::collection::vec(arb_step(), 0..20)) {
        let expected: Vec<(String, bool)> = steps
            .iter()
            .filter_map(|s| s.text().map(|t| (t.to_owned(), matches!(s, Step::Narrate { .. }))))
            .collect();
        let mut player = play(&Scene::new("s", steps));
        let mut seen = Vec::new();
        for _ in 0..MAX_BOXES {
            if player.is_finished() {
                break;
            }
            let v = player.current();
            prop_assert!(v.text.is_some());
            seen.push((v.text.unwrap_or_default().into_owned(), v.narration));
            player.advance();
        }
        prop_assert!(player.is_finished());
        prop_assert_eq!(player.current().text, None);
        prop_assert_eq!(seen, expected);
    }
}

// ---- Who is there (0715) -------------------------------------------------------

/// The scenes of `src`, unchecked.
fn parsed(src: &str) -> Vec<Scene> {
    let (parsed, errors) = trpg_content::dialogue::parse_dlg("t.dlg", src);
    assert_eq!(errors, []);
    parsed.into_iter().map(|p| p.scene).collect()
}

/// The texts of a walk: each text box once, and each choice's replies.
fn texts(player: &mut DialoguePlayer, pick: usize) -> Vec<String> {
    let mut out = Vec::new();
    for view in walk(player, pick) {
        match (view.choices, view.text) {
            (Some(choices), _) => out.push(choices.join(" / ")),
            (None, Some(text)) => out.push(text),
            (None, None) => {}
        }
    }
    out
}

/// A scene with a block for the knight (with an `@else`), one for the
/// archer in a reply's reaction, and a choice inside a block.
const BLOCKS: &str = "\
@scene s
@left test_lord neutral
> Dawn.
@if test_knight
@right test_knight angry
@music talk_calm
test_knight: You're late.
@right clear
@else
@music scene_sad
> Nobody waits at the gate.
@endif
@choice
* earnest: Sorry.
  @if test_archer
  @right test_archer happy
  test_archer: Forgiven.
  @right clear
  @else
  > Nobody answers.
  @endif
* blunt: Move.
@endchoice
@if test_archer
> She has a question.
@choice
* earnest: Yes.
* blunt: No.
@endchoice
@endif
test_lord: On we go.
@end
";

// engine-friction: engine#3207, moves (game 1218 deletes it)
/// Acceptance (0715): a scene with an `@if` block plays its first part
/// when the character is there and the other (or nothing) when they
/// aren't; in reactions and around choices too.
#[test]
fn a_block_plays_the_part_for_who_is_there() {
    let scene = &parsed(BLOCKS)[0];
    let walk = |there: &[&str], pick| texts(&mut play_with(scene, there), pick);
    assert_eq!(
        walk(&["test_knight", "test_archer"], 0),
        [
            "Dawn.",
            "You're late.",
            "Sorry. / Move.",
            "Forgiven.",
            "She has a question.",
            "Yes. / No.",
            "On we go."
        ]
    );
    assert_eq!(
        walk(&["test_knight"], 0),
        [
            "Dawn.",
            "You're late.",
            "Sorry. / Move.",
            "Nobody answers.",
            "On we go."
        ]
    );
    assert_eq!(
        walk(&["test_archer"], 1),
        [
            "Dawn.",
            "Nobody waits at the gate.",
            "Sorry. / Move.",
            "She has a question.",
            "Yes. / No.",
            "On we go."
        ]
    );
    assert_eq!(
        walk(&[], 1),
        [
            "Dawn.",
            "Nobody waits at the gate.",
            "Sorry. / Move.",
            "On we go."
        ]
    );
    // Everyone: as with both there.
    let everyone = texts(&mut play(scene), 0);
    assert_eq!(everyone, walk(&["test_knight", "test_archer"], 0));
}

// engine-friction: engine#3207, moves (game 1218 deletes it)
/// Someone who isn't there is never put on screen, and the steps around
/// their lines (portraits, music) aren't applied either.
#[test]
fn the_part_not_played_leaves_no_trace() {
    let scene = &parsed(BLOCKS)[0];
    let mut player = play_with(scene, &["test_archer"]);
    assert_eq!(player.scene().id, "s");
    assert_eq!(player.take_music(), None);
    let mut seen = Vec::new();
    for _ in 0..MAX_BOXES {
        if player.is_finished() {
            break;
        }
        let view = shown(player.current());
        seen.extend([view.left, view.right].into_iter().flatten().map(|p| p.0));
        if player.is_choosing() {
            player.choose(0);
        } else {
            player.advance();
        }
    }
    seen.sort();
    seen.dedup();
    assert_eq!(seen, ["test_archer", "test_lord"]);
    // Only the music of the part played was asked for.
    let mut player = play_with(scene, &[]);
    player.advance();
    assert_eq!(player.take_music(), Some(cue("scene_sad")));
    let mut player = play_with(scene, &["test_knight"]);
    player.advance();
    assert_eq!(player.take_music(), Some(cue("talk_calm")));
}

// engine-friction: engine#3207, moves (game 1218 deletes it)
/// Skipping agrees with reading: it stops at the choices of the parts
/// played, and asks for their music only.
#[test]
fn skipping_follows_the_parts_played() {
    let scene = &parsed(BLOCKS)[0];
    let mut player = play_with(scene, &["test_archer"]);
    player.skip_to_choice();
    assert_eq!(player.take_music(), Some(cue("scene_sad")));
    let replies = |p: &DialoguePlayer| shown(p.current()).choices.map(|c| c.join(" / "));
    assert_eq!(replies(&player).as_deref(), Some("Sorry. / Move."));
    player.choose(1);
    player.skip_to_choice();
    assert_eq!(replies(&player).as_deref(), Some("Yes. / No."));
    player.choose(0);
    player.skip_to_choice();
    assert!(player.is_finished());
    // Without the archer there is no second choice to stop at.
    let mut player = play_with(scene, &[]);
    player.skip_to_choice();
    player.choose(0);
    assert_eq!(
        shown(player.current()).text.as_deref(),
        Some("Nobody answers.")
    );
    player.skip_to_choice();
    assert!(player.is_finished());
    assert_eq!(player.take_music(), Some(cue("scene_sad")));
}

// engine-friction: engine#3207, moves (game 1218 deletes it)
/// A scene whose every line is someone's who isn't there starts finished.
#[test]
fn a_scene_with_nothing_to_say_for_those_there_starts_finished() {
    let src = "@scene s\n@left test_lord neutral\n@if test_knight\n> Hello.\n@endif\n@end\n";
    let scene = &parsed(src)[0];
    let player = play_with(scene, &[]);
    assert!(player.is_finished());
    assert!(!player.scene().has_text());
    assert_eq!(player.current().text, None);
    let player = play_with(scene, &["test_knight"]);
    assert!(!player.is_finished());
    assert!(player.scene().has_text());
}

proptest! {
    /// Every scene of the game, played for any army: nobody the army can
    /// lose is on screen unless they are there, whichever replies are
    /// picked. (Those a scene can't play without are always there, 1071.)
    /// A test of the game's own scenes and cast (ADR-0118).
    #[test]
    fn no_embedded_scene_shows_someone_who_is_gone(
        there in proptest::collection::vec(any::<bool>(), 8),
        pick in 0usize..3,
    ) {
        use trpg_content::dialogue::Cast;
        // The game's content and its cast don't depend on the case: loaded
        // once, not in each of the 256 (ticket 0128).
        static GAME: std::sync::LazyLock<(trpg_content::Content, Cast)> =
            std::sync::LazyLock::new(|| {
                let content = trpg_content::load_embedded().unwrap_or_else(|e| panic!("{e}"));
                let cast = Cast::new(
                    &content.new_game,
                    &content.battles,
                    &content.chapters,
                    &content.supports,
                )
                .with_places(&trpg_content::worldmap::place_scenes(), &content.battles);
                (content, cast)
            });
        if trpg_content::bundle::skip_without_the_game() {
            return Ok(());
        }
        let (content, cast) = &*GAME;
        prop_assert!(!cast.may_be_absent.is_empty());
        let army = cast.may_be_absent.iter().zip(&there).filter(|(_, t)| **t);
        let army: Vec<CharacterId> = army.map(|(c, _)| c.clone()).collect();
        for scene in content.dialogue.scenes.values() {
            let certain = cast.certain.get(&scene.id).cloned().unwrap_or_default();
            let present = Present::only(army.iter().cloned().chain(certain));
            let mut player = DialoguePlayer::new(scene, lead(), names(), &present);
            for _ in 0..MAX_BOXES {
                if player.is_finished() {
                    break;
                }
                let view = player.current();
                for portrait in [view.left, view.right].into_iter().flatten() {
                    let who = portrait.character;
                    prop_assert!(
                        present.has(who) || !cast.may_be_absent.contains(who),
                        "{} shows {} without them there", scene.id, who.0
                    );
                }
                let replies = view.choices.as_ref().map_or(1, Vec::len);
                if player.is_choosing() {
                    player.choose(pick % replies);
                } else {
                    player.advance();
                }
            }
            prop_assert!(player.is_finished());
        }
    }
}

/// Each text box and reply knows its line's id (the log keeps it for the
/// voice, ticket 0729), and the music not yet taken can be looked at.
#[test]
fn the_line_on_screen_and_each_reply_have_their_ids() {
    let say = |text: &str, line: &str| Step::Say {
        direction: None,
        speaker: id("lead"),
        expression: None,
        text: text.into(),
        line: LineId::new(line),
    };
    let reply = |text: &str, line: &str| {
        ChoiceOption::new("plain", text, vec![]).with_line(LineId::new(line))
    };
    let scene = Scene::new(
        "t",
        vec![
            Step::Place {
                side: Side::Left,
                character: id("lead"),
                expression: "neutral".into(),
            },
            Step::Music(MusicLine::Cue("village".into())),
            say("Well?", "t.well"),
            Step::Choice {
                options: vec![reply("Yes.", "t.yes"), reply("No.", "t.no")],
            },
            Step::Narrate {
                direction: None,
                text: "Done.".into(),
                line: LineId::new("t.done"),
            },
        ],
    );
    let mut p = play(&scene);
    assert_eq!(p.line(), Some(&LineId::new("t.well")));
    assert_eq!(p.reply_line(0), None, "no choice open");
    assert_eq!(p.pending_music(), Some(&MusicLine::Cue("village".into())));
    assert_eq!(p.pending_music(), Some(&MusicLine::Cue("village".into())));
    p.take_music();
    assert_eq!(p.pending_music(), None);
    p.advance();
    assert!(p.is_choosing());
    assert_eq!(p.line(), Some(&LineId::new("t.well")), "the line answered");
    assert_eq!(p.reply_line(1), Some(&LineId::new("t.no")));
    assert_eq!(p.reply_line(2), None);
    p.choose(1);
    assert_eq!(p.line(), Some(&LineId::new("t.done")));
    p.advance();
    assert_eq!(p.line(), None);
}

/// The place named last is the one shown, through a reply's reaction, until
/// `@place none` goes back to none.
#[test]
fn the_place_lasts_until_the_next_place_line() {
    let at = |map: &str, x, y| {
        Step::Directive(Stage::Setting(PlaceLine::Map {
            map: map.into(),
            at: trpg_core::Pos::new(x, y),
            bright: None,
        }))
    };
    let battle = Step::Directive(Stage::Setting(PlaceLine::Battle {
        at: trpg_core::Pos::new(11, 5),
        bright: None,
    }));
    let mut p = play(&Scene::new(
        "s",
        vec![
            narration("Black."),
            at("test_small", 3, 6),
            narration("The green."),
            narration("Still the green."),
            Step::Choice {
                options: vec![
                    option("Go.", vec![battle.clone(), narration("The fort.")]),
                    option("Stay.", vec![battle]),
                ],
            },
            narration("After."),
            Step::Directive(Stage::Setting(PlaceLine::None)),
            narration("Black again."),
        ],
    ));
    let place = |p: &DialoguePlayer| p.current().place.cloned();
    assert_eq!(place(&p), None);
    p.advance();
    let green = Some(PlaceLine::Map {
        map: "test_small".into(),
        at: trpg_core::Pos::new(3, 6),
        bright: None,
    });
    assert_eq!(place(&p), green);
    p.advance();
    assert_eq!(place(&p), green);
    p.advance();
    // The choice is up over the line it answers, still on the green.
    assert!(p.is_choosing());
    assert_eq!(place(&p), green);
    p.choose(0);
    let fort = Some(PlaceLine::Battle {
        at: trpg_core::Pos::new(11, 5),
        bright: None,
    });
    assert_eq!(place(&p), fort);
    p.advance();
    assert_eq!(p.current().text.as_deref(), Some("After."));
    assert_eq!(place(&p), fort);
    p.advance();
    assert_eq!(p.current().text.as_deref(), Some("Black again."));
    assert_eq!(place(&p), None);
}

/// An `@opening` line is due once, for the screen to play before the text
/// box after it, and stays in force (its characters stand on the place)
/// until the next `@place` line. Skipping passes over it, still due.
#[test]
fn an_opening_is_due_once_and_lasts_until_the_place_changes() {
    let yard = Step::Directive(Stage::Setting(PlaceLine::Map {
        map: "yard".into(),
        at: trpg_core::Pos::new(1, 1),
        bright: None,
    }));
    let scene = Scene::new(
        "s",
        vec![
            narration("Black."),
            yard.clone(),
            Step::Directive(Stage::Opening("spar".into())),
            narration("The yard."),
            narration("Still the yard."),
            yard,
            narration("The yard again."),
        ],
    );
    let mut p = play(&scene);
    assert_eq!((p.take_opening(), p.current().opening), (None, None));
    p.advance();
    assert_eq!(p.current().opening, Some("spar"));
    assert_eq!(p.take_opening().as_deref(), Some("spar"));
    assert_eq!(p.take_opening(), None);
    p.advance();
    assert_eq!(p.current().opening, Some("spar"));
    assert_eq!(p.take_opening(), None);
    p.advance();
    assert_eq!(p.current().text.as_deref(), Some("The yard again."));
    assert_eq!(p.current().opening, None);
    // Skipped past, it is still due: the screen drops it.
    let mut skipped = play(&scene);
    skipped.skip_to_choice();
    assert_eq!(skipped.take_opening().as_deref(), Some("spar"));
}
