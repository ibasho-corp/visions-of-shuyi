//! Shuyi's tools on this repository (ticket 1117): the game's `frame-png`
//! and `lang-status`, the checks on the real code, and the committed font
//! atlas.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use shuyi_cli::contract::patch::{self, PatchInput, PatchOutput};
use shuyi_cli::contract::{Answer, check, clip, lint, playtest, replay, target};
use shuyi_cli::font_atlas::{ATLAS_RANGES, AtlasChars, ONE_BIT_FILE, read_font};
use shuyi_cli::frame_png::{self, Options};
use shuyi_cli::lang_status::{self, Part};
use shuyi_cli::prelude::{ImportInput, Project, decode_png, import};
use shuyi_platform::prelude::text::{CellWidths, FontAtlasDef};
use trpg_core::{Loot, RandomSkirmish};
use trpg_ui::screens::{CampScreen, TownScreen, WorldMapScreen};

use super::*;
use crate::repo_root;

fn args(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| (*s).to_string()).collect()
}

/// This repository's project.
fn project() -> Project {
    Project::load(&repo_root()).unwrap()
}

/// `frame-png`'s arguments, with the game's options.
fn parse(items: &[&str]) -> Result<Options, String> {
    frame_png::parse_args(&args(items), &OPTIONS)
}

/// Runs `frame-png` with `options`, writing under `dir`.
fn run(dir: &Path, options: &Options) -> Result<String, String> {
    frame_png::run(dir, options, &Trpg, None)
}

