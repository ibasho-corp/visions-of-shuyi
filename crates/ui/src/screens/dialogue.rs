//! The dialogue screen (ticket 0704, ADR-0018): plays a [`DialoguePlayer`]
//! with two portraits, name plates and a typewriter text box. Full-screen,
//! or as an overlay that leaves the battle map visible behind it.
//!
//! What it shows is a [`view::DialogueView`] (ADR-0054); [`glyph`] paints
//! it on the PC and [`playdate`] on the Playdate ([`SKINS`], ticket 1043),
//! whose pages are [`PLAYDATE_TEXT_W`] letters a line.
//!
//! The dialogue log (ticket 0729) lists the lines seen so far over the
//! whole screen: [`history`] keeps them, [`log`] is what it shows and
//! [`log::glyph`] and [`log::playdate`] paint it.
//!
//! Where the script asks (`@opening`, ticket 0734), a short moving opening
//! plays before a line: the opening's characters walk on the place at
//! full brightness ([`crate::cinematic::opening`]), the place darkens,
//! then the line comes up. A scene played straight after a won battle
//! fades from its place at full brightness into the darkening the same
//! way, with no one moving ([`DialogueScreen::fading_in`], ticket 0738).
//!
//! Each text box says its line's voice clip (ticket 0720, ADR-0046) as it
//! comes up, and tells `app` which lines can come next so it loads them.
//! With *Auto-advance* on (ticket 0859), a page moves on by itself once
//! its voice clip, or its reading time, is over.

pub mod glyph;
pub mod history;
pub mod log;
pub mod playdate;
pub mod view;

use crate::prelude::*;
use alloc::rc::Rc;
use trpg_content::{AmbienceLine, MusicLine, Names, OpeningDef, PlaceLine, Present, Scene};
use trpg_core::{Grid, LEAD_ID, LeadProfile, TerrainId};

use crate::audio::MenuSound;
use crate::cinematic::opening::{DARKEN_MS, cast_units, darkened_after, opening_ms, opening_units};
use crate::dialogue::{DialoguePlayer, Portrait};
use crate::glyph_buffer::GlyphBuffer;
use crate::input::{Action, Button, Chord, Keymap};
use crate::map_view::{MapScene, Place, UnitView, screen_tiles};
use crate::screen::{Ctx, FrameInput, Screen, Shuyi, SkinSet, Transition};
use crate::screens::Skins;
use crate::settings::{AutoAdvance, LogVoice};
use crate::widgets::help::{action_key, key_name};
use crate::widgets::menu::{Menu, MenuEvent, MenuItem};
use crate::widgets::{Ask, ListCursor};
use history::History;
use log::{LogView, RowKind};
use shuyi_assets::font::CellWidths;
use shuyi_ui::dialogue::{Step, TextBox};
use trpg_content::LineId;
use view::{DialogueView, OpeningView, SkipView, TextView, WaitView};

/// Characters per text line: the box less a 3-cell margin each side.
pub const TEXT_W: usize = trpg_content::dialogue::BOX_WIDTH;
/// Text lines per box; longer text pages.
pub const TEXT_LINES: usize = trpg_content::dialogue::BOX_LINES;
/// Characters per text line on the Playdate (`docs/design/playdate.md`,
/// *Portraits*: a 3-line text box of 47 letters a line): its pages are
/// shorter than the PC's, so a box turns more of them.
pub const PLAYDATE_TEXT_W: usize = 47;

/// The dialogue screen's skins (ADR-0083).
pub const SKINS: Skins<DialogueView> = Skins {
    glyph: glyph::paint,
    playdate: playdate::paint,
};

/// Characters per text line with `ctx`'s skins.
pub fn text_w(ctx: &Ctx) -> usize {
    match ctx.game.skin_set {
        SkinSet::Glyph => TEXT_W,
        SkinSet::Playdate => PLAYDATE_TEXT_W,
    }
}
/// Reveal speed multiplier while Confirm is held, and the seconds it must
/// be held on a page before it reveals faster (so the tap that turned the
/// page doesn't speed the next one up): the engine's text box's.
pub use shuyi_ui::dialogue::text_box::{FAST_FORWARD, FAST_FORWARD_DELAY};

/// How many lines past the one on screen `app` is told are coming: the
/// clips it keeps loaded ahead (ADR-0046).
const VOICES_AHEAD: usize = 3;

/// Auto-advance (ticket 0859): seconds a voiced line's last page waits
/// after its clip ends. *Tunable.*
const AUTO_PAUSE_S: f32 = 0.5;
/// Auto-advance: seconds any revealed page waits before reading time
/// ([`READ_PER_CHAR_S`]). *Tunable.*
const READ_BASE_S: f32 = 1.0;
/// Auto-advance: reading time per character on a page with no voice left
/// to say. *Tunable.*
const READ_PER_CHAR_S: f32 = 0.05;
/// Auto-advance: seconds a clip that hasn't started sounding (its file
/// missing, or loaded too late) is waited for before it counts as ended,
/// as long as the platform gives it ([`Ctx::voice_playing`]).
const VOICE_WAIT_S: f32 = 0.5;

/// Whether a line of `kind` has a voice. `docs/design/voices-languages-and-script.md`,
/// *Voices*: "Every speech line in a story scene has a voice, the lead's
/// scripted lines included, and so does narration." and "The replies a
/// player picks (`*` lines) stay silent text."
fn is_voiced(kind: RowKind) -> bool {
    match kind {
        RowKind::Speech | RowKind::Narration => true,
        RowKind::Reply => false,
    }
}

// engine-friction: engine#3252, moves (game 1413 deletes it)
/// The lines that can come after the one on `player`'s screen, in order:
/// up to [`VOICES_AHEAD`] text boxes, and at a choice the first line of
/// each reply's reaction (then no further).
fn coming_lines(player: &DialoguePlayer) -> Vec<LineId> {
    let mut lines = Vec::new();
    let mut ahead = player.clone();
    while lines.len() < VOICES_AHEAD {
        if ahead.is_choosing() {
            let options = ahead.current().choices.map_or(0, |c| c.len());
            for option in 0..options {
                let mut reply = ahead.clone();
                reply.choose(option);
                if let Some(line) = reply.line().filter(|_| !reply.is_choosing()) {
                    lines.push(line.clone());
                }
            }
            break;
        }
        ahead.advance();
        match ahead.line() {
            None => break,
            // The line it answers, already on screen.
            Some(_) if ahead.is_choosing() => {}
            Some(line) => lines.push(line.clone()),
        }
    }
    lines
}

/// An opening playing (0734): which, and for how long so far.
#[derive(Debug, Clone, PartialEq)]
struct Playing {
    /// The opening's id (`assets/openings/`); `None` for the place fading
    /// into the darkening with no one moving (after a battle, 0738).
    id: Option<String>,
    /// Seconds since it started.
    elapsed_s: f32,
}

impl Playing {
    /// Milliseconds since it started.
    fn clock_ms(&self) -> u64 {
        crate::cinematic::millis(self.elapsed_s)
    }

    /// Its opening, if it has one and the content has it.
    fn def<'c>(&self, ctx: &'c Ctx) -> Option<&'c OpeningDef> {
        ctx.game.content.openings.get(self.id.as_ref()?)
    }

    /// How long it plays in `ctx`, darkening included, in milliseconds: no
    /// time for an opening the content hasn't got.
    fn length_ms(&self, ctx: &Ctx) -> u32 {
        match (&self.id, self.def(ctx)) {
            (None, _) => DARKEN_MS,
            (Some(_), def) => def.map_or(0, opening_ms),
        }
    }

    /// How far the place has darkened now.
    fn darkened(&self, ctx: &Ctx) -> f32 {
        match (&self.id, self.def(ctx)) {
            (None, _) => darkened_after(0, self.clock_ms()),
            (Some(_), def) => def.map_or(1.0, |d| darkened_after(d.length_ms, self.clock_ms())),
        }
    }
}

/// Plays a scene: Confirm reveals the text at once, or moves on when it's
/// all shown; holding Confirm reveals faster, after a short delay on each
/// page. The End turn key does
/// everything Confirm does. Cancel asks whether to skip
/// the scene. At a reply choice, the cursor keys move through the lead's
/// replies and Confirm picks one; skipping stops at each choice. Pops when
/// the scene ends or is skipped. A `@music` line changes the music when the
/// scene reaches it; skipping asks only for the last one passed.
///
/// An `@opening` line plays its opening before the text box after it:
/// Confirm (or End turn) goes straight to the text box, Cancel to the
/// "Skip scene?" question over it. The opening's characters then stay
/// where it left them, darkened with the place, until the place changes.
/// Skipping the scene passes over any opening on the way.
///
/// The Open the log key opens the dialogue log (`docs/design/look-and-feel.md`,
/// *Dialogue log*): the cursor keys move through the lines seen, Confirm
/// goes to the highlighted one (back, or forward again) and Cancel closes
/// it. If the log's key is also a key the scene is using (Confirm, End
/// turn, Cancel; the cursor keys at a choice), the scene's use wins.
#[derive(Debug, Clone)]
pub struct DialogueScreen {
    player: DialoguePlayer,
    overlay: bool,
    /// The current text box: its pages ([`TEXT_LINES`] lines each) and how
    /// much is revealed.
    text: TextBox,
    /// Cells per line of its pages ([`text_w`]).
    width: usize,
    /// How many cells each character takes in the language it is told in
    /// ([`Ctx::widths`]): a Chinese one two (ticket 0237).
    widths: CellWidths,
    /// "Skip scene?", while it is open.
    asking_skip: Option<Ask<bool>>,
    /// The lead's replies, while a choice is open.
    menu: Option<Menu<usize>>,
    /// Every line seen, for the log.
    history: History,
    /// The log's cursor (a row of [`log::row_count`]), while it is open.
    log: Option<usize>,
    /// The music the scene set last (`None` before its first `@music`).
    music: Option<MusicLine>,
    /// Music to play: the music of a line the log jumped to.
    jumped_music: Option<MusicLine>,
    /// The battle's map that `@place battle` shows, if the scene is a
    /// battle's ([`with_battle`](Self::with_battle)).
    battle: Option<Rc<Place>>,
    /// The opening playing before the text box, if any.
    playing: Option<Playing>,
    /// A text box (or a choice) came up and its voice hasn't been asked
    /// for yet: it is, once no opening plays before it.
    voice_due: bool,
    /// Whether a voice was asked for and not stopped since.
    speaking: bool,
    /// Seconds the page has been fully revealed with nothing else open,
    /// for auto-advance.
    waited_s: f32,
    /// The text box's voice clip, for auto-advance; `None` for a silent
    /// box.
    clip: Option<Clip>,
}