/// A fresh empty directory under the system temp directory.
fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("xtask-frame-png-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// Ticket 1244: `--battle` and `--scene` open the game there, one of them
/// once, and never with `--prompt`, which is the title's.
#[test]
fn the_game_opens_on_a_battle_or_a_scene() {
    let opens = |args: &[&str]| {
        let mut all = vec!["a.png"];
        all.extend(args);
        Start::of(&parse(&all).unwrap().game).map(|start| start.opens)
    };
    assert_eq!(opens(&[]), Ok(Opens::Title));
    assert_eq!(
        opens(&["--battle", "ch04"]),
        Ok(Opens::Battle("ch04".into()))
    );
    assert_eq!(opens(&["--scene", "a"]), Ok(Opens::Scene("a".into())));
    assert_eq!(
        opens(&["--story-preview", "d"]),
        Ok(Opens::Preview("d".into()))
    );
    let twice = Err("--battle, --scene and --story-preview: one of them, once".to_owned());
    assert_eq!(opens(&["--battle", "a", "--scene", "b"]), twice);
    assert_eq!(opens(&["--battle", "a", "--battle", "b"]), twice);
    assert_eq!(opens(&["--scene", "a", "--story-preview", "d"]), twice);
    assert_eq!(
        opens(&["--prompt", "--scene", "a"]),
        Err("--prompt: only at the title, not with --battle, --scene or --story-preview".into())
    );
}

/// Ticket 0764: `--preview` opens the writer's script preview on the
/// `.dlg` files of a folder, and a folder it can't read is refused.
#[test]
fn a_session_opens_the_script_preview_on_a_folder() {
    let dir = std::env::temp_dir().join(format!("xtask-preview-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("a.dlg"), "@scene a\n> Hello.\n@end\n").unwrap();
    fs::write(dir.join("notes.txt"), "not a script").unwrap();
    let layer = dlg_folder(&dir).unwrap();
    let start = Start::of(
        &parse(&["a.png", "--story-preview", &dir.to_string_lossy()])
            .unwrap()
            .game,
    );
    let mut h = harness(&start.unwrap()).unwrap();
    assert_eq!(h.top_screen(), "story_preview");
    // Ticket 0767: a `.dlg` file dropped (`--drop`) joins the folder.
    assert!(h.ctx().platform.can_drop_files());
    h.drop_file("b.dlg", b"@scene b\n> Bee.\n@end\n".to_vec());
    let preview = h.screen::<trpg_ui::story_preview::StoryPreview>();
    let scenes = preview.map(|p| p.preview().view(h.ctx()).scenes.len());
    assert_eq!(scenes, Some(2));
    let files = trpg_content::bundle::Bundle::new(vec![layer]).files_under("");
    assert_eq!(files, ["a.dlg"]);
    let refused = dlg_folder(&dir.join("gone")).err().unwrap_or_default();
    assert!(
        refused.starts_with("--story-preview: can't read"),
        "{refused}"
    );
    let _ = fs::remove_dir_all(&dir);
}

/// The battle `--battle` opens is that battle at its start, and an
/// unknown one is refused with the battles there are.
#[test]
fn a_session_opens_on_the_battle_asked_for() {
    let start = |args: &[&str]| {
        let mut all = vec!["a.png"];
        all.extend(args);
        Start::of(&parse(&all).unwrap().game).unwrap()
    };
    let h = harness(&start(&["--battle", "test"])).unwrap();
    assert_eq!(h.top_screen(), "battle");
    let battle = h.battle().unwrap().state();
    // Its own characters fill both slots, against its one brigand.
    assert_eq!((battle.turn(), battle.units().len()), (1, 2 + 1));
    let Err(unknown) = harness(&start(&["--battle", "nope"])) else {
        panic!("no battle nope");
    };
    assert!(unknown.starts_with("no battle \"nope\" in assets/battles/; the battles are: "));
    assert!(unknown.contains("test_retreat"), "{unknown}");
    let h = harness(&start(&["--scene", "test_intro"])).unwrap();
    assert_eq!(h.top_screen(), "dialogue");
}

/// Ticket 0260: `--light` reaches the battle `--battle` opens, whose look
/// is taken as it opens. The test build draws its ground as glyphs, which
/// no light shades, so this reads the open battle's look.
#[test]
fn the_light_reaches_a_battle_opened_at_once() {
    let light = |args: &[&str]| {
        let mut all = vec!["a.png", "--battle", "test"];
        all.extend(args);
        let start = Start::of(&parse(&all).unwrap().game).unwrap();
        let h = harness(&start).unwrap();
        h.map_scene().unwrap().look.light.clone()
    };
    assert_eq!(light(&["--light", "night"]), "night");
    assert_ne!(light(&[]), "night");
}

/// `bench` on the Playdate plays the game on its 50 × 15 console, each
/// frame drawn in one bit; there is no other one-bit target.
#[test]
fn the_playdate_session_plays_on_its_console() {
    let battle = [GameArg {
        flag: "--battle".into(),
        value: Some("test".into()),
    }];
    let mut session = Trpg.session_on("playdate", &battle).unwrap();
    session.idle(2);
    assert_eq!(session.frame_count(), 2);
    assert_eq!(session.screens().last().map(String::as_str), Some("battle"));
    let snapshot = session.snapshot();
    let row = snapshot.lines().next().unwrap_or_default();
    assert_eq!(row.chars().count(), 50, "{snapshot}");
    let Err(desktop) = Trpg.session_on("desktop", &battle) else {
        panic!("the desktop isn't one-bit");
    };
    assert_eq!(desktop, "desktop: the game's one-bit target is playdate");
}

/// `compare` on the test battle, as the CLI parses and runs it: the
/// battle's `field` at `a`, then at `b` (ticket 1447).
fn compare_test_battle(name: &str, field: &str, a: &str, b: &str) -> clip::CompareOutput {
    let dir = temp_dir(name);
    let input = clip::parse_compare_args(
        &args(&[
            "c.gif",
            "--file",
            "battles/test.ron",
            "--field",
            field,
            "--a",
            a,
            "--b",
            b,
            "--battle",
            "test",
            "--wait",
            "0.05",
        ]),
        &OPTIONS,
    )
    .unwrap();
    let answer = clip::compare(&Trpg, &dir, &input);
    assert!(answer.ok, "{:?}", answer.error);
    assert!(dir.join("c.gif").is_file());
    let _ = fs::remove_dir_all(&dir);
    answer.result.unwrap()
}

/// The test battle's one enemy, of `template`.
fn enemy(template: &str) -> String {
    format!(r#"[(template: "{template}", pos: (8, 3), id: "road_brigand")]"#)
}

/// A value against itself: the two halves are the same run.
#[test]
fn compare_a_value_against_itself_gives_identical_halves() {
    let output = compare_test_battle("compare-same", "pack_cap", "3", "3");
    assert!(output.same_pictures);
    assert_eq!(output.differing, 0);
    assert!(!output.numbers.is_empty(), "the battle's numbers");
}

/// The enemy at level 1 and a stronger one at level 2, on the same tile:
/// its stats differ, and the first session's edit doesn't reach the
/// second's. The battle is a test file: the edit lies over the test files.
#[test]
fn compare_two_enemies_gives_differing_stats() {
    let output = compare_test_battle(
        "compare-two",
        "enemies",
        &enemy("test_brigand"),
        &enemy("test_raider"),
    );
    let differing: Vec<&str> = output
        .numbers
        .iter()
        .filter(|row| row.differs)
        .map(|row| row.path.as_str())
        .collect();
    assert!(
        differing.iter().any(|path| path.starts_with("/units/")),
        "{:?}",
        output.numbers
    );
    assert!(
        !differing.iter().any(|path| path.ends_with("/pos/x")),
        "{differing:?}"
    );
}

/// The file to edit is named when it isn't there or isn't text, and
/// `edit`'s error is passed on, naming it too.
#[test]
fn session_edited_names_a_missing_file_a_picture_and_the_edits_error() {
    let unchanged = |text: &str| Ok(text.to_owned());
    let error = |file: &str, edit: &dyn Fn(&str) -> Result<String, String>| match Trpg
        .session_edited(&[], file, edit)
    {
        Err(e) => e,
        Ok(_) => panic!("{file}: no error"),
    };
    assert_eq!(
        error("data/nope.ron", &unchanged),
        "data/nope.ron: no such file in the game's files"
    );
    let png = trpg_content::font::ATLAS_PNG_PATH;
    assert_eq!(error(png, &unchanged), format!("{png}: not a text file"));
    let refused = |_: &str| Err("level_cap: not a field".to_owned());
    assert_eq!(
        error("data/classes.ron", &refused),
        "data/classes.ron: level_cap: not a field"
    );
}

#[test]
fn the_games_options_are_read() {
    let given = parse(&[
        "a.png",
        "--layout",
        "left",
        "--prompt",
        "--light",
        "dusk",
        "--tips",
        "--map",
        "--playdate",
    ])
    .unwrap();
    assert_eq!(
        Start::of(&given.game),
        Ok(Start {
            layout: LEFT_HANDED,
            playdate: true,
            shows: Shows::MapAlone,
            prompt: true,
            light: Some("dusk".into()),
            tips: true,
            opens: Opens::Title,
            graphics: None,
        })
    );
    let plain = Start::of(&parse(&["a.png"]).unwrap().game).unwrap();
    assert_eq!(
        (
            plain.layout,
            plain.playdate,
            plain.shows,
            plain.prompt,
            plain.light,
            plain.tips
        ),
        (RIGHT_HANDED, false, Shows::Screen, false, None, false)
    );
    let middle = parse(&["a.png", "--layout", "middle"]).unwrap();
    assert_eq!(
        Start::of(&middle.game),
        Err("--layout: right or left, not middle".into())
    );
    let unknown = [GameArg {
        flag: "--bogus".into(),
        value: None,
    }];
    assert!(Start::of(&unknown).is_err());
    assert!(parse(&["a.png", "--light"]).is_err());
    assert!(parse(&["a.png", "--bogus"]).is_err());
    // A graphics tier, by name in any case (ADR-0131).
    let graphics = |tier| Start::of(&parse(&["a.png", "--graphics", tier]).unwrap().game);
    assert_eq!(
        graphics("reduced").unwrap().graphics,
        Some(GraphicsTier::Reduced)
    );
    assert_eq!(
        graphics("Minimal").unwrap().graphics,
        Some(GraphicsTier::Minimal)
    );
    assert_eq!(
        graphics("low"),
        Err("--graphics: full, reduced or minimal, not low".into())
    );
}

/// Ticket 1314: `--graphics` shows a lesser target's tier on the PC's
/// screen, and the game's map today is the same picture at every tier:
/// nothing on it moves yet.
#[test]
fn a_picture_at_each_graphics_tier() {
    let dir = temp_dir("graphics");
    let render = |tier: &str| {
        let mut options = parse(&["t.png", "--battle", "test", "--graphics", tier]).unwrap();
        options.scale = Some(1);
        run(&dir, &options).unwrap();
        fs::read(dir.join("t.png")).unwrap()
    };
    let full = render("full");
    assert_eq!(render("reduced"), full);
    assert_eq!(render("minimal"), full);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn the_game_gives_its_options_and_notes() {
    assert_eq!(Trpg.frame_options(), &OPTIONS);
    assert_eq!(Trpg.frame_notes(), NOTES);
}

#[test]
fn the_help_names_the_games_options_and_the_bought_art() {
    let usage = frame_png::usage("cargo shuyi", &OPTIONS, NOTES);
    assert!(usage.contains("\n  --light NAME         fight every battle in this light"));
    assert!(usage.contains("\n  --layout right|left  the key layout picked before"));
    assert!(usage.ends_with("(CLAUDE.md, Bought art)."), "{usage}");
}

#[test]
fn writes_the_title_screen_and_the_same_bytes_twice() {
    let dir = temp_dir("title");
    let options = parse(&["out/title.png", "--scale", "1"]).unwrap();
    let summary = run(&dir, &options).unwrap();
    assert!(summary.starts_with("frame-png: title → "), "{summary}");
    let first = fs::read(dir.join("out/title.png")).unwrap();
    let (w, h, rgba) = decode_png(&first).unwrap();
    assert_eq!((w, h), (1280, 720));
    // Opaque in the bottom corner: the title's backdrop, at 4×, covers
    // the whole console (ticket 0267).
    let corner = 719 * 1280 * 4;
    assert_eq!(rgba[corner + 3], 255);
    // Something is drawn.
    assert!(rgba.chunks(4).any(|p| p[..3] != [0, 0, 0]));
    run(&dir, &options).unwrap();
    assert_eq!(fs::read(dir.join("out/title.png")).unwrap(), first);
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn keys_reach_the_quick_battle_map() {
    let dir = temp_dir("battle");
    let options = parse(&["b.png", "--keys", "Down f Left f", "--scale", "1"]).unwrap();
    let summary = run(&dir, &options).unwrap();
    assert!(summary.starts_with("frame-png: battle → "), "{summary}");
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_prompt_start_draws_another_title() {
    let dir = temp_dir("prompt");
    let render = |extra: &[&str]| {
        let mut all = vec!["t.png", "--scale", "1"];
        all.extend_from_slice(extra);
        run(&dir, &parse(&all).unwrap()).unwrap();
        fs::read(dir.join("t.png")).unwrap()
    };
    assert_ne!(render(&["--prompt"]), render(&[]));
    fs::remove_dir_all(&dir).unwrap();
}

/// Ticket 0455: `--tips` shows the start tip over the Quick Battle.
#[test]
fn tips_show_with_the_tips_option() {
    let dir = temp_dir("tips");
    let render = |extra: &[&str]| {
        // Quick Battle, Fight!, the objective's banner (0481), turn 1's.
        let mut all = vec!["t.png", "--keys", "Down f Left f f f", "--scale", "1"];
        all.extend_from_slice(extra);
        run(&dir, &parse(&all).unwrap()).unwrap();
        fs::read(dir.join("t.png")).unwrap()
    };
    assert_ne!(render(&["--tips"]), render(&[]));
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_light_must_be_one_of_the_lights() {
    let dir = temp_dir("light");
    let options = |light| parse(&["out.png", "--scale", "1", "--light", light]);
    let err = run(&dir, &options("midnight").unwrap()).unwrap_err();
    assert_eq!(
        err,
        "--light: no light \"midnight\"; the lights are \"dark\", \"dark_edge\", \"dawn\", \"dusk\", \"night\", \"noon\""
    );
    assert!(!dir.join("out.png").exists());
    assert!(run(&dir, &options("night").unwrap()).is_ok());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn the_scene_camera_frame_shows_the_map_in_its_window() {
    let dir = temp_dir("frame-png-backdrop");
    let mut options = parse(&["camera.png", "--keys", "F2 Up Up Up f f"]).unwrap();
    options.scale = Some(1);
    let printed = run(&dir, &options).unwrap();
    assert!(printed.contains("scene_camera"), "{printed}");
    let frame = frame_png::decode_image(&fs::read(dir.join("camera.png")).unwrap()).unwrap();
    // The middle of the window (cells 26..74 × 4..18) isn't the clear
    // colour: the map is there.
    let middle = frame.pixel(50 * 8, 11 * 16).unwrap();
    assert_ne!(middle, [0, 0, 0, 255]);
    let _ = fs::remove_dir_all(&dir);
}

/// Ticket 1032: `--playdate` draws the Playdate's screen, black and white.
#[test]
fn the_playdate_frame_is_400_by_240_in_black_and_white() {
    let dir = temp_dir("playdate");
    // The debug menu: no pictures, which are grey boxes until 1040.
    let options = parse(&["p.png", "--playdate", "--keys", "F2"]).unwrap();
    let summary = run(&dir, &options).unwrap();
    assert!(summary.contains("(400×240)"), "{summary}");
    let (w, h, rgba) = decode_png(&fs::read(dir.join("p.png")).unwrap()).unwrap();
    assert_eq!((w, h), (400, 240));
    let black = rgba.chunks(4).filter(|p| *p == [0, 0, 0, 255]).count();
    let white = rgba.chunks(4).filter(|p| *p == [255; 4]).count();
    assert_eq!(black + white, 400 * 240);
    // Mostly the white ground, and something drawn on it.
    assert!(white > black && black > 0, "{white} white, {black} black");
    let options = parse(&["p.png", "--playdate", "--scale", "2"]).unwrap();
    assert!(run(&dir, &options).unwrap().contains("(800×480)"));
    fs::remove_dir_all(&dir).unwrap();
}

/// Tickets 1039 and 1182: the engine's `--crank` step winds the
/// Playdate's crank, in order with the script's other steps: wound back
/// on the Quick Battle's map, the rewind screen, and a button pressed
/// after it is pressed there. The game's own `--then-pad`, which played
/// buttons after the script before the engine had the step, is gone.
#[test]
fn the_crank_step_in_order_with_the_buttons_opens_the_rewind_screen() {
    assert!(parse(&["r.png", "--then-pad", "East"]).is_err());
    let dir = temp_dir("crank");
    let quick = [
        "r.png",
        "--playdate",
        "--pad",
        "DpadDown East",
        "--wait",
        "0.1",
        "--pad",
        "DpadLeft East",
        "--wait",
        "0.1",
        // The objective's banner (0481), then turn 1's.
        "--pad",
        "East",
        "--wait",
        "0.1",
        "--pad",
        "East",
    ];
    let shows = |extra: &[&str]| {
        let options = parse(&[&quick[..], extra].concat()).unwrap();
        run(&dir, &options).unwrap()
    };
    assert!(shows(&[]).starts_with("frame-png: battle → "));
    assert!(shows(&["--crank", "-30"]).starts_with("frame-png: rewind → "));
    let pressed = shows(&["--crank", "-30", "--pad", "East"]);
    assert!(pressed.starts_with("frame-png: rewind → "), "{pressed}");
    fs::remove_dir_all(&dir).unwrap();
}

/// Ticket 1037: `--map` draws the battle's map alone over the whole
/// screen in the map skin: on the Playdate, its own; with no battle, an
/// error.
#[test]
fn the_map_alone_fills_the_screen() {
    let dir = temp_dir("map");
    let quick = ["m.png", "--keys", "Down f Left f f", "--map"];
    let picture = |extra: &[&str]| {
        let options = parse(&[&quick[..], extra].concat()).unwrap();
        let summary = run(&dir, &options).unwrap();
        assert!(summary.starts_with("frame-png: battle → "), "{summary}");
        decode_png(&fs::read(dir.join("m.png")).unwrap()).unwrap()
    };
    let (w, h, rgba) = picture(&["--playdate"]);
    assert_eq!((w, h), (400, 240));
    // The Quick Battle's small map in the middle of the screen, not where
    // the battle screen's PC layout puts it.
    let black = |x: usize, y: usize| rgba[(y * 400 + x) * 4] == 0;
    let column = |x| (0..240).any(|y| black(x, y));
    let left = (0..400).find(|&x| column(x)).unwrap();
    let right = (0..400).rev().find(|&x| column(x)).unwrap();
    assert!(left >= 8 && right < 392, "{left}..={right}");
    assert!(left.abs_diff(399 - right) <= 16, "{left}..={right}");
    let options = parse(&[&quick[..3], &["--playdate"][..]].concat()).unwrap();
    run(&dir, &options).unwrap();
    let (_, _, screen) = decode_png(&fs::read(dir.join("m.png")).unwrap()).unwrap();
    assert_ne!(screen, rgba);
    // The PC's map alone: the glyph skin over the whole console.
    let (w, h, _) = picture(&["--scale", "1"]);
    assert_eq!((w, h), (1280, 720));
    let options = parse(&["t.png", "--map"]).unwrap();
    let error = run(&dir, &options).unwrap_err();
    assert_eq!(error, "--map: no battle on screen (title)");
    fs::remove_dir_all(&dir).unwrap();
}

/// The game's languages and the variants of its lines.
fn lang() -> GameLang {
    Trpg.lang().unwrap()
}

/// The test pack keeps one of each on purpose (tickets 0233, 0235),
/// and translates only a little of the data and one scene.
#[test]
fn the_test_pack_has_stale_missing_and_orphaned_text() {
    let lang = lang();
    assert_eq!(lang.variants, ["m", "f"]);
    let options = lang_status::Options::default();
    let report = lang_status::report(
        &lang.lang,
        &lang.variants,
        &CellWidths::NARROW,
        "test",
        &options,
    )
    .unwrap();
    let first = report.lines().next().unwrap_or_default();
    assert!(
        first.starts_with("lang-status test (TEST, machine-made): "),
        "{first}"
    );
    assert!(first.ends_with(" missing, 2 stale, 1 orphaned"), "{first}");
    assert!(report.contains("missing:\n  title.credits\n"), "{report}");
    // A data name and a dialogue line nobody translated.
    assert!(
        report.contains("  items.iron_spear.name\n    source: \"Iron Spear\"\n"),
        "{report}"
    );
    assert!(
        report.contains("  test_36a692b7\n    source: \"Let's move.\"\n"),
        "{report}"
    );
    assert!(report.contains("stale:\n  title.continue\n"), "{report}");
    // An entry too long for its place in `en/ui.ron` (ticket 0237).
    assert!(report.contains(", 1 too long\n"), "{report}");
    assert!(
        report.contains(
            "too long:\n  results.exp\n    10 cells; the place has 3\n    text: \"EXPERIENCE\"\n"
        ),
        "{report}"
    );
    let axe = "  items.iron_axe.name\n    was: \"Old Axe\"\n    now: \"Iron Axe\"\n";
    assert!(report.contains(axe), "{report}");
    // The orphan is paired with the reworded line.
    assert!(
        report.ends_with(
            "orphaned:\n  test_00000000\n    was: \"It is always about you.\"\n    \
             text: \"IT IS ALWAYS ABOUT YOU.\"\n    nearest: test_92dc3bd5\n    \
             now: \"It's always about you.\"\n"
        ),
        "{report}"
    );
}

#[test]
fn the_test_pack_keeps_the_test_text_and_lists_a_files_lines() {
    let lang = lang();
    let report = |options: &lang_status::Options| {
        lang_status::report(
            &lang.lang,
            &lang.variants,
            &CellWidths::NARROW,
            "test",
            options,
        )
        .unwrap()
    };
    let mut dialogue_only = lang_status::Options::default();
    dialogue_only.only = Some(Part::Dialogue);
    dialogue_only.file = None;
    let dialogue = report(&dialogue_only);
    assert!(!dialogue.contains("left out"), "{dialogue}");
    assert!(
        dialogue.contains("  test_36a692b7\n    source:"),
        "{dialogue}"
    );
    // The test pack lists the test scene, and only the file asked for.
    let mut test_only = lang_status::Options::default();
    test_only.only = None;
    test_only.file = Some("test".into());
    let test = report(&test_only);
    assert!(test.contains("  test_36a692b7\n    source:"), "{test}");
    assert!(!test.contains("screen text"), "{test}");
    let lines = &lang.lang.source().lines;
    for (key, line) in lines.iter().filter(|(_, line)| line.file != "test") {
        assert!(
            !test.contains(&format!("  {key}\n    source:")),
            "{key} is from {}",
            line.file
        );
    }
}

/// The checks pass on the real code, and the title screen (ticket 0233,
/// the first one converted) has no literal left.
#[test]
fn the_checks_pass_on_this_repository() {
    let project = project();
    let keys = project.config.check_keys.as_ref().unwrap();
    let errors = shuyi_cli::check_keys::run(keys, &project.root);
    assert!(errors.is_empty(), "check-keys errors: {errors:#?}");
    let text = project.config.check_text.as_ref().unwrap();
    let (hits, errors) = shuyi_cli::check_text::run(text, &project.root);
    assert_eq!(errors, Vec::<String>::new());
    assert_eq!(hits.len(), text.max_literals);
    assert_eq!(text.max_literals, 0);
    assert_eq!(
        shuyi_cli::check_text::run_names(text, &project.root),
        Vec::<String>::new()
    );
}

/// Ticket 0138: `shuyi.ron` lists the game's three targets, at the
/// console's sizes, and `check --target all` reaches each with no problem
/// and no limit about a missing setting. The desktop's and the web's scale
/// is the game's `DEFAULT_SCALE` (ticket 1320, until engine#3242 checks it).
#[test]
fn the_project_declares_the_targets_at_the_consoles_sizes() {
    let project = project();
    let setting = |id: &str| project.config.targets[id];
    for (id, console) in [
        ("desktop", ConsoleSpec::PC),
        ("web", ConsoleSpec::PC),
        ("playdate", ConsoleSpec::PLAYDATE),
    ] {
        let (width, height) = console.px();
        let (_, cell_height) = console.cell_px();
        let found = setting(id);
        assert_eq!(
            (i32::from(found.frame.0), i32::from(found.frame.1)),
            (width, height),
            "{id}"
        );
        assert_eq!(i32::from(found.text_px), cell_height, "{id}");
    }
    let drawn =
        <trpg_ui::settings::ShuyiSettings as trpg_ui::settings::GameSettings>::DEFAULT_SCALE;
    assert_eq!(setting("desktop").scale, drawn);
    assert_eq!(setting("web").scale, drawn);
    let mut input = check::CheckInput::default();
    input.target = Some(target::ALL.to_owned());
    let answer = check::targets(&project.config, &project.root, &input, Some(&Trpg));
    assert!(answer.ok, "{:?} {:?}", answer.error, answer.result);
    let reports = answer.result.unwrap().targets;
    let reached: Vec<&str> = reports.iter().map(|r| r.target.as_str()).collect();
    assert_eq!(reached, ["desktop", "playdate", "web"]);
    assert!(reports.iter().all(|r| r.problems.is_empty()), "{reports:?}");
    let lacking: Vec<&String> = answer
        .limits
        .iter()
        .filter(|limit| limit.contains("`targets`") || limit.contains("target profile"))
        .collect();
    assert_eq!(lacking, Vec::<&String>::new());
}

/// Ticket 0140: `check --target all` checks the controls and the one-bit
/// patterns: neither is a limit.
#[test]
fn check_target_checks_the_controls_and_the_one_bit_patterns() {
    let project = project();
    let mut input = check::CheckInput::default();
    input.target = Some(target::ALL.to_owned());
    let answer = check::targets(&project.config, &project.root, &input, Some(&Trpg));
    assert!(answer.ok, "{:?} {:?}", answer.error, answer.result);
    let unchecked: Vec<&String> = answer
        .limits
        .iter()
        .filter(|limit| limit.contains("aren't checked"))
        .collect();
    assert_eq!(unchecked, Vec::<&String>::new());
}

/// Every screen is on the list once, and the controls reach the Playdate's
/// table: its required actions fit, and a chord it lacks would be found.
#[test]
fn the_controls_list_each_screen_once_and_see_a_missing_chord() {
    let screens = trpg_ui::screens::actions::every_screen();
    let names: std::collections::BTreeSet<&str> = screens.iter().map(|s| s.screen).collect();
    assert_eq!(names.len(), screens.len());
    assert!(names.contains("battle") && names.contains("title") && names.contains("options"));

    let project = project();
    let profile = target::profile(&project.config, &project.root, "playdate")
        .unwrap()
        .profile;
    let controls = Trpg.controls().unwrap().unwrap();
    assert_eq!(controls.fit(&profile), Vec::new());
    let mut lacking = profile.clone();
    lacking.input.chords.clear();
    let found = controls.fit(&lacking);
    assert!(
        found
            .iter()
            .any(|p| p.screen == Some("battle") && p.actions == ["EndTurn"]),
        "{found:?}"
    );
}

/// The map is the file the Playdate's build draws with, and what must
/// read apart does.
#[test]
fn the_one_bit_skin_reads_the_map_file() {
    use shuyi_assets::onebit::{self, Pattern};
    let skin = Trpg.one_bit("playdate").unwrap().unwrap();
    assert_eq!(onebit::check(&skin.palette, &skin.map), Vec::new());
    let fg = |role: &str| skin.map.get(role).unwrap().fg;
    assert_eq!(fg("map_player_tile"), Pattern::BLACK);
    assert_eq!(fg("black"), Pattern::WHITE);
    assert_ne!(fg("move_range"), fg("attack_range"));
    assert_eq!(skin.map.roles.len(), skin.palette.colors.len());
    assert_eq!(skin.map.distinct.len(), 2);
    assert!(
        skin.map_file.ends_with("playdate@onebit.ron"),
        "{}",
        skin.map_file
    );
    assert_eq!(
        Some(skin.map),
        trpg_content::playdate_palette::load_playdate_map().ok()
    );
}

/// Text is never dithered on the Playdate (`one_bit.rs` says why the map's
/// `text` is empty).
#[test]
fn the_text_roles_are_solid_black() {
    let skin = Trpg.one_bit("playdate").unwrap().unwrap();
    for role in ["text", "text_dim", "text_highlight"] {
        let pattern = skin.map.get(role).map(|r| r.fg);
        assert_eq!(
            pattern,
            Some(shuyi_assets::onebit::Pattern::BLACK),
            "{role}"
        );
    }
}

/// A cargo that finds nothing and keeps the commands it was given.
#[derive(Default)]
struct QuietCargo(std::cell::RefCell<Vec<String>>);

impl lint::Cargo for QuietCargo {
    fn run(&self, _root: &Path, args: &[&str]) -> Result<lint::Ran, String> {
        self.0.borrow_mut().push(args.join(" "));
        let mut ran = lint::Ran::default();
        ran.success = true;
        Ok(ran)
    }
}

/// Ticket 0138: `lint` fences `trpg-core`, with nothing left out. The
/// cargo is a fake here: CI's `cargo shuyi lint` runs the real one.
#[test]
fn lint_fences_the_rules_crate() {
    let project = project();
    assert_eq!(project.config.rules, ["trpg-core"]);
    let cargo = QuietCargo::default();
    let answer = lint::lint(&cargo, &project, &lint::LintInput::default());
    assert!(answer.ok, "{:?}", answer.result);
    assert_eq!(answer.limits, Vec::<String>::new());
    let ran = cargo.0.borrow();
    assert!(
        ran[0].starts_with("clippy --quiet -p trpg-core "),
        "{ran:?}"
    );
    assert!(ran[1].starts_with("tree -p trpg-core "), "{ran:?}");
}

/// Ticket 0138: the fence's lints have bans to read: without the rules
/// crate's `clippy.toml`, `lint` would pass having checked nothing.
#[test]
fn the_rules_crate_has_the_fences_bans() {
    let bans = fs::read_to_string(repo_root().join("crates/core/clippy.toml")).unwrap();
    for ban in [
        "std::collections::HashMap",
        "std::collections::HashSet",
        "std::time::Instant::now",
        "std::fs::read_to_string",
        "std::thread::spawn",
        "rand::random",
        "f32",
        "f64",
    ] {
        assert!(bans.contains(&format!("\"{ban}\"")), "{ban}");
    }
    let lib = fs::read_to_string(repo_root().join("crates/core/src/lib.rs")).unwrap();
    assert!(lib.contains("#![cfg_attr(not(test), deny(clippy::float_arithmetic))]"));
}

/// `shuyi.ron` names the glyphs the game's content requires.
#[test]
fn the_project_requires_the_glyphs_the_content_does() {
    let project = project();
    let atlas = project.config.font_atlas.unwrap();
    assert_eq!(atlas.required_glyphs, trpg_content::font::REQUIRED_GLYPHS);
}

/// `shuyi.ron` names the files the content does for the credits check.
#[test]
fn the_project_checks_the_credits_the_content_reads() {
    use trpg_content::bundle::{CONTENT_DISPLAY_ROOT, PRIVATE_DISPLAY_ROOT, display_path};
    let credits = project().config.private_assets.unwrap().credits.unwrap();
    assert_eq!(
        credits.file,
        display_path(trpg_content::credits::CREDITS_PATH)
    );
    // The music's credits are the content's manifest's (ticket 0160).
    assert_eq!(
        credits.audio_manifest,
        format!("{CONTENT_DISPLAY_ROOT}/{}", trpg_content::audio::AUDIO_PATH)
    );
    assert_eq!(credits.private_root, PRIVATE_DISPLAY_ROOT);
}

/// Ticket 1208: every track and audio license `export.beside` ships is on the
/// `disclosure` list, as each target names it, so a new one fails here and not
/// when a release is cut. Ticket 0911: so is every file of `voice/` (the clips,
/// their manifest and the voice tool's files beside it), when the private
/// repository's copy is here (`cargo shuyi private-assets`).
#[test]
fn the_disclosure_list_names_the_music_voices_and_licenses_a_package_ships() {
    let root = repo_root();
    let allowed = project().config.disclosure.unwrap().allowed_files;
    let mut shipped = Vec::new();
    for (folder, shipped_as) in [
        ("music", "music"),
        ("assets/audio/licenses", "audio-licenses"),
        ("voice", "voice"),
    ] {
        if folder == "voice" && !root.join(folder).is_dir() {
            continue;
        }
        files_under(&root.join(folder), shipped_as, &mut shipped);
    }
    assert!(shipped.len() > 40, "the music wasn't found: {shipped:?}");
    for path in shipped {
        let in_app = format!("Visions of Shuyi.app/Contents/Resources/{path}");
        assert!(allowed.contains(&path), "{path}");
        assert!(allowed.contains(&in_app), "{in_app}");
    }
}

/// Ticket 0914: the demo edition's packages may hold what the full game's
/// may on Windows and the web, and nothing the full game's may not; its
/// content root is the demo's list's folder; and each of its canaries is
/// in a file of the full game and in no file of the demo's bundle, so it
/// would find a later chapter that came back and never trips on Chapter 1.
#[test]
fn the_demo_edition_holds_the_full_games_files_and_its_canaries_only_the_later_chapters() {
    use trpg_content::bundle::{self, Bundle};
    if bundle::skip_without_the_game() {
        return;
    }
    let config = project().config;
    let full = config.disclosure.unwrap();
    let demo = &config.editions["demo"];
    assert!(!demo.default_features);
    assert_eq!(demo.content.as_deref(), Some("crates/content/demo"));
    assert!(repo_root().join("crates/content/demo/bundle.txt").is_file());
    let part = demo.disclosure.clone().unwrap();
    let mut desktop_and_web = full.allowed_files.clone();
    desktop_and_web.retain(|f| !f.starts_with("Visions of Shuyi.app/"));
    assert_eq!(part.allowed_files, desktop_and_web);
    for path in &full.forbidden_paths {
        assert!(part.forbidden_paths.contains(path), "{path}");
    }
    assert!(part.canaries.len() > 20, "{:?}", part.canaries);
    let texts = |b: &Bundle| -> Vec<String> {
        let paths = bundle::story_only(|| b.files_under(""));
        paths
            .iter()
            .filter_map(|p| bundle::story_only(|| b.file(p)))
            .map(String::from)
            .collect()
    };
    let whole = texts(bundle::install());
    let demo_files = texts(&Bundle::new(bundle::demo_layers()));
    for canary in part.canaries.iter().chain(&part.forbidden_paths) {
        let in_full = whole.iter().any(|t| t.contains(canary.as_str()));
        if part.canaries.contains(canary) {
            assert!(
                in_full,
                "the canary {canary} is in no file of the full game"
            );
        }
        let leaked = demo_files.iter().any(|t| t.contains(canary.as_str()));
        assert!(!leaked, "{canary} is in a file of the demo");
    }
}

/// Ticket 0771: the trial's web preview (`story-trial`) is the
/// `story-preview` program on the demo's bundle less the scripts. Its
/// pack is the demo's without them, it forbids what both forbid, and its
/// canaries, the demo's and the later cast's ids, are each in a file of
/// the full game and in no file of its bundle (the demo's but the
/// scripts).
#[test]
fn the_trial_edition_is_the_demo_less_the_scripts_with_no_later_name() {
    use trpg_content::bundle::{self, Bundle};
    let config = project().config;
    let (demo, preview) = (&config.editions["demo"], &config.editions["story-preview"]);
    let trial = &config.editions["story-trial"];
    assert_eq!(trial.content.as_deref(), Some("crates/content/story-trial"));
    let list = fs::read_to_string(repo_root().join("crates/content/story-trial/bundle.txt"));
    let list = list.unwrap();
    let rules: Vec<&str> = list
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .collect();
    assert_eq!(rules, ["dialogue/"]);
    assert_eq!(
        (trial.package.as_deref(), trial.bin.as_deref()),
        (preview.package.as_deref(), preview.bin.as_deref())
    );
    let [demo, preview, part] = [demo, preview, trial].map(|e| e.disclosure.clone().unwrap());
    assert_eq!(part.allowed_files, preview.allowed_files);
    let mut pack = demo.allowed_pack_entries.clone();
    pack.retain(|p| !p.starts_with("dialogue/"));
    assert_eq!(part.allowed_pack_entries, pack);
    for path in demo.forbidden_paths.iter().chain(&preview.forbidden_paths) {
        assert!(part.forbidden_paths.contains(path), "{path}");
    }
    for canary in demo
        .canaries
        .iter()
        .chain(&["sister".into(), "prince".into()])
    {
        assert!(part.canaries.contains(canary), "{canary}");
    }
    // The engine refuses a shorter one, which any program holds by chance.
    for canary in &part.canaries {
        assert!(canary.len() >= 6, "{canary}: under 6 bytes");
    }
    if bundle::skip_without_the_game() {
        return;
    }
    let texts = |b: &Bundle, scripts: bool| -> Vec<String> {
        let paths = bundle::story_only(|| b.files_under(""));
        paths
            .iter()
            .filter(|p| scripts || !p.starts_with("dialogue/"))
            .filter_map(|p| bundle::story_only(|| b.file(p)))
            .map(String::from)
            .collect()
    };
    let whole = texts(bundle::install(), true);
    let trial_files = texts(&Bundle::new(bundle::demo_layers()), false);
    for canary in &part.canaries {
        let in_full = whole.iter().any(|t| t.contains(canary.as_str()));
        assert!(
            in_full,
            "the canary {canary} is in no file of the full game"
        );
        let leaked = trial_files.iter().any(|t| t.contains(canary.as_str()));
        assert!(!leaked, "{canary} is in a file of the trial's preview");
    }
}

/// Every file under `dir`, at any depth, as `prefix/<path>` with `/`.
fn files_under(dir: &Path, prefix: &str, out: &mut Vec<String>) {
    for entry in fs::read_dir(dir).unwrap() {
        let entry = entry.unwrap();
        let path = format!("{prefix}/{}", entry.file_name().to_string_lossy());
        if entry.file_type().unwrap().is_dir() {
            files_under(&entry.path(), &path, out);
        } else {
            out.push(path);
        }
    }
}

/// Ticket 0909: `NOTICES.txt` carries the license text of every shipped
/// row of `THIRD_PARTY_ASSETS.md` whose text is under `assets/`, and
/// `assets/NOTICES-game.txt` credits those rows and every work of the audio
/// manifest.
#[test]
fn the_notices_name_the_games_works_and_license_texts() {
    let root = repo_root();
    let texts = project().config.notices.unwrap().texts;
    let table = fs::read_to_string(root.join("THIRD_PARTY_ASSETS.md")).unwrap();
    let listed = fs::read_to_string(root.join("assets/NOTICES-game.txt"))
        .unwrap()
        .replace("\r\n", "\n");
    let mut rows = 0;
    for row in table.lines().filter(|line| line.starts_with("| ")) {
        let cells: Vec<&str> = row.split(" | ").collect();
        let Some((_, link)) = cells.get(4).and_then(|cell| cell.split_once("](assets/")) else {
            continue;
        };
        let file = format!("assets/{}", link.trim_end_matches(')'));
        assert!(texts.contains(&file), "{file} isn't in `notices`");
        assert!(listed.contains(cells[1]), "{} isn't listed", cells[1]);
        rows += 1;
    }
    assert!(rows > 40, "the table wasn't found: {rows} rows");
    let entries: Vec<&str> = listed.split("\n\n").collect();
    let audio = trpg_content::audio::load().unwrap();
    let works = audio.credits.values();
    for work in works.filter(|work| work.license != trpg_content::audio::OWN) {
        let entry = entries
            .iter()
            .find(|entry| entry.lines().next() == Some(work.title.as_str()));
        let entry = entry.unwrap_or_else(|| panic!("{} isn't listed", work.title));
        for line in [
            format!("  Author: {}\n", work.author),
            format!("  Source: {}\n", work.source),
            format!("  License: {}", work.license),
        ] {
            assert!(entry.contains(&line), "{}: no {line}", work.title);
        }
    }
}

/// Terminus's bold face, the atlas's bold glyphs for key caps (ticket
/// 0254), relative to the repo root.
const BOLD: &str = "assets-src/fonts/ter-u16b.bdf";

/// The wide set `zhhans` and its font, Fusion Pixel 12px (ticket 0236),
/// relative to the repo root.
const WIDE: (&str, &str) = (
    "zhhans",
    "assets-src/fonts/fusion-pixel-12px-monospaced-zh_hans.bdf",
);

/// The font sources the committed atlas is built from, relative to the
/// repo root: Terminus, then our own extra glyphs (the controller
/// buttons, the building tiles).
const SOURCES: [&str; 3] = [
    "assets-src/fonts/ter-u16n.bdf",
    "assets-src/fonts/pad-shapes.bdf",
    "assets-src/fonts/tile-shapes.bdf",
];

/// The controller button shapes are our own glyphs, in the atlas next
/// to Terminus's, each 7×7 on the baseline.
#[test]
fn the_pad_shapes_are_in_the_atlas() {
    let root = repo_root();
    let shapes = read_font(&root.join(SOURCES[1])).unwrap();
    assert_eq!(shapes.glyphs.keys().collect::<String>(), "□△◯✕");
    let grid = |c: char| -> Vec<String> {
        shapes.glyphs[&c]
            .chunks(8)
            .map(|row| row.iter().map(|&on| if on { '#' } else { '.' }).collect())
            .collect()
    };
    assert_eq!(
        grid('△')[5..12],
        [
            "...#....", "...#....", "..#.#...", "..#.#...", ".#...#..", ".#...#..", "#######."
        ]
    );
    for (c, pixels) in &shapes.glyphs {
        let rows: Vec<&[bool]> = pixels.chunks(8).collect();
        let lit = |row: &&[bool]| row.iter().any(|&on| on);
        assert_eq!(rows.iter().position(lit), Some(5), "{c}");
        assert_eq!(rows.iter().rposition(lit), Some(11), "{c}");
        assert!(
            rows.iter().all(|row| !row[7]),
            "{c}: the last column is the gap"
        );
        assert!(ATLAS_RANGES.iter().any(|(lo, hi)| (lo..=hi).contains(&c)));
    }
    let atlas = fs::read_to_string(root.join("assets/fonts/atlas.ron")).unwrap();
    let atlas: FontAtlasDef = ron::from_str(&atlas).unwrap();
    assert!(shapes.glyphs.keys().all(|c| atlas.glyphs.contains_key(c)));
}

/// The house, gate and throne (ticket 0322) are each one 16×16 picture
/// over the tile's two cells: our own glyphs, the terrain's pair, in the
/// atlas.
#[test]
fn the_tile_shapes_are_the_terrains_pictures() {
    let root = repo_root();
    let shapes = read_font(&root.join(SOURCES[2])).unwrap();
    assert_eq!(shapes.glyphs.keys().collect::<String>(), "☖☗♔♕⛨⛩");
    let picture = |[left, right]: [char; 2]| -> Vec<String> {
        let half = |c: char| shapes.glyphs[&c].chunks(8).collect::<Vec<_>>();
        let (left, right) = (half(left), half(right));
        (0..16)
            .map(|y| {
                let row = left[y].iter().chain(right[y]);
                row.map(|&on| if on { '#' } else { '.' }).collect()
            })
            .collect()
    };
    let terrain = trpg_content::terrain::TerrainDef::load(None).unwrap();
    let glyphs = |id: &str| {
        let id = terrain.display.id_of(id).unwrap();
        terrain.display.get(id).unwrap().glyphs
    };
    assert_eq!(picture(glyphs("house"))[13], ".##############.");
    assert_eq!(picture(glyphs("gate"))[7], "################");
    assert_eq!(picture(glyphs("throne"))[0], "...#...##...#...");
    let atlas = fs::read_to_string(root.join("assets/fonts/atlas.ron")).unwrap();
    let atlas: FontAtlasDef = ron::from_str(&atlas).unwrap();
    for c in shapes.glyphs.keys() {
        assert!(ATLAS_RANGES.iter().any(|(lo, hi)| (lo..=hi).contains(&c)));
        assert!(atlas.glyphs.contains_key(c), "{c}");
    }
}

/// The committed atlas must be exactly what the tool produces from the
/// committed font source and the characters the game's text uses, as
/// `cargo shuyi font-atlas` keeps them (ticket 1243).
#[test]
fn committed_atlas_is_up_to_date() {
    let project = project();
    let root = &project.root;
    let rules = project.config.font_atlas.as_ref().unwrap();
    let dir = std::env::temp_dir().join(format!("xtask-atlas-check-{}", std::process::id()));
    let fonts = SOURCES.map(|source| root.join(source));
    let mut chars =
        AtlasChars::of_lang(&lang().lang, &rules.required_glyphs).with_wide(&rules.wide_glyphs);
    for (set, glyphs) in &rules.wide_set_glyphs {
        chars = chars.with_wide_set(Some(set), glyphs);
    }
    let mut options = shuyi_cli::font_atlas::RunOptions::default();
    options.rules = rules.clone();
    options.command = project.config.command().to_owned();
    options.fonts = fonts.to_vec();
    options.out_dir = dir.clone();
    options.chars = chars;
    options.bold = Some(root.join(BOLD));
    options.wides = vec![shuyi_cli::font_atlas::WideFont::new(
        Some(WIDE.0.to_owned()),
        root.join(WIDE.1),
    )];
    let msg = shuyi_cli::font_atlas::run(&options).unwrap();
    assert!(msg.starts_with("font-atlas: "));
    let read = |p: &Path| fs::read_to_string(p).unwrap().replace("\r\n", "\n");
    let rerun = "rerun `cargo shuyi font-atlas \
                 --wide zhhans=assets-src/fonts/fusion-pixel-12px-monospaced-zh_hans.bdf \
                 --bold assets-src/fonts/ter-u16b.bdf \
                 assets-src/fonts/ter-u16n.bdf assets-src/fonts/pad-shapes.bdf \
                 assets-src/fonts/tile-shapes.bdf assets/fonts`";
    assert_eq!(
        read(&dir.join("atlas.ron")),
        read(&root.join("assets/fonts/atlas.ron")),
        "assets/fonts/atlas.ron is stale: {rerun}"
    );
    let png = |p: &Path| decode_png(&fs::read(p).unwrap()).unwrap();
    assert!(
        png(&dir.join("atlas.png")) == png(&root.join("assets/fonts/atlas.png")),
        "assets/fonts/atlas.png is stale: {rerun}"
    );
    assert!(
        fs::read(dir.join(ONE_BIT_FILE)).unwrap()
            == fs::read(root.join("assets/fonts").join(ONE_BIT_FILE)).unwrap(),
        "assets/fonts/{ONE_BIT_FILE} is stale: {rerun}"
    );
    fs::remove_dir_all(&dir).unwrap();
}

/// The committed one-bit atlas has exactly the pixels of the committed
/// `atlas.png`, glyph by glyph, at the cells of `atlas.ron`: a wide
/// glyph's two halves are two cells (ticket 0236).
#[test]
fn the_one_bit_atlas_matches_the_png() {
    let fonts = repo_root().join("assets/fonts");
    let def: FontAtlasDef =
        ron::from_str(&fs::read_to_string(fonts.join("atlas.ron")).unwrap()).unwrap();
    let (width, _, rgba) = decode_png(&fs::read(fonts.join("atlas.png")).unwrap()).unwrap();
    let bits = fs::read(fonts.join(ONE_BIT_FILE)).unwrap();
    let to_usize = |v: u32| usize::try_from(v).unwrap();
    let rows = to_usize(def.cell_h);
    // Every cell up to the last: the regular glyphs, the wide sets' (two
    // each, and a row's last cell left empty before one) and the bold ones
    // (key caps, ticket 0254).
    assert_eq!(bits.len(), to_usize(def.cell_end()) * rows);
    let wide = def
        .all_wide_sets()
        .flat_map(|(_, set)| set.iter().flat_map(|(&c, &i)| [(c, i), (c, i + 1)]));
    let cells: Vec<(char, u32)> = def
        .glyphs
        .iter()
        .chain(&def.bold)
        .map(|(&c, &i)| (c, i))
        .chain(wide)
        .collect();
    assert!(
        cells.len() > def.glyphs.len() + def.bold.len(),
        "no wide glyphs"
    );
    for (c, index) in cells {
        let cell = def.cell_rect(index);
        for row in 0..cell.h {
            let byte = bits[to_usize(index) * rows + to_usize(row)];
            for col in 0..cell.w {
                let (x, y) = (cell.x + col, cell.y + row);
                let alpha = rgba[(to_usize(y) * to_usize(width) + to_usize(x)) * 4 + 3];
                let bit = byte >> (7 - col) & 1 == 1;
                assert_eq!(bit, alpha > 0, "{c:?} at ({col}, {row})");
            }
        }
    }
    // 'A' has its left stroke in the left half of its cell.
    let a = to_usize(def.glyphs[&'A']) * rows;
    assert!(bits[a..a + rows].iter().any(|&row| row & 0xf0 != 0));
}

/// Ticket 1181: the session (`cargo shuyi run`, `scene`, the MCP server's)
/// reaches the Quick Battle, reads its map scene as the Harness's
/// `map_text` and paints `frame-png`'s picture.
#[test]
fn the_session_reads_the_battles_scene_and_paints_its_frame() {
    let mut session = Trpg.session(&[]).unwrap();
    let error = session.scene().unwrap_err();
    assert!(error.contains("`title`"), "{error}");
    let script = Script::new(vec![frame_png::Step::Keys("Down f Left f".into())]);
    session.play(&script).unwrap();
    let scene = session.scene().unwrap();
    assert_eq!(
        (scene.screen.as_str(), scene.kind.as_str()),
        ("battle", "grid map")
    );
    let mut h = harness(&Start::of(&[]).unwrap()).unwrap();
    script.play(&mut h);
    assert_ne!(scene.text, "");
    assert_eq!(scene.text, h.map_text());
    let units = scene.data["units"].as_array();
    assert!(units.is_some_and(|u| !u.is_empty()), "{}", scene.data);
    let picture = session.picture(Some(1)).unwrap();
    let shot = frame(&Start::of(&[]).unwrap(), &script, Some(1)).unwrap();
    assert_eq!((picture.width, picture.height), (1280, 720));
    assert_eq!(picture, shot.image);
}

/// Ticket 1530: the battle's scene lists the battles of the game's story
/// (the ship bar's `levels`): one a chapter of the content's, and none of
/// the test chapters', the Quick Battle it plays among them.
#[test]
fn the_battle_s_scene_lists_the_story_battles_and_no_test_one() {
    let mut h = harness(&Start::of(&[]).unwrap()).unwrap();
    Script::new(vec![frame_png::Step::Keys("Down f Left f".into())]).play(&mut h);
    let scene = super::scene::scene(&h).unwrap();
    let listed: Vec<&str> = scene.data["story_battles"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(serde_json::Value::as_str)
        .collect();
    let stems = |dir: &str| -> Vec<String> {
        fs::read_dir(repo_root().join(dir)).map_or_else(
            |_| Vec::new(),
            |files| {
                let names = files.filter_map(|f| f.ok()?.file_name().into_string().ok());
                names
                    .filter_map(|n| Some(n.strip_suffix(".ron")?.to_owned()))
                    .collect()
            },
        )
    };
    let chapters = &h.ctx().game.content.chapters;
    let tests = stems("assets-test/chapters");
    assert!(tests.contains(&"quick".to_owned()), "{tests:?}");
    for test in &tests {
        let battle = chapters[test].battle.as_str();
        assert!(!listed.contains(&battle), "{battle} in {listed:?}");
    }
    let story = stems("assets-private/content/chapters");
    let mut want: Vec<_> = story.iter().map(|c| chapters[c].battle.as_str()).collect();
    let mut got = listed.clone();
    want.sort_unstable();
    got.sort_unstable();
    assert_eq!(got, want);
}

/// Keys pressed in `session`, one frame each.
fn press(session: &mut dyn Session, keys: &str) {
    session
        .play(&Script::new(vec![frame_png::Step::Keys(keys.into())]))
        .unwrap();
}

/// The debug menu's "Test world map" (1007): its chapter's title card,
/// then the map, the army in Millbrook (a town with an Armory and a
/// Vendor) with 2 000 gold.
const TO_THE_TEST_WORLD_MAP: &str = "F2 Up Up Up Up Up f f";

/// Ticket 1202: the session reads the world map, a town's list of its
/// shops while the map is still on top, the shop chosen, a deal made in
/// it, and Camp over the map, each the top screen's own data and never
/// the map's stale copy below it. Reading changes nothing.
#[test]
fn the_session_reads_the_world_map_a_towns_shops_and_camp() {
    let mut session = Trpg.session(&[]).unwrap();
    press(&mut *session, TO_THE_TEST_WORLD_MAP);
    let map = session.scene().unwrap();
    assert_eq!(
        (map.screen.as_str(), map.kind.as_str()),
        ("world_map", "world map"),
        "{}",
        map.data
    );
    assert_eq!(map.data["map"], "test_world");
    assert_eq!(
        (&map.data["army"], &map.data["cursor"]),
        (&"home".into(), &"home".into())
    );
    assert_eq!(map.data["open"], serde_json::Value::Null);
    assert_eq!(map.data["gold"], 2000);
    let places = map.data["places"].as_array().unwrap();
    let home = places.iter().find(|p| p["id"] == "home").unwrap();
    assert_eq!(home["kind"], "town");
    assert_eq!(home["name"], "Millbrook");
    // Shown places only: the hidden chapel isn't one before Stone Mill.
    assert!(places.iter().all(|p| p["id"] != "chapel"), "{places:?}");
    let roads = map.data["roads"].as_array().unwrap();
    assert!(roads.contains(&serde_json::json!(["home", "cross"])));
    assert!(map.text.contains("army home"), "{}", map.text);
    // Reading again changes nothing, and runs no frame.
    let frames = session.frame_count();
    assert_eq!(session.scene().unwrap(), map);
    assert_eq!(session.frame_count(), frames);

    // Confirm on Millbrook: its two shops listed over the map, the map
    // still on top, then the cursor on the Vendor.
    press(&mut *session, "f Down");
    let chooser = session.scene().unwrap();
    assert_eq!(chooser.kind, "world map");
    assert_eq!(chooser.screen, "world_map");
    let open = &chooser.data["open"];
    assert_eq!(open["list"], "town");
    assert_eq!(open["town"], "home");
    assert_eq!(open["shops"], serde_json::json!(["Armoury", "Vendor"]));
    assert_eq!(open["focus"], 1);
    assert_eq!(open["title"], "Millbrook");
    let stack = chooser.data["stack"].as_array().unwrap();
    assert!(!stack.contains(&TownScreen::NAME.into()), "{stack:?}");

    // The Vendor: the shop's own scene; a potion bought shows at once.
    press(&mut *session, "f");
    let shop = session.scene().unwrap();
    assert_eq!(
        (shop.screen.as_str(), shop.kind.as_str()),
        ("town_shop", "town shop")
    );
    let data = &shop.data;
    assert_eq!(
        (&data["town"], &data["shop"]),
        (&"home".into(), &"Vendor".into())
    );
    assert_eq!(
        (&data["shop_index"], &data["tab"]),
        (&1.into(), &"buy".into())
    );
    assert_eq!(data["deals"][0]["item"], "potion");
    assert_eq!((&data["focus"], &data["gold"]), (&0.into(), &2000.into()));
    press(&mut *session, "f");
    let bought = session.scene().unwrap().data;
    assert_eq!(bought["gold"], 1700);
    assert_ne!(bought["stock"], data["stock"], "the potion in the stock");
    // Back on the map: its campaign has the shop's now.
    press(&mut *session, "d");
    let back = session.scene().unwrap();
    assert_eq!(
        (back.kind.as_str(), &back.data["gold"]),
        ("world map", &1700.into())
    );
    assert_eq!(back.data["open"], serde_json::Value::Null);

    // The menu, then Camp over the map: Camp's scene, not the map's.
    press(&mut *session, "d");
    let menu = &session.scene().unwrap().data["open"];
    assert_eq!((&menu["list"], &menu["focus"]), (&"menu".into(), &0.into()));
    assert_eq!(menu["rows"].as_array().map(Vec::len), Some(3));
    press(&mut *session, "Down f");
    let camp = session.scene().unwrap();
    assert_eq!((camp.screen.as_str(), camp.kind.as_str()), ("camp", "camp"));
    assert_eq!(
        camp.data["stack"].as_array().unwrap().last(),
        Some(&"camp".into())
    );
    assert_eq!(camp.data["section"], "supports");
    assert_eq!(camp.data["focus"], "sections");
    press(&mut *session, "Down");
    assert_eq!(session.scene().unwrap().data["section"], "events");
}

/// The 1008 test of saved groups' random group (`trpg-content`'s
/// `skirmish` tests): the meadow's battle at Stone Mill, won.
fn random_group() -> RandomSkirmish {
    RandomSkirmish {
        battle: "test_random_meadow".into(),
        level: 4,
        size: 4,
        seed: 42,
        reward: Some(Loot::Gold(100)),
    }
}

/// Ticket 1452: a delve's place reads as `delve`. The test world map's
/// Old Mine (`mine`) shows once its flag is set, here in a save made at
/// Millbrook and loaded again.
#[test]
fn the_scene_names_a_delve_place() {
    let mut h = harness(&Start::of(&[]).unwrap()).unwrap();
    h.keys(TO_THE_TEST_WORLD_MAP);
    h.keys("d f f");
    assert_eq!(h.top_screen(), "world_map");
    let key = trpg_ui::save::slot_key(1);
    let storage = &mut h.ctx_mut().storage;
    let mut save = trpg_ui::save::read(storage, &key).unwrap().unwrap();
    save.campaign.flags.insert("test_delve".into(), true);
    trpg_ui::save::write(storage, &key, &save).unwrap();

    let mut h = trpg_ui::harness::Harness::with_storage(h.into_storage());
    h.keys("Down f f");
    assert_eq!(h.top_screen(), "world_map");
    let scene = super::scene::scene(&h).unwrap();
    let places = scene.data["places"].as_array().unwrap();
    let mine = places.iter().find(|p| p["id"] == "mine");
    assert_eq!(
        mine.map(|p| &p["kind"]),
        Some(&"delve".into()),
        "{places:?}"
    );
}

/// The campaign as the world map on `h` has it.
fn map_campaign(h: &Core) -> trpg_core::Campaign {
    let map = h.screen::<WorldMapScreen>().unwrap();
    map.campaign().clone()
}

/// Ticket 1202: the world map's scene says what its campaign holds:
/// before a save, and after it loads again with a random group saved in
/// it; Camp's scene says what Camp's view shows. Reading leaves the
/// campaign (its random numbers too) and the frame as they were.
#[test]
fn the_world_maps_scene_agrees_with_its_campaign_across_a_reload() {
    let mut h = harness(&Start::of(&[]).unwrap()).unwrap();
    h.keys(TO_THE_TEST_WORLD_MAP);
    // Travel to the crossroads (the next place but one in the map's
    // order), then save there, in the first slot.
    h.keys("s s f").wait(2.0);
    let before = map_campaign(&h);
    let snapshot = h.snapshot();
    let scene = super::scene::scene(&h).unwrap();
    assert_eq!(super::scene::scene(&h).unwrap(), scene);
    assert_eq!(map_campaign(&h), before);
    assert_eq!(h.snapshot(), snapshot);
    let world = before.world.clone().unwrap();
    assert_eq!(world.at, "cross");
    assert_eq!(
        (&scene.data["army"], &scene.data["at"]),
        (&"cross".into(), &"cross".into())
    );
    assert_eq!(scene.data["gold"], before.gold);
    h.keys("d f f");
    assert_eq!(h.top_screen(), "world_map");

    // A random group of 1008 put in the save, at Stone Mill won.
    let key = trpg_ui::save::slot_key(1);
    let storage = &mut h.ctx_mut().storage;
    let mut save = trpg_ui::save::read(storage, &key).unwrap().unwrap();
    // As the map had it (the save adds the playtime).
    let saved = (
        &save.campaign.world,
        save.campaign.gold,
        &save.campaign.stock,
    );
    assert_eq!(saved, (&before.world, before.gold, &before.stock));
    let world = save.campaign.world.as_mut().unwrap();
    world.cleared.insert("ford".into());
    world.skirmishes.insert("ford".into(), random_group());
    trpg_ui::save::write(storage, &key, &save).unwrap();

    // Load it: Load Game, the slot.
    let mut h = trpg_ui::harness::Harness::with_storage(h.into_storage());
    h.keys("Down f f");
    assert_eq!(h.top_screen(), "world_map");
    let loaded = map_campaign(&h);
    assert_eq!(loaded.world, save.campaign.world);
    let scene = super::scene::scene(&h).unwrap();
    let group = &scene.data["random_groups"]["ford"];
    assert_eq!(group, &serde_json::to_value(random_group()).unwrap());
    assert_eq!((&group["level"], &group["seed"]), (&4.into(), &42.into()));
    let places = scene.data["places"].as_array().unwrap();
    let ford = places.iter().find(|p| p["id"] == "ford").unwrap();
    assert_eq!(
        (&ford["cleared"], &ford["open"]),
        (&true.into(), &true.into())
    );
    assert_eq!(scene.data["army"], "cross");
    assert_eq!(scene.data["gold"], loaded.gold);
    for _ in 0..3 {
        assert_eq!(super::scene::scene(&h).unwrap(), scene);
    }
    assert_eq!(map_campaign(&h), loaded);

    // Camp, from the map's menu: its rows and focus as its view has them.
    h.keys("d Down f Down");
    let camp_screen = h.screen::<CampScreen>().unwrap();
    let view = camp_screen.view(h.game().ctx());
    let camp = super::scene::scene(&h).unwrap();
    assert_eq!(camp.kind, "camp");
    assert_eq!(camp.data["section"], "events");
    assert_eq!(camp.data["focus"], "sections");
    assert_eq!(camp.data["list"], view.list_title);
    let rows = view.list.map_or(0, |l| l.items.len());
    assert_eq!(camp.data["rows"].as_array().map(Vec::len), Some(rows));
    assert_eq!(camp_screen.rows().len(), rows);
}

/// Ticket 1202: a screen with no scene names itself, over the map too,
/// unless a screen below it has one (Options over the map: the map's).
#[test]
fn a_screen_with_no_scene_says_so() {
    let mut h = harness(&Start::of(&[]).unwrap()).unwrap();
    let error = super::scene::scene(&h).unwrap_err();
    assert!(error.contains("the top screen is `title`"), "{error}");
    h.keys("F2");
    let error = super::scene::scene(&h).unwrap_err();
    assert!(error.contains("`debug_menu`"), "{error}");
    h.keys("Up Up Up Up Up f f d Down Down f");
    let scene = super::scene::scene(&h).unwrap();
    assert_eq!(
        (scene.screen.as_str(), scene.kind.as_str()),
        ("options", "world map")
    );
}

/// Ticket 1210: `run --session` plays a kept record from the game's real
/// start to its last frame, and reads the battle it ends in.
#[test]
fn a_session_record_plays_from_the_real_start() {
    let path = repo_root().join("crates/ui/tests/it/sessions/quick_battle.session.ron");
    let text = fs::read_to_string(path).unwrap();
    let record = SessionRecord::from_ron(&text).unwrap();
    let mut session = Trpg.session_from(&record, Stamps::Check).unwrap();
    let played = session.play_record().unwrap();
    assert_eq!(played.first_difference, None);
    assert_eq!(played.frames as usize, record.frames.len());
    assert_eq!(session.scene().unwrap().screen, "battle");
}

/// Ticket 1193: `check` (the MCP server's) passes on the game's content,
/// its text checked against the font atlas too (ticket 1243).
#[test]
fn check_passes_on_the_content() {
    let answer = check::check(&Trpg, &check::CheckInput::default());
    let errors = answer.result.as_ref().map(|r| r.errors.clone());
    assert!(answer.ok, "{:?} {errors:?}", answer.error);
    assert_eq!(errors, Some(Vec::new()));
    assert_eq!(answer.limits, Vec::<String>::new());
}

/// Ticket 1193: a broken file is an error of `check`, with its file and
/// line.
#[test]
fn check_finds_a_broken_file_by_file_and_line() {
    static BROKEN: &[(&str, &[u8])] = &[("data/ai.ron", b"(\n  oops\n")];
    let mut layers = vec![trpg_content::bundle::Layer::table("assets", BROKEN)];
    layers.extend(trpg_content::bundle::layers());
    let bundle = Box::leak(Box::new(trpg_content::bundle::Bundle::new(layers)));
    let answer = trpg_content::bundle::reading(bundle, || {
        check::check(&Trpg, &check::CheckInput::default())
    });
    assert!(!answer.ok);
    let errors = answer.result.unwrap().errors;
    let ai = errors.iter().find(|e| e.file == "assets/data/ai.ron");
    assert!(ai.is_some_and(|e| e.line.is_some()), "{errors:?}");
}

/// Ticket 1243: a test pack line with a character the font atlas can't
/// draw fails `check`, naming the character on the pack's file (as the
/// engine names it, from the language's folder).
#[test]
fn check_finds_a_character_the_atlas_cant_draw() {
    const UI: &str = "lang/test/ui.ron";
    let ui = fs::read_to_string(repo_root().join("assets-test").join(UI)).unwrap();
    let snowman = ui.replace("text: \"NEW GAME\"", "text: \"NEW GAME \u{2603}\"");
    assert_ne!(snowman, ui);
    let bytes: &'static [u8] = Box::leak(snowman.into_boxed_str()).as_bytes();
    let files: &'static [(&str, &[u8])] = Box::leak(Box::new([(UI, bytes)]));
    let mut layers = vec![trpg_content::bundle::Layer::table("assets-test", files).test()];
    layers.extend(trpg_content::bundle::layers());
    let bundle = Box::leak(Box::new(trpg_content::bundle::Bundle::new(layers)));
    let answer = trpg_content::bundle::reading(bundle, || {
        check::check(&Trpg, &check::CheckInput::default())
    });
    assert!(!answer.ok);
    let errors = answer.result.unwrap().errors;
    let named = errors
        .iter()
        .any(|e| e.file == "test/ui.ron" && e.message.contains('\u{2603}'));
    assert!(named, "{errors:?}");
}

/// `playtest` as a plain bot run of the story's first battle: `tries`
/// tries from seed 1, no history kept.
fn bot_run(tries: u32) -> playtest::PlaytestOutput {
    let content = trpg_content::load_embedded().unwrap();
    let chapter = &content.chapters[&content.new_game.first_chapter];
    let mut input = playtest::PlaytestInput::default();
    input.stage = Some(chapter.battle.clone());
    input.tries = Some(tries);
    input.seed = Some(1);
    input.no_history = true;
    let answer = playtest::playtest(&Trpg, &input);
    assert!(answer.ok, "{:?}", answer.error);
    answer.result.unwrap().remove(0)
}

/// Ticket 1193: the bot run plays as many games as asked, each with a
/// record (since engine 2544, as `playtest` with no checks).
#[test]
fn bots_play_three_games_with_records() {
    let output = bot_run(3);
    let [baseline] = &output.entrants[..] else {
        panic!("one entrant: {:?}", output.entrants)
    };
    assert_eq!(baseline.outcomes.values().sum::<u32>(), 3);
    let seeds: Vec<u64> = baseline.tries.iter().map(|t| t.seed).collect();
    assert_eq!(seeds, [1, 2, 3]);
    assert!(baseline.tries.iter().all(|t| t.record.is_some()));
    assert!(
        baseline.measures.contains_key("won"),
        "{:?}",
        baseline.measures
    );
    assert_eq!(
        output.report.checks.len(),
        0,
        "no checks: {:?}",
        output.report.checks
    );
}

/// Ticket 1193: a record the bots wrote replays to the same hashes twice,
/// and to the play's own end.
#[test]
fn a_bots_record_replays_the_same_twice() {
    let output = bot_run(1);
    let kept = output.entrants[0].tries[0].clone();
    let tried = output.report.entrants[0].tries[0].clone();
    let dir = std::env::temp_dir().join(format!("xtask-replay-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("play.ron"), kept.record.unwrap()).unwrap();
    let answer = replay::replay(&Trpg, &dir, &replay::ReplayInput::new("play.ron"));
    let _ = fs::remove_dir_all(&dir);
    assert!(answer.ok, "{:?} {:?}", answer.error, answer.limits);
    let output = answer.result.unwrap();
    let [first, second] = &output.runs[..] else {
        panic!("two runs: {output:?}")
    };
    assert_eq!(first, second);
    assert_eq!(
        first.steps.len(),
        usize::try_from(kept.commands).unwrap() + 1
    );
    let refused = first.steps.iter().filter(|s| s.refused.is_some()).count();
    assert_eq!(refused, 0);
    assert_eq!(first.outcome, tried.outcome);
}

/// Acceptance (1245): the battle record a crash report holds replays from
/// the battle's first state to where it crashed: the commands applied, then
/// the one the rules were applying.
#[test]
fn a_crash_record_replays_to_the_crash() {
    use trpg_ui::crash::{BattleRecord, crash_record};
    use trpg_ui::harness::Harness;

    let mut h = Harness::with_layout(trpg_ui::input::RIGHT_HANDED);
    // Quick Battle, then Preparations: Left wraps to `Fight!`; Confirm
    // closes the turn's banner. The lord moves one tile right and waits.
    h.keys("Down f Left f f f");
    h.keys("f Right f").wait(1.0).keys("f").wait(1.0);
    let text = crash_record(h.game()).unwrap();
    let mut record: BattleRecord = ron::from_str(&text).unwrap();
    let applied = record.history.len();
    assert!(applied > 0, "no command applied");
    let dir = std::env::temp_dir().join(format!("xtask-crash-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("crash.ron"), &text).unwrap();
    // As if the rules hadn't returned from ending the phase.
    record.applying = Some(trpg_core::Command::EndPhase);
    fs::write(dir.join("applying.ron"), ron::to_string(&record).unwrap()).unwrap();
    let crashed = replay::replay(&Trpg, &dir, &replay::ReplayInput::new("crash.ron"));
    let applying = replay::replay(&Trpg, &dir, &replay::ReplayInput::new("applying.ron"));
    let _ = fs::remove_dir_all(&dir);
    assert!(crashed.ok, "{:?} {:?}", crashed.error, crashed.limits);
    let run = &crashed.result.unwrap().runs[0];
    assert_eq!(run.steps.len(), applied + 1);
    assert!(run.steps.iter().all(|s| s.refused.is_none()), "{run:?}");
    let last = run.steps.last().map(|s| s.hash.clone());
    assert_eq!(last, h.game().state_hash().map(|hash| hash.to_string()));
    assert!(applying.ok, "{:?}", applying.error);
    let run = &applying.result.unwrap().runs[0];
    assert_eq!(run.steps.len(), applied + 2);
    assert!(run.steps.iter().all(|s| s.refused.is_none()), "{run:?}");
}

/// Acceptance (1393): a crash report holding the game's battle record, as
/// the game writes it, replays with `replay --crash` to its end: no copy
/// of the record into a file of its own, `ok` true, nothing replayed
/// beside the reported panic.
#[test]
fn a_crash_report_replays_with_replay_crash() {
    use shuyi_platform::crash::CrashReport;
    use trpg_ui::crash::{BattleRecord, crash_record};
    use trpg_ui::harness::Harness;

    let mut h = Harness::with_layout(trpg_ui::input::RIGHT_HANDED);
    // Quick Battle, then Preparations: Left wraps to `Fight!`; Confirm
    // closes the turn's banner. The lord moves one tile right and waits.
    h.keys("Down f Left f f f");
    h.keys("f Right f").wait(1.0).keys("f").wait(1.0);
    let text = crash_record(h.game()).unwrap();
    let applied = ron::from_str::<BattleRecord>(&text).unwrap().history.len();
    assert!(applied > 0, "no command applied");
    // The report the engine's hook writes (`config.crash` in `crates/app`),
    // with the game's record from `Start::crash_record`.
    let mut report = CrashReport::new(1, "index out of bounds");
    report.location = Some("crates/core/src/battle.rs:1:1".to_owned());
    report.set_record(Some(text));
    let dir = std::env::temp_dir().join(format!("xtask-crash-report-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("crash-1.ron"), report.to_text()).unwrap();
    let mut input = replay::ReplayInput::new("crash-1.ron");
    input.crash = true;
    let answer = replay::replay(&Trpg, &dir, &input);
    let _ = fs::remove_dir_all(&dir);
    assert!(answer.ok, "{:?} {:?}", answer.error, answer.limits);
    let output = answer.result.unwrap();
    let [run] = &output.runs[..] else {
        panic!("one run: {output:?}")
    };
    assert_eq!(run.steps.len(), applied + 1);
    assert!(run.steps.iter().all(|s| s.refused.is_none()), "{run:?}");
    let crash = output.crash.unwrap();
    assert_eq!(crash.reported.message, "index out of bounds");
    assert_eq!((crash.replayed, crash.step), (None, None));
}

/// Ticket 1193: a record that isn't the game's is an error naming it.
#[test]
fn replay_refuses_a_record_that_isnt_one() {
    let record = Record {
        file: "x.ron".to_owned(),
        text: "(version: 9, battle: \"ch01\", mode: Classic, seed: 0, commands: [])".to_owned(),
    };
    let error = Trpg.replay(&record).unwrap_err();
    assert!(error.starts_with("x.ron: a record of version 9"), "{error}");
}

// engine-friction: engine#3091, moves (game 1227 deletes it)
/// Ticket 1200: the game's copy of the Playdate's profile says what the
/// engine's says, at the pin.
#[test]
fn the_playdates_facts_are_the_engines() {
    let facts = trpg_ui::platform::playdate_facts().unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(facts, engine_facts("playdate"));
}

/// Ticket 1314 (ADR-0131): the PC and the web show every moving look, the
/// Playdate its stills. No target is `Minimal` yet.
// TODO(gba): a `gba` target at `Minimal` once the game builds one
// (engine#3022 measures a GBA); nothing ships there today.
#[test]
fn each_target_has_its_graphics_tier() {
    for id in ["desktop", "web"] {
        assert_eq!(engine_facts(id).graphics, GraphicsTier::Full, "{id}");
    }
    let playdate = trpg_ui::platform::playdate_facts().unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(playdate.graphics, GraphicsTier::Reduced);
}

/// The facts of the engine's profile `id`.
fn engine_facts(id: &str) -> trpg_ui::PlatformFacts {
    let profiles = target::engine_profiles().unwrap_or_else(|e| panic!("{e:?}"));
    trpg_ui::PlatformFacts::from_profile(&profiles[id].profile)
}

/// Ticket 1200: each target's title and Options, by the engine's profiles:
/// a Quit only on the desktop, a Fullscreen row except on the Playdate.
#[test]
fn the_title_and_options_follow_the_targets_facts() {
    use trpg_ui::screens::TitleScreen;
    use trpg_ui::screens::options::{Row, shown_rows};
    for (id, quit, fullscreen) in [
        ("desktop", true, true),
        ("web", false, true),
        ("playdate", false, false),
    ] {
        let facts = engine_facts(id);
        let h = Harness::with_layout_and(RIGHT_HANDED, |c| c.platform = facts);
        let ctx = h.game().ctx();
        let view = h
            .game()
            .screen::<TitleScreen>()
            .unwrap_or_else(|| panic!("no title screen"))
            .view(ctx);
        let menu = view.menu.unwrap_or_else(|| panic!("no menu"));
        let has_quit = menu.items.iter().any(|i| ctx.label(&i.label) == "Quit");
        assert_eq!(has_quit, quit, "{id}: Quit");
        let has_row = shown_rows(ctx).contains(&Row::Fullscreen);
        assert_eq!(has_row, fullscreen, "{id}: Fullscreen");
    }
}

/// What a test reads of a `bench/*.bench.ron` scenario: how it starts and
/// what it plays (the engine's own reader is the engine's).
#[derive(serde::Deserialize)]
struct BenchScenario {
    #[serde(default)]
    start: Vec<GameArg>,
    #[serde(default)]
    script: frame_png::Script,
    #[serde(default)]
    frames: u32,
}

/// `scenario` of `bench/` played on the colour targets' session or, with
/// `playdate`, the Playdate's, as `cargo shuyi bench` plays it.
fn bench_played(scenario: &str, playdate: bool) -> Box<dyn Session> {
    let path = crate::repo_root().join(format!("bench/{scenario}.bench.ron"));
    let text = fs::read_to_string(&path).unwrap();
    // As the engine reads a scenario: a value's `Some` is implied.
    let options =
        ron::Options::default().with_default_extension(ron::extensions::Extensions::IMPLICIT_SOME);
    let bench: BenchScenario = options
        .from_str(&text)
        .unwrap_or_else(|e| panic!("{scenario}: {e}"));
    let mut session = if playdate {
        Trpg.session_on("playdate", &bench.start).unwrap()
    } else {
        Trpg.session(&bench.start).unwrap()
    };
    session.play(&bench.script).unwrap();
    session.idle(bench.frames);
    session
}

/// `scenario` of `bench/` as [`bench_played`] plays it, counting the
/// texts parsed (`Message::parse`, the engine's `parse-count` feature):
/// those of its load and first frame, then those of its frames after.
fn bench_parses(scenario: &str, playdate: bool) -> (usize, usize) {
    use shuyi_assets::message::parse_count;
    let path = crate::repo_root().join(format!("bench/{scenario}.bench.ron"));
    let text = fs::read_to_string(&path).unwrap();
    let options =
        ron::Options::default().with_default_extension(ron::extensions::Extensions::IMPLICIT_SOME);
    let bench: BenchScenario = options.from_str(&text).unwrap();
    parse_count::take();
    let mut session = if playdate {
        Trpg.session_on("playdate", &bench.start).unwrap()
    } else {
        Trpg.session(&bench.start).unwrap()
    };
    session.idle(1);
    let load = parse_count::take();
    session.play(&bench.script).unwrap();
    session.idle(bench.frames);
    (load, parse_count::take())
}

/// Ticket 1299: after the load, no frame of a bench scenario parses a
/// text, on the colour targets or the Playdate: every fill reads the form
/// its language kept at load, or a text with no message in it. A test of
/// the content (ADR-0118 (a)): the scenarios play the game's own battles.
#[test]
fn no_bench_frame_parses_a_text_after_the_load() {
    if trpg_content::bundle::skip_without_the_game() {
        return;
    }
    let scenarios = [
        "battle-idle",
        "battle-attack",
        "battle-enemy-turn",
        "battle-cursor-sweep",
        "options-menu",
        "dialogue-portrait",
    ];
    for playdate in [false, true] {
        for scenario in scenarios {
            let (load, frames) = bench_parses(scenario, playdate);
            // The count is live: the load parses the languages' messages.
            assert!(
                load > 1000,
                "{scenario} (playdate {playdate}): {load} at load"
            );
            assert_eq!(frames, 0, "{scenario} (playdate {playdate})");
        }
    }
}

/// The battle's units in `session`, as the scene's data gives them.
fn bench_units(session: &dyn Session) -> Vec<serde_json::Value> {
    let scene = session.scene().unwrap();
    scene.data["units"].as_array().unwrap().clone()
}

/// The unit playing `character`.
fn unit_of<'a>(units: &'a [serde_json::Value], character: &str) -> &'a serde_json::Value {
    let found = units.iter().find(|u| u["character"] == character);
    found.unwrap_or_else(|| panic!("no {character}"))
}

/// Ticket 1244: each scenario plays what it says, on the colour targets
/// and on the Playdate, its actions pressed by its keys or its buttons.
/// A test of the content (ADR-0118 (a)): the scenarios play the game's
/// own battles and scenes.
#[test]
fn the_bench_scenarios_play_what_they_say() {
    if trpg_content::bundle::skip_without_the_game() {
        return;
    }
    for playdate in [false, true] {
        let on = if playdate { "playdate" } else { "desktop" };
        let session = bench_played("battle-idle", playdate);
        assert_eq!(bench_units(&*session).len(), 7 + 15, "{on}");
        // The attack: the rider on the bridge, having fought the swordsman.
        let session = bench_played("battle-attack", playdate);
        let units = bench_units(&*session);
        let rider = unit_of(&units, "sergeant");
        assert_eq!(rider["pos"], serde_json::json!({"x": 14, "y": 10}), "{on}");
        assert_eq!(rider["acted"], true, "{on}");
        assert!(
            rider["weapon_exp"]["Spear"].as_u64() > Some(0),
            "{on}: {rider}"
        );
        // The enemy's turn, still going when it ends, five of them moved.
        let start = bench_units(&*bench_played("battle-idle", playdate));
        let session = bench_played("battle-enemy-turn", playdate);
        let scene = session.scene().unwrap();
        assert_eq!(scene.data["phase"], "Enemy", "{on}");
        let moved = bench_units(&*session)
            .iter()
            .filter(|u| u["faction"] == "Enemy" && !start.contains(u))
            .count();
        assert!(moved >= 5, "{on}: {moved} moved");
        // The cursor swept the map round to the lead's row, a tile left
        // of the lead: the right edge stopped it a tile early.
        let session = bench_played("battle-cursor-sweep", playdate);
        assert!(
            session.scene().unwrap().text.contains("cursor (9,12)"),
            "{on}"
        );
        // The danger zone shown (1504): its tiles marked `d` in the map.
        let session = bench_played("battle-danger-zone", playdate);
        assert!(session.scene().unwrap().text.contains("+d"), "{on}");
        let options = bench_played("options-menu", playdate);
        assert_eq!(
            options.screens().last().map(String::as_str),
            Some("options"),
            "{on}"
        );
        let dialogue = bench_played("dialogue-portrait", playdate);
        assert_eq!(
            dialogue.screens().last().map(String::as_str),
            Some("dialogue"),
            "{on}"
        );
    }
}

/// Ticket 1265: the pack a release export ships beside the program holds
/// every file the embedded bundle of `assets/` and the content holds, with
/// the same bytes, and nothing else; and it opens with the stamp the
/// packed build asks for.
#[test]
fn the_baked_pack_holds_every_file_of_the_embedded_bundle_with_the_same_bytes() {
    use shuyi_assets::pack::Pack;
    use trpg_content::bundle::{self, Bundle, PACK_STAMP};
    let made = pack_bake();
    // Ticket 1298: the first load reads every folder, so none is laid first.
    assert!(made.bake.firsts().is_empty(), "{:?}", made.bake.firsts());
    let baked = made
        .bake
        .bake(&made.formats, &made.bundle, None)
        .unwrap_or_else(|e| panic!("{e:?}"));
    // Kept for the test's run, as the program keeps the pack it read.
    let bytes: &'static [u8] = Box::leak(baked.bytes.into_boxed_slice());
    let pack = Pack::open(bytes, PACK_STAMP).unwrap();
    let embedded = Bundle::new(bundle::pack_layers());
    let paths = embedded.files_under("");
    assert!(paths.len() > 100, "{paths:?}");
    assert!(paths.contains(&"data/keymap.ron"), "{paths:?}");
    for path in &paths {
        assert_eq!(pack.get(path), embedded.bytes(path).as_deref(), "{path}");
    }
    let packed: Vec<&str> = pack.files().iter().map(|f| f.path.as_str()).collect();
    assert_eq!(packed, paths);
    // The game reads the pack as it reads the embedded files.
    let read = Bundle::new(vec![pack.into_layer(bundle::DISPLAY_ROOT)]);
    assert_eq!(read.files_under(""), paths);
    assert!(Pack::open(bytes, "visions-of-shuyi 0.0.0").is_err());
    // The Playdate's files are its own (ADR-0070).
    assert!(Trpg.bake(Some(PLAYDATE)).is_err());
    assert!(Trpg.bake(Some("desktop")).is_ok());
}

/// Ticket 1284: the baked pack read file by file (its index alone, and a
/// layer that reads, checks and unpacks a file each time it is asked,
/// handing it out owned) reads every file the embedded bundle holds, with
/// the same bytes, and the game's content loads from it as from the
/// embedded files: the loaders keep no file the bundle hands out.
#[test]
fn the_baked_pack_read_file_by_file_reads_what_the_embedded_bundle_does() {
    use shuyi_assets::pack::{InMemory, Index};
    use trpg_content::bundle::{self, Bundle, PACK_STAMP};
    let made = pack_bake();
    let baked = made
        .bake
        .bake(&made.formats, &made.bundle, None)
        .unwrap_or_else(|e| panic!("{e:?}"));
    let bytes: &'static [u8] = Box::leak(baked.bytes.into_boxed_slice());
    let index = Index::read(bytes, PACK_STAMP).unwrap_or_else(|e| panic!("{e}"));
    let source: &'static InMemory = Box::leak(Box::new(InMemory::new(bytes)));
    let layer = index.into_layer(bundle::DISPLAY_ROOT, source);
    let read: &'static Bundle = Box::leak(Box::new(Bundle::new(vec![layer])));
    let embedded: &'static Bundle = Box::leak(Box::new(Bundle::new(bundle::pack_layers())));
    let paths = embedded.files_under("");
    assert_eq!(read.files_under(""), paths);
    for path in &paths {
        assert_eq!(read.bytes(path), embedded.bytes(path), "{path}");
    }
    assert!(layer.problems().is_empty(), "{:?}", layer.problems());
    let from_pack = bundle::reading(read, trpg_content::load_embedded);
    let from_tables = bundle::reading(embedded, trpg_content::load_embedded);
    let (from_pack, from_tables) = (from_pack.unwrap(), from_tables.unwrap());
    assert_eq!(from_pack.dialogue.scenes, from_tables.dialogue.scenes);
    assert_eq!(from_pack.battles, from_tables.battles);
    assert_eq!(from_pack.chapters, from_tables.chapters);
}

/// Ticket 1284: a pack with one file changed since the bake refuses that
/// file when it is read (it reads as missing, and the layer lists it once
/// for the log) and reads every other file.
#[test]
fn a_pack_read_file_by_file_refuses_a_changed_file_and_reads_the_rest() {
    use shuyi_assets::pack::{InMemory, Index};
    use trpg_content::bundle::{self, Bundle, PACK_STAMP};
    let made = pack_bake();
    let mut bytes = made
        .bake
        .bake(&made.formats, &made.bundle, None)
        .unwrap_or_else(|e| panic!("{e:?}"))
        .bytes;
    let changed = "data/keymap.ron";
    let index = Index::read(&bytes, PACK_STAMP).unwrap_or_else(|e| panic!("{e}"));
    let at = index
        .file_range(changed)
        .expect("the keymap is in the pack")
        .start;
    let at = usize::try_from(at).unwrap();
    bytes[at] ^= 0xff;
    let bytes: &'static [u8] = Box::leak(bytes.into_boxed_slice());
    let source: &'static InMemory = Box::leak(Box::new(InMemory::new(bytes)));
    let layer = index.into_layer(bundle::DISPLAY_ROOT, source);
    let read = Bundle::new(vec![layer]);
    let embedded = Bundle::new(bundle::pack_layers());
    assert_eq!(read.bytes(changed), None);
    let problems = layer.problems();
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert_eq!(problems[0].path, changed);
    for path in embedded.files_under("").iter().filter(|p| **p != changed) {
        assert_eq!(read.bytes(path), embedded.bytes(path), "{path}");
    }
    assert_eq!(layer.problems().len(), 1);
}

/// Ticket 1541: the release's pack with one stored file changed since the
/// bake opens by its index (`Pack::open_lazy`, as the desktop program
/// opens it), and the start over it fails with 0929's sentence naming the
/// pack, never the developer's "bake" or "export", then the refused file
/// with the engine's reason; every other file still reads.
#[test]
fn a_changed_file_of_the_pack_makes_the_start_say_download_the_game_again() {
    use shuyi_assets::pack::{Index, Pack};
    use shuyi_platform::headless::HeadlessPlatform;
    use shuyi_platform::{App, Millis};
    use trpg_content::bundle::{self, Bundle, PACK_FILE, PACK_STAMP};
    use trpg_ui::start::{Startup, start};
    let made = pack_bake();
    let mut bytes = made
        .bake
        .bake(&made.formats, &made.bundle, None)
        .unwrap_or_else(|e| panic!("{e:?}"))
        .bytes;
    let changed = trpg_content::class::CLASSES_PATH;
    let index = Index::read(&bytes, PACK_STAMP).unwrap_or_else(|e| panic!("{e}"));
    let range = index
        .file_range(changed)
        .expect("the classes are in the pack");
    for at in range.start..range.start + 4 {
        bytes[usize::try_from(at).unwrap()] ^= 0xff;
    }
    let bytes: &'static [u8] = Box::leak(bytes.into_boxed_slice());
    let lazy = Pack::open_lazy(bytes, PACK_STAMP).unwrap_or_else(|e| panic!("{e}"));
    let read: &'static Bundle = Box::leak(Box::new(Bundle::new(vec![
        lazy.into_layer(bundle::DISPLAY_ROOT),
    ])));
    let embedded = Bundle::new(bundle::pack_layers());
    bundle::reading(read, || {
        let mut app = App::new(start("Visions of Shuyi", Ok(Startup::Title)));
        let mut platform = HeadlessPlatform::new();
        for frame in 0..4 {
            let _ = app.frame(&mut platform, Millis(frame * 16));
        }
        let error = app.errors().expect("the start failed").to_owned();
        let mut lines = error.lines();
        let first = lines.next().expect("a first line");
        assert_eq!(first, bundle::damaged_pack(PACK_FILE));
        assert!(first.contains(PACK_FILE), "{first}");
        assert!(
            lines.any(|line| line.starts_with(&format!("{changed}: "))),
            "names the refused file: {error}"
        );
        // The detail lines are the engine's, as `pack_error`'s are (0929).
        let lower = first.to_lowercase();
        assert!(
            !lower.contains("bake") && !lower.contains("export"),
            "{first}"
        );
        assert_eq!(read.bytes(changed), None);
        for path in embedded.files_under("").iter().filter(|p| **p != changed) {
            assert_eq!(read.bytes(path), embedded.bytes(path), "{path}");
        }
    });
}

/// Ticket 1265: the disclosure parts name every file of the pack the full
/// game's and the demo's release exports ship (`allowed_pack_entries`),
/// and the pack itself beside the program, so a new file of `assets/` or
/// of the content fails here and not when a release is cut. Without the
/// game's content checked out, the pack holds fewer files, all named.
#[test]
fn the_disclosure_lists_name_every_file_of_the_pack() {
    use trpg_content::bundle::{self, Bundle};
    let config = project().config;
    let full = config.disclosure.unwrap();
    let demo = config.editions["demo"].disclosure.clone().unwrap();
    for part in [&full, &demo] {
        assert!(part.allowed_files.contains(&"trpg-app.pack".to_owned()));
    }
    assert!(
        full.allowed_files
            .contains(&"Visions of Shuyi.app/Contents/Resources/trpg-app.pack".to_owned())
    );
    let full_pack = Bundle::new(bundle::pack_layers()).files_under("");
    let demo_bundle = Bundle::new(bundle::demo_layers());
    let demo_pack: Vec<&str> = demo_bundle
        .files_under("")
        .into_iter()
        .filter(|path| !bundle::is_private(&demo_bundle.display_path(path)))
        .collect();
    let whole = !bundle::skip_without_the_game();
    for (name, part, pack) in [("full", &full, full_pack), ("demo", &demo, demo_pack)] {
        let listed: Vec<&str> = part
            .allowed_pack_entries
            .iter()
            .map(String::as_str)
            .collect();
        let missing: Vec<&&str> = pack.iter().filter(|p| !listed.contains(p)).collect();
        assert!(
            missing.is_empty(),
            "{name}: not in allowed_pack_entries: {missing:#?}"
        );
        if whole {
            let extra: Vec<&&str> = listed.iter().filter(|p| !pack.contains(p)).collect();
            assert!(
                extra.is_empty(),
                "{name}: in no file of the pack: {extra:#?}"
            );
        }
    }
}

/// The programs of each package of the workspace, by package, as `cargo
/// metadata` lists them (its `bin` targets).
fn programs_by_package(metadata: &serde_json::Value) -> BTreeMap<String, Vec<String>> {
    let mut programs = BTreeMap::new();
    for package in metadata["packages"].as_array().into_iter().flatten() {
        let bins = package["targets"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|t| {
                t["kind"]
                    .as_array()
                    .is_some_and(|k| k.contains(&"bin".into()))
            })
            .filter_map(|t| t["name"].as_str().map(str::to_owned))
            .collect();
        if let Some(name) = package["name"].as_str() {
            programs.insert(name.to_owned(), bins);
        }
    }
    programs
}

/// The packages `cargo shuyi export` builds with no `bin` named (the
/// `export` part's, and each edition's that names none) whose program it
/// can't pick: the engine takes the one named as the package, else the
/// only one (`SH1002`, ticket 1269).
fn unpicked_programs(project: &Project, programs: &BTreeMap<String, Vec<String>>) -> Vec<String> {
    let config = &project.config;
    let export = config.export.as_ref().and_then(|e| e.package.clone());
    let editions = config.editions.iter().filter(|(_, e)| e.bin.is_none());
    let mut built: Vec<(String, Option<String>)> = vec![("export".to_owned(), export.clone())];
    built.extend(editions.map(|(name, e)| (name.clone(), e.package.clone().or(export.clone()))));
    built
        .into_iter()
        .filter_map(|(part, package)| {
            let package = package?;
            let bins = programs.get(&package).map_or(&[][..], Vec::as_slice);
            let picked = bins.len() == 1 || bins.contains(&package);
            (!picked).then(|| format!("{part}: `{package}` has programs {bins:?}"))
        })
        .collect()
}

/// Ticket 1269: every package an export builds without naming its `bin`
/// has one program (or one named as the package), so the release's and the
/// demo's exports pick the game's; a second `[[bin]]` in `trpg-app` fails
/// here and not at a release.
#[test]
fn every_export_without_a_bin_can_pick_its_program() {
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let output = std::process::Command::new(cargo)
        .args([
            "metadata",
            "--format-version",
            "1",
            "--no-deps",
            "--offline",
        ])
        .current_dir(repo_root())
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let metadata: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    let mut programs = programs_by_package(&metadata);
    assert_eq!(programs["trpg-app"], ["visions-of-shuyi"]);
    assert_eq!(programs["trpg-story-preview"], ["story-preview"]);
    let project = project();
    assert_eq!(unpicked_programs(&project, &programs), Vec::<String>::new());
    // A second program in the game's package: the export and the demo
    // can't pick one.
    programs
        .get_mut("trpg-app")
        .unwrap()
        .push("story-preview".to_owned());
    assert_eq!(
        unpicked_programs(&project, &programs),
        [
            r#"export: `trpg-app` has programs ["visions-of-shuyi", "story-preview"]"#,
            r#"demo: `trpg-app` has programs ["visions-of-shuyi", "story-preview"]"#,
        ]
    );
}

/// A fresh folder holding the test battle (`assets-test/battles/test.ron`)
/// at `battles/test.ron`, as `import` and `patch` read it (ticket 1497).
fn battle_folder(name: &str) -> (PathBuf, String) {
    let dir = temp_dir(&format!("importers-{name}"));
    fs::create_dir_all(dir.join("battles")).unwrap();
    let source = fs::read_to_string(repo_root().join("assets-test/battles/test.ron")).unwrap();
    fs::write(dir.join("battles/test.ron"), &source).unwrap();
    (dir, source)
}

/// `patch`'s answer on `battles/test.ron` under `dir`: its ops `ops`
/// (JSON), from the hash it answers with none.
fn patch_battle(dir: &Path, ops: serde_json::Value) -> Answer<PatchOutput> {
    let importers = Trpg.importers();
    let file = "battles/test.ron";
    let read = patch::patch(&importers, dir, &PatchInput::new(file, Vec::new()));
    let mut input = PatchInput::new(file, serde_json::from_value(ops).unwrap());
    input.base = Some(read.result.unwrap().hash);
    patch::patch(&importers, dir, &input)
}

/// Ticket 1497: `import` reads a battle file as the game's battle kind, and
/// only as that.
#[test]
fn import_reads_a_battle_as_the_games_battle_kind() {
    let (dir, _) = battle_folder("import");
    let answer = import(
        &Trpg.importers(),
        &dir,
        &ImportInput::new("battles/test.ron"),
    );
    let read = answer.result.unwrap();
    let kinds: Vec<&str> = read.read_as.iter().map(|r| r.kind.as_str()).collect();
    assert_eq!(kinds, ["battle"], "{:?}", read.errors);
    assert!(
        read.read_as[0].summary.starts_with("battle: test on "),
        "{}",
        read.read_as[0].summary
    );
}

/// Ticket 1497: a patch that leaves the battle unreadable (an enemy off
/// its map) is refused with the line, and the file keeps its bytes.
#[test]
fn a_patch_that_breaks_a_battle_is_refused_with_its_line() {
    let (dir, source) = battle_folder("refused");
    let answer = patch_battle(
        &dir,
        serde_json::json!([{ "op": "replace", "path": "/enemies/0/pos", "value": "(99, 99)" }]),
    );
    assert!(!answer.ok);
    let out = answer.result.unwrap();
    assert!(!out.written);
    assert_eq!(out.kinds, ["battle"]);
    assert_ne!(out.errors, []);
    assert!(
        out.errors.iter().all(|e| e.line.is_some()),
        "{:?}",
        out.errors
    );
    assert_eq!(
        fs::read_to_string(dir.join("battles/test.ron")).unwrap(),
        source
    );
}

/// Ticket 1497: a good patch is written, and its inverse brings the
/// file's bytes back.
#[test]
fn the_inverse_of_a_good_patch_restores_the_battle() {
    let (dir, source) = battle_folder("inverse");
    let answer = patch_battle(
        &dir,
        serde_json::json!([{ "op": "replace", "path": "/clear_gold", "value": "600" }]),
    );
    let out = answer.result.unwrap();
    assert!(out.written, "{:?} {:?}", out.errors, answer.limits);
    assert_ne!(
        fs::read_to_string(dir.join("battles/test.ron")).unwrap(),
        source
    );
    let undo = serde_json::to_value(&out.inverse).unwrap();
    let back = patch_battle(&dir, undo).result.unwrap();
    assert!(back.written);
    assert_eq!(
        fs::read_to_string(dir.join("battles/test.ron")).unwrap(),
        source
    );
}

/// Ticket 1497: a loader's problem with no line is answered at the line
/// of the piece its message quotes.
#[test]
fn a_problem_with_no_line_is_placed_at_what_it_quotes() {
    use super::importers::quoted;
    assert_eq!(
        quoted(r#"enemy 1: (99, 99) is outside, near "brigand""#),
        ["(99, 99)", "\"brigand\""]
    );
    assert_eq!(quoted("no quotes (unclosed"), Vec::<&str>::new());
}

/// Ticket 1497: each content file reads as its kind, in its own folder
/// only: a battle elsewhere isn't one.
#[test]
fn each_content_file_reads_as_its_kind_in_its_folder() {
    let dir = temp_dir("importers-kinds");
    let root = repo_root();
    let files = [
        (
            "assets-test/worldmaps/test_world.ron",
            "worldmaps/test_world.ron",
            "world map",
        ),
        (
            "assets-test/skirmishes/test_world.ron",
            "skirmishes/test_world.ron",
            "skirmish pool",
        ),
        ("assets/data/classes.ron", "data/classes.ron", "class table"),
        ("assets/data/items.ron", "data/items.ron", "item table"),
    ];
    let importers = Trpg.importers();
    for (from, to, kind) in files {
        let path = dir.join(to);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::copy(root.join(from), &path).unwrap();
        let read = import(&importers, &dir, &ImportInput::new(to))
            .result
            .unwrap();
        let kinds: Vec<&str> = read.read_as.iter().map(|r| r.kind.as_str()).collect();
        assert_eq!(kinds, [kind], "{to}: {:?}", read.errors);
        assert!(read.read_as[0].summary.starts_with(&format!("{kind}: ")));
    }
    fs::create_dir_all(dir.join("elsewhere")).unwrap();
    fs::copy(
        root.join("assets-test/battles/test.ron"),
        dir.join("elsewhere/test.ron"),
    )
    .unwrap();
    let mut input = ImportInput::new("elsewhere/test.ron");
    input.kind = Some("battle".into());
    let read = import(&importers, &dir, &input).result.unwrap();
    assert_eq!(read.read_as, []);
    assert!(
        read.errors
            .iter()
            .any(|e| e.message.contains("not a battle")),
        "{:?}",
        read.errors
    );
}

/// Ticket 1497: a problem keeps the line it has, and one quoting nothing
/// in the file stays without one.
#[test]
fn a_problem_keeps_its_line_or_stays_without_one() {
    use super::importers::placed;
    let source = "(\n    pos: (99, 99),\n)";
    let at = placed(ContentError::new("f", "x (99, 99)").at(7, None), source);
    assert_eq!(at.line, Some(7));
    let found = placed(ContentError::new("f", "x (99, 99)"), source);
    assert_eq!(found.line, Some(2));
    let none = placed(ContentError::new("f", "x \"nowhere\""), source);
    assert_eq!(none.line, None);
}

/// Ticket 1497: the content kinds' formats are the game's RON, and the
/// class table is `data/classes.ron` itself: the file elsewhere isn't it.
#[test]
fn the_class_table_is_data_classes_ron_in_the_ron_format() {
    use super::importers::{Battle, Classes, Pool, WorldMap};
    let importers = Trpg.importers();
    assert_eq!(importers.formats.ids::<Battle>(), ["ron"]);
    assert_eq!(importers.formats.ids::<WorldMap>(), ["ron"]);
    assert_eq!(importers.formats.ids::<Pool>(), ["ron"]);
    assert_eq!(importers.formats.ids::<Classes>(), ["ron"]);
    let dir = temp_dir("importers-classes");
    fs::create_dir_all(dir.join("elsewhere")).unwrap();
    fs::copy(
        repo_root().join("assets/data/classes.ron"),
        dir.join("elsewhere/classes.ron"),
    )
    .unwrap();
    let mut input = ImportInput::new("elsewhere/classes.ron");
    input.kind = Some("class table".into());
    let read = import(&importers, &dir, &input).result.unwrap();
    assert_eq!(read.read_as, []);
    assert!(
        read.errors
            .iter()
            .any(|e| e.message.contains("not a class table")),
        "{:?}",
        read.errors
    );
}

/// A fresh folder holding the test file `from` at `to`, and its text.
fn content_folder(name: &str, from: &str, to: &str) -> (PathBuf, String) {
    let dir = temp_dir(&format!("importers-{name}"));
    let path = dir.join(to);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let source = fs::read_to_string(repo_root().join(from)).unwrap();
    fs::write(&path, &source).unwrap();
    (dir, source)
}

/// `patch`'s answer on `file` under `dir`: its ops `ops` (JSON), from the
/// hash it answers with none.
fn patch_file(dir: &Path, file: &str, ops: serde_json::Value) -> Answer<PatchOutput> {
    let importers = Trpg.importers();
    let read = patch::patch(&importers, dir, &PatchInput::new(file, Vec::new()));
    let mut input = PatchInput::new(file, serde_json::from_value(ops).unwrap());
    input.base = Some(read.result.unwrap().hash);
    patch::patch(&importers, dir, &input)
}

/// Ticket 1526: `patch` edits a map through the value the game's map
/// format reads, and writes back only that value, keeping the comments.
#[test]
fn a_map_patch_edits_one_value_and_keeps_the_comments() {
    let file = "maps/test_small.map";
    let (dir, source) = content_folder("map", "assets-test/maps/test_small.map", file);
    let answer = patch_file(
        &dir,
        file,
        serde_json::json!([{
            "op": "replace",
            "path": "/features/(x:8,y:3)",
            "value": "Chest(Gold(750))",
        }]),
    );
    let out = answer.result.unwrap();
    assert!(out.written, "{:?} {:?}", out.errors, answer.limits);
    assert_eq!(out.kinds, ["map"]);
    let after = fs::read_to_string(dir.join(file)).unwrap();
    assert!(after.contains("(8, 3): Chest(Gold(750)),"), "{after}");
    assert_eq!(
        after.replace("Gold(750)", "Gold(500)"),
        source,
        "only the chest changed"
    );
    assert!(after.contains("// One of each tile feature"));
    let read = import(&Trpg.importers(), &dir, &ImportInput::new(file))
        .result
        .unwrap();
    assert_eq!(read.read_as[0].summary, "map: 14×8, 5 features");
}

/// Ticket 1526: a script is read as the game's dialogue, and `patch`
/// refuses to write one (dialogue writing is paused, AGENTS.md rule 3):
/// the file keeps its bytes.
#[test]
fn a_script_patch_is_refused_and_writes_nothing() {
    let file = "dialogue/test.dlg";
    let (dir, source) = content_folder("dlg", "assets-test/dialogue/test.dlg", file);
    let read = import(&Trpg.importers(), &dir, &ImportInput::new(file))
        .result
        .unwrap();
    let kinds: Vec<&str> = read.read_as.iter().map(|r| r.kind.as_str()).collect();
    assert_eq!(kinds, ["dialogue"], "{:?}", read.errors);
    let answer = patch_file(
        &dir,
        file,
        serde_json::json!([{
            "op": "replace",
            "path": "/scenes/0/scene/id",
            "value": "\"renamed\"",
        }]),
    );
    assert!(!answer.ok);
    assert!(answer.result.is_none_or(|out| !out.written));
    assert_eq!(fs::read_to_string(dir.join(file)).unwrap(), source);
}

/// Ticket 1526: the format that reads no script claims what the engine's
/// dialogue format does (its id, its extension, its size), so it takes
/// that format's place, and the engine's dialogue kind has only it.
#[test]
fn no_script_edits_takes_the_engine_dialogue_formats_place() {
    use super::importers::NoScriptEdits;
    use shuyi_assets::dialogue::{DialogueFile, Dlg, NoDirective};
    use shuyi_assets::format::Format;
    let engine = Dlg::<NoDirective>::new();
    assert_eq!(NoScriptEdits.id(), engine.id());
    assert_eq!(NoScriptEdits.extensions(), engine.extensions());
    assert_eq!(NoScriptEdits.max_bytes(), engine.max_bytes());
    let importers = Trpg.importers();
    assert_eq!(
        importers.formats.ids::<DialogueFile<NoDirective>>(),
        ["dlg"]
    );
}