// engine-friction: engine#3252, moves (game 1413 deletes it)
/// A text box's voice clip, as the platform reports it (ticket 0863).
#[derive(Debug, Clone, Default)]
struct Clip {
    /// Whether it has been heard sounding.
    heard: bool,
    /// Seconds it hasn't sounded: since it was asked for, or since it
    /// ended once heard.
    quiet_s: f32,
}

// engine-friction: engine#3252, moves (game 1413 deletes it)
impl Clip {
    /// Seconds since it ended, given whether `sounding` this frame of
    /// `dt`: `None` while it sounds, or might still start.
    fn ended_s(&mut self, sounding: bool, dt: f32) -> Option<f32> {
        if sounding {
            self.heard = true;
            self.quiet_s = 0.0;
            return None;
        }
        self.quiet_s += dt;
        let wait = if self.heard { 0.0 } else { VOICE_WAIT_S };
        Some(self.quiet_s - wait).filter(|&s| s >= 0.0)
    }
}

impl DialogueScreen {
    /// Name reported by [`Screen::name`].
    pub const NAME: &'static str = "dialogue";

    /// `scene` full-screen, as it plays for those `present` (ADR-0055),
    /// with `lead`'s name and pronouns and the names from `names`.
    pub fn new(scene: &Scene, lead: LeadProfile, names: Names, present: &Present) -> Self {
        Self::playing(DialoguePlayer::new(scene, lead, names, present))
    }

    /// `player`'s scene full-screen, from the text box it is at: the
    /// writer's preview starts a scene at any of them (ticket 0764).
    pub fn playing(player: DialoguePlayer) -> Self {
        let mut screen = Self {
            player,
            overlay: false,
            text: TextBox::new("", TEXT_W, TEXT_LINES, &CellWidths::NARROW),
            width: TEXT_W,
            widths: CellWidths::NARROW,
            asking_skip: None,
            menu: None,
            history: History::new(),
            log: None,
            music: None,
            jumped_music: None,
            battle: None,
            playing: None,
            voice_due: false,
            speaking: false,
            waited_s: 0.0,
            clip: None,
        };
        screen.start_box();
        screen
    }

    /// [`new`](Self::new) in the player's language ([`Ctx::words`]): the
    /// lines, replies and captions its pack translates, with the names of
    /// the story as the pack has them; its pages as wide as `ctx`'s skins
    /// show them ([`text_w`]).
    pub fn told(ctx: &Ctx, scene: &Scene, lead: LeadProfile, present: &Present) -> Self {
        let words = ctx.words();
        let names = words.names(&ctx.game.content.names);
        Self::new(&words.scene(scene, lead.gender), lead, names, present).wrapped_for(ctx)
    }

    /// The same screen with its pages as wide as `ctx`'s skins show them
    /// ([`text_w`]: the Playdate's are narrower), its text measured in the
    /// cells of `ctx`'s language ([`Ctx::widths`]). Before it has played.
    #[must_use]
    pub fn wrapped_for(mut self, ctx: &Ctx) -> Self {
        if self.width != text_w(ctx) || self.widths != *ctx.widths() {
            self.width = text_w(ctx);
            self.widths = ctx.widths().clone();
            self.show_box();
        }
        self
    }

    /// [`told`](Self::told), drawn over the screen below (the battle map).
    pub fn told_overlay(ctx: &Ctx, scene: &Scene, lead: LeadProfile, present: &Present) -> Self {
        Self {
            overlay: true,
            ..Self::told(ctx, scene, lead, present)
        }
    }

    /// `scene` drawn over the screen below (the battle map).
    pub fn overlay(scene: &Scene, lead: LeadProfile, names: Names, present: &Present) -> Self {
        Self {
            overlay: true,
            ..Self::new(scene, lead, names, present)
        }
    }

    /// The same screen with `battle` as the map `@place battle` shows: the
    /// field of the chapter's battle for its intro and victory scenes, the
    /// battle as it stands for a scene played during it. Without one, a
    /// `@place battle` line shows no place.
    #[must_use]
    pub fn with_battle(self, battle: Place) -> Self {
        Self {
            battle: Some(Rc::new(battle)),
            ..self
        }
    }

    /// The same screen fading in, for a scene played straight after a won
    /// battle (Nick, 0738: "fade to the darkened, rather than being
    /// darkened immediately"): if its first text box has a place behind it
    /// and no opening before it, the place starts at full brightness and
    /// darkens over [`DARKEN_MS`] before the box comes up, as after an
    /// opening.
    #[must_use]
    pub fn fading_in(mut self) -> Self {
        if self.playing.is_none() && self.player.current().place.is_some() {
            self.playing = Some(Playing {
                id: None,
                elapsed_s: 0.0,
            });
        }
        self
    }

    /// The map `@place battle` shows, if the screen was given one.
    pub fn battle(&self) -> Option<&Place> {
        self.battle.as_deref()
    }

    /// Whether the scene has anything to say for those present. One that
    /// hasn't isn't worth showing: its callers go on to what follows it.
    pub fn has_text(&self) -> bool {
        self.player.scene().has_text()
    }

    /// The scene being played.
    pub fn player(&self) -> &DialoguePlayer {
        &self.player
    }

    /// The first 3 lines it says from the box it is at (as many as it
    /// preloads ahead): that box's, unless it is a choice, then those that
    /// come after it, as its preload names them. Kept loaded before the
    /// scene starts (ticket 1293): the box's own clip is asked for on the
    /// scene's first frame.
    pub fn first_lines(&self) -> Vec<LineId> {
        let on_screen = self.player.line().filter(|_| !self.player.is_choosing());
        let mut lines: Vec<LineId> = on_screen.cloned().into_iter().collect();
        lines.extend(coming_lines(&self.player));
        lines.truncate(VOICES_AHEAD);
        lines
    }

    /// The lines of the page on screen, in full.
    pub fn page_lines(&self) -> &[String] {
        self.text.page_lines()
    }

    /// Whether the whole page is revealed.
    pub fn is_revealed(&self) -> bool {
        self.text.is_revealed()
    }

    /// Whether the "Skip scene?" question is open.
    pub fn is_asking_skip(&self) -> bool {
        self.asking_skip.is_some()
    }

    /// Opens "Skip scene?", with the sound of opening a menu.
    fn ask_skip(&mut self, ctx: &mut Ctx) {
        ctx.audio.menu(MenuSound::Select);
        self.asking_skip = Some(Ask::yes_no(
            "dialogue.skip_question",
            "dialogue.skip_answers",
        ));
    }

    /// The replies menu, while a choice is open.
    pub fn menu(&self) -> Option<&Menu<usize>> {
        self.menu.as_ref()
    }

    /// Whether an opening is playing before the text box (0734), or the
    /// place is fading in ([`fading_in`](Self::fading_in), 0738).
    pub fn is_opening(&self) -> bool {
        self.playing.is_some()
    }

    /// The lines seen so far, for the log.
    pub fn history(&self) -> &History {
        &self.history
    }

    /// Whether the dialogue log is open.
    pub fn is_log_open(&self) -> bool {
        self.log.is_some()
    }

    /// What the log shows, while it is open ([`log::glyph::paint`] paints
    /// it).
    pub fn log_view(&self, ctx: &Ctx) -> Option<LogView> {
        self.log.map(|focus| log::view(ctx, &self.history, focus))
    }

    /// The music the scene set last (`None` before its first `@music`):
    /// what a screen showing it again plays (the script preview's, ticket
    /// 1309).
    pub fn music(&self) -> Option<&MusicLine> {
        self.music.as_ref()
    }

    /// The music playing at the line now on screen: the scene's last, or
    /// one it has just reached.
    fn music_here(&self) -> Option<MusicLine> {
        self.player.pending_music().or(self.music.as_ref()).cloned()
    }

    /// A new text box (or a choice) is up: an opening the scene reached
    /// starts playing before it, the log keeps a text box, then
    /// [`show_box`](Self::show_box).
    fn start_box(&mut self) {
        if let Some(id) = self.player.take_opening() {
            self.playing = Some(Playing {
                id: Some(id),
                elapsed_s: 0.0,
            });
        }
        let view = self.player.current();
        if view.text.is_some() && view.choices.is_none() {
            self.history.reached(&self.player, self.music_here());
        }
        self.show_box();
    }

    /// Wraps the player's current text box and starts on its first page.
    /// At a choice, the line being answered stays up, fully shown (its last
    /// page), under the replies menu. Its voice is due.
    fn show_box(&mut self) {
        self.voice_due = true;
        self.waited_s = 0.0;
        self.clip = None;
        let view = self.player.current();
        let text = TextBox::new(
            view.text.as_deref().unwrap_or(""),
            self.width,
            TEXT_LINES,
            &self.widths,
        );
        let menu = view.choices.map(|choices| {
            let items = choices.into_iter().enumerate();
            let items = items.map(|(i, c)| MenuItem::new(c).with_value(i));
            Menu::new(items.collect()).without_cancel()
        });
        self.text = text;
        self.menu = menu;
        if self.menu.is_some() {
            self.text.to_last_page();
        }
    }

    /// Confirm: reveals the page, else the next page, else the next box.
    /// Returns `true` once the scene is over.
    fn confirm(&mut self) -> bool {
        self.waited_s = 0.0;
        if self.text.confirm() == Step::Done {
            self.player.advance();
            self.start_box();
        }
        self.player.is_finished()
    }
}

/// The actions that advance the dialogue: Confirm, and End turn, so either
/// key reads through a scene.
const ADVANCE_KEYS: [Action; 2] = [Action::Confirm, Action::EndTurn];

/// `action`, with End Turn treated as Confirm.
fn advance_key(action: Action) -> Action {
    if ADVANCE_KEYS.contains(&action) {
        Action::Confirm
    } else {
        action
    }
}

impl Screen<Shuyi> for DialogueScreen {
    fn name(&self) -> &'static str {
        Self::NAME
    }

    fn actions(&self) -> Option<Vec<crate::input::Action>> {
        Some(crate::screens::actions::DIALOGUE.to_vec())
    }

    fn update(&mut self, ctx: &mut Ctx, input: &FrameInput) -> Transition {
        let transition = self.read(ctx, input);
        // The music the scene reached this frame (or, the first frame,
        // before its first text box), or that of a line the log jumped to.
        let music = self
            .jumped_music
            .take()
            .or_else(|| self.player.take_music());
        match &music {
            Some(MusicLine::Cue(cue)) => ctx.audio.play_music(cue),
            Some(MusicLine::Stop) => ctx.audio.stop_music(),
            Some(_) | None => {}
        }
        if music.is_some() {
            self.music = music;
        }
        self.voice(ctx, &transition);
        self.ambience(ctx, &transition, input.dt());
        transition
    }

    fn draw(&self, ctx: &Ctx, buf: &mut GlyphBuffer) {
        SKINS.paint(ctx, &self.view(ctx), buf);
    }

    fn is_overlay(&self) -> bool {
        self.overlay
    }

    fn as_any(&self) -> Option<&dyn core::any::Any> {
        Some(self)
    }
}

impl DialogueScreen {
    /// The place's sound bed this frame (ticket 1332): the bed of the
    /// place behind the text, none in black; or the one the scene's last
    /// `@ambience` line named since its last `@place` (ticket 1383). A
    /// scene over the battle with no place or ambience of its own leaves
    /// the battle's bed playing. Leaving fades out the bed the scene
    /// started.
    fn ambience(&self, ctx: &mut Ctx, transition: &Transition, dt: f32) {
        if !matches!(transition, Transition::None | Transition::Push(_)) {
            crate::ambience::leave(ctx, Self::NAME);
            return;
        }
        let view = self.player.current();
        let place = view.place;
        if self.overlay && place.is_none() && view.ambience.is_none() {
            return;
        }
        let content = &ctx.game.content;
        let (own, light) = match place {
            Some(PlaceLine::Map { map, .. }) => {
                let light = content.maps.get(map).map(|m| m.look.light.as_str());
                (content.ambience.places.get(map).map(String::as_str), light)
            }
            Some(PlaceLine::Battle { .. }) => {
                let battle = self.battle.as_deref();
                let ambience = battle.and_then(|b| b.ambience.as_deref());
                (ambience, battle.map(|b| b.look.light.as_str()))
            }
            _ => (None, None),
        };
        let ambience = view.ambience.map_or(own, AmbienceLine::id);
        let light = light.unwrap_or(trpg_content::lighting::NOON).to_owned();
        let cue = crate::ambience::bed(ctx, ambience, &light);
        crate::ambience::play(ctx, Self::NAME, cue.as_deref(), false, dt);
    }

    /// The voices this frame (0043, question 7): leaving the screen stops
    /// the one playing; a box come up stops it and says its own line, once
    /// any opening before it is over, then tells `app` the lines that can
    /// come next. Pages of one line, and the press that fills in the box,
    /// leave it playing.
    fn voice(&mut self, ctx: &mut Ctx, transition: &Transition) {
        if matches!(transition, Transition::Pop) {
            self.stop_voice(ctx);
            return;
        }
        if !self.voice_due || self.playing.is_some() {
            return;
        }
        self.voice_due = false;
        self.stop_voice(ctx);
        let narration = self.player.current().narration;
        let kind = if narration {
            RowKind::Narration
        } else {
            RowKind::Speech
        };
        let in_box = !self.player.is_choosing() && is_voiced(kind);
        if let Some(line) = self.player.line().filter(|_| in_box).cloned() {
            self.speak(ctx, &line);
            if self.speaking {
                self.clip = Some(Clip::default());
            }
        }
        ctx.preload_voices(&coming_lines(&self.player));
    }

    /// Says `line`, if it has a voice that plays now.
    fn speak(&mut self, ctx: &mut Ctx, line: &LineId) {
        if ctx.has_voice(line) {
            self.stop_voice(ctx);
            ctx.play_voice(line);
            self.speaking = true;
        }
    }

    /// Stops the voice asked for, if one was.
    fn stop_voice(&mut self, ctx: &mut Ctx) {
        if self.speaking {
            ctx.stop_voice();
            self.speaking = false;
        }
    }

    /// The log's cursor moved onto row `row`: says its line, if it is a
    /// voiced one and *Voice on hover in the log* is on (0826).
    fn speak_row(&mut self, ctx: &mut Ctx, row: usize) {
        if ctx.settings().game.log_voice == LogVoice::Off {
            return;
        }
        let log = log::view(ctx, &self.history, row);
        let Some(focused) = log.focused() else {
            return;
        };
        if let Some(line) = focused.line.clone().filter(|_| is_voiced(focused.kind)) {
            self.speak(ctx, &line);
        }
    }

    /// One frame of reading: the keys, then the typewriter.
    fn read(&mut self, ctx: &mut Ctx, input: &FrameInput) -> Transition {
        if self.player.is_finished() {
            return Transition::Pop;
        }
        if self.playing.is_some() {
            return self.read_opening(ctx, input);
        }
        for &action in &input.actions {
            let action = advance_key(action);
            if self.log.is_some() {
                if self.read_log(ctx, action) {
                    // The rest of this frame's keys are for the scene
                    // jumped to; they wait.
                    break;
                }
                continue;
            }
            if action == Action::DialogueLog {
                if !self.is_asking_skip()
                    && !self.history.is_empty()
                    && self.log_key_free(ctx, input)
                {
                    ctx.audio.menu(MenuSound::Select);
                    self.log = Some(self.history.at());
                }
                continue;
            }
            if let Some(menu) = self.menu.as_mut() {
                if let Some(MenuEvent::Chosen(i)) = menu.handle_with_sound(action, &mut ctx.audio) {
                    let music = self.music_here();
                    self.history.replied(&self.player, i, music);
                    self.player.choose(i);
                    self.start_box();
                    if self.player.is_finished() {
                        return Transition::Pop;
                    }
                }
                continue;
            }
            // Only the skip prompt sounds; reading on plays nothing.
            if let Some(ask) = self.asking_skip.as_mut() {
                let Some(yes) = ask.handle(action, &mut ctx.audio) else {
                    continue;
                };
                self.asking_skip = None;
                if !yes {
                    ctx.audio.menu(MenuSound::Cancel);
                    continue;
                }
                ctx.audio.menu(MenuSound::Select);
                self.player.skip_to_choice();
                if self.player.is_finished() {
                    return Transition::Pop;
                }
                // An opening passed on the way doesn't play.
                self.player.take_opening();
                self.start_box();
                // The rest of this frame's keys can't pick a reply.
                break;
            }
            match action {
                Action::Cancel => self.ask_skip(ctx),
                Action::Confirm if self.confirm() => return Transition::Pop,
                // A choice just opened: the rest of this frame's keys
                // can't pick a reply.
                Action::Confirm if self.menu.is_some() => break,
                // An opening started: the rest of this frame's keys can't
                // skip it.
                Action::Confirm if self.playing.is_some() => break,
                _ => {}
            }
        }
        if self.log.is_some() || self.playing.is_some() {
            // The scene waits while the log is open, and the next text box
            // while the opening a key just reached plays.
            self.text.release();
            return Transition::None;
        }
        let held = ADVANCE_KEYS.iter().any(|&a| input.is_held(a));
        self.text.hold(held, input.dt());
        if !self.is_asking_skip() {
            // Instant text speed: the whole page at once.
            let speed = ctx.settings().text_speed.chars_per_s();
            self.text.type_on(input.dt(), speed);
        }
        if self.auto_advance(ctx, input) && self.confirm() {
            return Transition::Pop;
        }
        Transition::None
    }

    // engine-friction: engine#3252, moves (game 1413 deletes it)
    /// Auto-advance (ticket 0859): whether the page on screen moves on by
    /// itself this frame, as Confirm would. Only with the setting on, the
    /// page revealed, no key pressed and no choice or question open: a
    /// voiced line's last page once its clip has ended and
    /// [`AUTO_PAUSE_S`] passed, any other page after its reading time.
    fn auto_advance(&mut self, ctx: &Ctx, input: &FrameInput) -> bool {
        let dt = input.dt();
        let line = self.player.line();
        let sounding = ctx.voice_playing().is_some_and(|l| Some(l) == line);
        let ended_s = self.clip.as_mut().map(|c| c.ended_s(sounding, dt));
        let waits = self.menu.is_some() || self.is_asking_skip() || !self.is_revealed();
        let on = ctx.settings().game.auto_advance == AutoAdvance::On;
        if !on || waits || !input.actions.is_empty() {
            self.waited_s = 0.0;
            return false;
        }
        self.waited_s += dt;
        let last_page = !self.text.clone().next_page();
        match ended_s.filter(|_| last_page) {
            Some(ended_s) => ended_s.is_some_and(|s| s >= AUTO_PAUSE_S),
            None => self.waited_s >= READ_BASE_S + READ_PER_CHAR_S * chars(self.page_lines()),
        }
    }

    /// One frame of an opening: Confirm (or End turn) ends it, Cancel ends
    /// it and asks whether to skip the scene; otherwise it plays on, and
    /// ends once it has played its length and darkened. The text waits.
    fn read_opening(&mut self, ctx: &mut Ctx, input: &FrameInput) -> Transition {
        for &action in &input.actions {
            match advance_key(action) {
                Action::Confirm => {
                    self.playing = None;
                    return Transition::None;
                }
                Action::Cancel => {
                    self.playing = None;
                    self.ask_skip(ctx);
                    return Transition::None;
                }
                _ => {}
            }
        }
        let length = self.playing.as_ref().map_or(0, |p| p.length_ms(ctx));
        if let Some(playing) = &mut self.playing {
            playing.elapsed_s += input.dt();
            if playing.clock_ms() >= u64::from(length) {
                self.playing = None;
            }
        }
        Transition::None
    }

    /// One key in the open log: the cursor keys move, Confirm goes to the
    /// line, Cancel closes. Returns whether the log jumped to a line.
    fn read_log(&mut self, ctx: &mut Ctx, action: Action) -> bool {
        let Some(focus) = self.log else {
            return false;
        };
        let rows = log::row_count(&self.history);
        match action {
            Action::CursorUp | Action::CursorDown => {
                let mut cursor = ListCursor::new(rows).at(focus);
                if cursor.step(action == Action::CursorDown, false, |_| true) {
                    let to = cursor.focus();
                    ctx.audio.menu(MenuSound::Move);
                    self.log = Some(to);
                    self.speak_row(ctx, to);
                }
                false
            }
            Action::Confirm => {
                ctx.audio.menu(MenuSound::Select);
                self.log = None;
                let line = if focus >= self.history.seen().len() {
                    self.history.latest()
                } else {
                    focus
                };
                self.jump(line);
                true
            }
            Action::Cancel => {
                ctx.audio.menu(MenuSound::Cancel);
                self.log = None;
                false
            }
            _ => false,
        }
    }

    /// Shows line `i` of the log as it was: the scene, its portraits and
    /// caption, its music; the text types out from the start.
    fn jump(&mut self, i: usize) {
        let Some(seen) = self.history.jump(i) else {
            return;
        };
        let mut player = seen.player;
        // The music it had reached then is in `seen.music`; its opening
        // has played.
        player.take_music();
        player.take_opening();
        self.player = player;
        self.playing = None;
        if seen.music.is_some() && seen.music != self.music {
            self.jumped_music = seen.music;
        }
        self.asking_skip = None;
        self.show_box();
    }

    /// The actions the scene uses now: what the log's key gives way to.
    fn scene_actions(&self) -> &'static [Action] {
        if self.menu.is_some() {
            &[
                Action::CursorUp,
                Action::CursorDown,
                Action::Confirm,
                Action::EndTurn,
                Action::Cancel,
            ]
        } else {
            &[Action::Confirm, Action::EndTurn, Action::Cancel]
        }
    }

    /// Whether this frame's Open the log comes from a key or button the
    /// scene isn't using now ([`scene_actions`](Self::scene_actions)): the
    /// log's key may share one with another group's action
    /// (`docs/design/controls.md`, *Dialogue log*). Input made of actions
    /// alone (no keys or buttons) counts as free.
    fn log_key_free(&self, ctx: &Ctx, input: &FrameInput) -> bool {
        let (chords, buttons) = (input.pressed_chords(), input.pressed_buttons());
        if chords.is_empty() && buttons.is_empty() {
            return true;
        }
        let used = self.scene_actions();
        let free = |actions: &[Action]| {
            actions.contains(&Action::DialogueLog) && !actions.iter().any(|a| used.contains(a))
        };
        let keymap: &Keymap = &ctx.keymap;
        let by_key = |&c: &Chord| free(keymap.actions(c));
        let by_button = |&b: &Button| free(keymap.pad_actions(b));
        chords.iter().any(by_key) || buttons.iter().any(by_button)
    }

    /// What the screen shows this frame.
    pub fn view(&self, ctx: &Ctx) -> DialogueView {
        let current = self.player.current();
        let mut view = view::scene(
            ctx,
            self.player.lead(),
            &current,
            self.text_view(ctx, current.narration),
            self.overlay,
        );
        let opening = current
            .opening
            .and_then(|id| ctx.game.content.openings.get(id));
        let place = current
            .place
            .and_then(|line| self.place_scene(ctx, line, opening));
        (view.place, view.place_map) = place.unzip();
        view.bright = current
            .place
            .and_then(PlaceLine::bright)
            .map(trpg_content::Bright::share);
        if let Some(playing) = &self.playing {
            view.opening = Some(OpeningView {
                darkened: playing.darkened(ctx),
            });
        }
        view.log = self.log_view(ctx);
        view
    }

    /// The part of the place `line` names that the whole screen shows with
    /// `ctx`'s map skin, centred on the line's tile, with the characters of
    /// the `opening` played on it where it has them now, on the screens'
    /// clock (its moving tiles move: 1384), and the whole map's terrain. `None` for no place, a map the content hasn't got
    /// (the validator rules it out) and the battle when the screen has none.
    fn place_scene(
        &self,
        ctx: &Ctx,
        line: &PlaceLine,
        opening: Option<&OpeningDef>,
    ) -> Option<(MapScene, Grid<TerrainId>)> {
        let view = screen_tiles(ctx);
        let scene = |place: &Place, at: trpg_core::Pos| {
            let mut scene = place.scene(at, view);
            scene.clock_ms = crate::screen::loop_clock_ms(ctx);
            scene
        };
        match line {
            PlaceLine::Map { map, at, .. } => {
                let def = ctx.game.content.maps.get(map)?;
                let mut place = Place::of_map(def);
                if let Some(opening) = opening.filter(|o| o.map == *map) {
                    place.units = self.opening_cast(ctx, opening);
                }
                Some((scene(&place, *at), place.tiles))
            }
            PlaceLine::Battle { at, .. } => {
                let place = self.battle.as_ref()?;
                Some((scene(place, *at), place.tiles.clone()))
            }
            PlaceLine::None => None,
        }
    }

    /// The characters of `opening` where it has them now: as far into it
    /// as it has played, or where it left them once it is over.
    fn opening_cast(&self, ctx: &Ctx, opening: &OpeningDef) -> Vec<UnitView> {
        let playing = self.playing.as_ref();
        let playing = playing.filter(|p| p.id.as_ref() == Some(&opening.id));
        let clock_ms = playing.map_or(u64::from(opening.length_ms), Playing::clock_ms);
        let start = cast_units(ctx, opening, self.player.lead());
        opening_units(&start, opening, clock_ms)
    }

    /// What the text box shows: the page as revealed so far, or the skip
    /// question; the replies while a choice is open; what shows while the
    /// page waits for a key. `narration`: whether the text is narration.
    fn text_view(&self, ctx: &Ctx, narration: bool) -> TextView {
        let shown = self.text.shown();
        // The text box asks in its own place (the engine's text box skin).
        let skip = self.asking_skip.as_ref().map(|ask| {
            let view = ask.view(ctx);
            SkipView::new(view.text, view.keys.unwrap_or_default())
        });
        let waits = !self.is_asking_skip() && self.menu.is_none() && self.is_revealed();
        let mut text = TextView::new(self.page_lines().to_vec(), shown);
        text.narration = narration;
        text.choices = self.menu.as_ref().map(Menu::view);
        text.skip = skip;
        text.waiting = waits.then(|| self.wait_view(ctx));
        text
    }

    /// What shows while the page waits: the key that goes on, the log's
    /// hint if its action has a key, and the blinking marker.
    fn wait_view(&self, ctx: &Ctx) -> WaitView {
        let km = ctx.help_keys();
        let log_mapped = key_name(km, Action::DialogueLog) != km.not_mapped();
        let mut wait = WaitView::new(action_key(km, Action::Confirm), self.text.marker_lit());
        wait.log_hint = log_mapped.then(|| ctx.text_styled("dialogue.log_hint", &[]));
        wait
    }
}

/// How many characters `lines` hold, as seconds are counted.
fn chars<S: AsRef<str>>(lines: &[S]) -> f32 {
    let n: usize = lines.iter().map(|l| l.as_ref().chars().count()).sum();
    // A text box holds a few hundred characters at most: exact.
    #[expect(clippy::cast_precision_loss, reason = "at most a few hundred")]
    let n = n as f32;
    n
}

/// A character's or speaker's display name: the name the player gave the
/// lead, else their entry in the names table (their id if they have none).
fn display_name<'a>(ctx: &'a Ctx, lead: &'a LeadProfile, portrait: Portrait<'a>) -> &'a str {
    if portrait.character.0 == LEAD_ID {
        // check-text: not a data name (the player's own)
        return &lead.name;
    }
    ctx.words()
        .name(&ctx.game.content.names, portrait.character.0.as_str())
}

#[cfg(test)]
mod tests;
