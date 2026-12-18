//! The actions each screen reacts to (`Screen::actions`, ticket 0140), in
//! one table so that `check --target` can read them with no screen open:
//! a screen's own state decides which of them it takes at a given moment.
//! In tests the Harness hands a screen only what it says here.

use crate::prelude::*;
use shuyi_ui::input::fit::ScreenActions;
use shuyi_ui::input::{NAVIGATION, UiAction, ui_actions};

use super::{
    BattleScreen, CampScreen, ChapterCardScreen, ClassChangeScreen, CreditsScreen, DemoEndScreen,
    DialogueScreen, ElementQuestionScreen, FamiliarityScreen, GameOverScreen, ImportScreen,
    KeyBindingsScreen, LanguageListScreen, LayoutPickerScreen, LeadSelectScreen, ModeSelectScreen,
    OptionsScreen, PreparationsScreen, ProfileScreen, ResultsScreen, SavePromptScreen,
    SlotPickerScreen, ToBeContinuedScreen, TownScreen, VoicesQuestionScreen, WorldMapScreen,
    battle::{guides::GuidesScreen, rewind::RewindScreen, shop::ShopScreen},
};
use crate::debug::{
    CinematicScreen, DebugMenuScreen, GlyphSamplerScreen, PortraitViewerScreen, SceneCameraScreen,
    ScenePreviewScreen, SpriteTestScreen,
};
use crate::flow::FlowScreen;
use crate::input::Action::{
    self, Cancel, Confirm, ConfirmEndTurn, CursorDown, CursorLeft, CursorRight, CursorUp,
    DangerZone, DialogueLog, EndTurn, GuideToggle, Info, Menu, NextUnit, Options, OwnElements,
    PrevUnit, Rewind, RewindBack, RewindForward, Select, ToggleAutoEnd, ToggleMount, WorldArmy,
    WorldFind, ZoomMap,
};
use crate::widgets;

/// A list moved up and down.
const LIST: &[Action] = &[CursorUp, CursorDown, Confirm, Cancel];
/// All four directions, Confirm and Cancel.
const GRID: &[Action] = &[
    CursorUp,
    CursorDown,
    CursorLeft,
    CursorRight,
    Confirm,
    Cancel,
];
/// A list that can't be left.
const NO_CANCEL: &[Action] = &[CursorUp, CursorDown, Confirm];

/// What the cinematic screen reacts to.
pub const CINEMATIC: &[Action] = &[Cancel];
/// What the portrait viewer screen reacts to.
pub const PORTRAIT_VIEWER: &[Action] = &[CursorUp, CursorDown, CursorLeft, CursorRight, Cancel];
/// What the scene preview screen reacts to.
pub const SCENE_PREVIEW: &[Action] = &[Confirm, Cancel];
// engine-friction: engine#3202, moves (game 1212 deletes it)
/// What the sprite test screen reacts to.
pub const SPRITE_TEST: &[Action] = &[Cancel];
/// It shows itself as its first screen and reads nothing.
pub const FLOW: &[Action] = &[];
/// What a tip over a screen reacts to (0874): either closes it.
pub const TIP: &[Action] = &[Confirm, Cancel];
/// What the guides screen reacts to.
pub const GUIDES: &[Action] = &[CursorUp, CursorDown, Cancel];
/// What the battle screen reacts to.
pub const BATTLE: &[Action] = &[
    CursorUp,
    CursorDown,
    CursorLeft,
    CursorRight,
    Confirm,
    Cancel,
    Info,
    DangerZone,
    NextUnit,
    PrevUnit,
    EndTurn,
    Menu,
    ToggleAutoEnd,
    Rewind,
    RewindBack,
    Select,
    ConfirmEndTurn,
    ZoomMap,
    Options,
    ToggleMount,
    GuideToggle,
    OwnElements,
];
/// What the rewind screen reacts to.
pub const REWIND: &[Action] = &[
    CursorUp,
    CursorDown,
    Confirm,
    Cancel,
    Rewind,
    RewindBack,
    RewindForward,
];
/// What the shop screen reacts to.
pub const SHOP: &[Action] = GRID;
/// What the camp screen reacts to.
pub const CAMP: &[Action] = LIST;
/// What the class change screen reacts to.
pub const CLASS_CHANGE: &[Action] = GRID;
// engine-friction: engine#3201, moves (game 1211 deletes it)
/// What the credits screen reacts to.
pub const CREDITS: &[Action] = LIST;
/// What the dialogue screen reacts to.
pub const DIALOGUE: &[Action] = &[
    CursorUp,
    CursorDown,
    CursorLeft,
    CursorRight,
    Confirm,
    EndTurn,
    Cancel,
    DialogueLog,
];
/// What the familiarity screen reacts to.
pub const FAMILIARITY: &[Action] = LIST;
/// What the first launch's language list reacts to: it can't be backed
/// out of (ticket 0825).
pub const LANGUAGE_LIST: &[Action] = &[CursorUp, CursorDown, Confirm];
/// What the voices question reacts to.
pub const VOICES_QUESTION: &[Action] = LIST;
/// What the lead's element question reacts to: it can't be backed out
/// of (ticket 1441).
pub const ELEMENT_QUESTION: &[Action] = &[CursorUp, CursorDown, Confirm];
/// Any action skips what is animating (`title::pressed`).
pub const GAME_OVER: &[Action] = &Action::ALL;
/// What the to be continued screen reacts to.
pub const TO_BE_CONTINUED: &[Action] = &[Confirm];
/// What the chapter title card reacts to: either closes it (0812).
pub const CHAPTER_CARD: &[Action] = &[Confirm, Cancel];
/// What the lead select screen reacts to.
pub const LEAD_SELECT: &[Action] = GRID;
/// What the mode select screen reacts to.
pub const MODE_SELECT: &[Action] = LIST;
/// What the preparations screen reacts to.
pub const PREPARATIONS: &[Action] = &[
    CursorUp,
    CursorDown,
    CursorLeft,
    CursorRight,
    PrevUnit,
    NextUnit,
    Confirm,
    Cancel,
    Options,
];
/// What the results screen reacts to.
pub const RESULTS: &[Action] = &[Confirm, Cancel];
/// What the save prompt screen reacts to.
pub const SAVE_PROMPT: &[Action] = NO_CANCEL;
/// What the save slots screen reacts to: a grid's keys, and on Load
/// Game the export, open-folder and import keys (0872, 0873,
/// `screens::files::ACTIONS`).
pub const SAVE_SLOTS: &[Action] = &[
    CursorUp,
    CursorDown,
    CursorLeft,
    CursorRight,
    Confirm,
    Cancel,
    Info,
    WorldFind,
    EndTurn,
];
/// Any action skips the cinematic and clears the notice
/// (`title::pressed`).
pub const TITLE: &[Action] = &Action::ALL;
/// What the town screen reacts to.
pub const TOWN: &[Action] = GRID;
/// What the world map screen reacts to.
pub const WORLD_MAP: &[Action] = &[
    CursorUp,
    CursorDown,
    CursorLeft,
    CursorRight,
    Confirm,
    Cancel,
    PrevUnit,
    NextUnit,
    WorldArmy,
    WorldFind,
    Options,
];

/// Every screen the game can show, for `check --target`: the game's by the
/// table above, the engine's by the widgets they declare themselves with.
pub fn every_screen() -> Vec<ScreenActions<Action>> {
    let own: [(&'static str, &[Action]); 33] = [
        (CinematicScreen::NAME, CINEMATIC),
        (PortraitViewerScreen::NAME, PORTRAIT_VIEWER),
        (ScenePreviewScreen::NAME, SCENE_PREVIEW),
        (SpriteTestScreen::NAME, SPRITE_TEST),
        (FlowScreen::NAME, FLOW),
        (GuidesScreen::NAME, GUIDES),
        (crate::tips::TipScreen::NAME, TIP),
        (BattleScreen::NAME, BATTLE),
        (RewindScreen::NAME, REWIND),
        (ShopScreen::NAME, SHOP),
        (CampScreen::NAME, CAMP),
        (ChapterCardScreen::NAME, CHAPTER_CARD),
        (ClassChangeScreen::NAME, CLASS_CHANGE),
        (CreditsScreen::NAME, CREDITS),
        (DialogueScreen::NAME, DIALOGUE),
        (FamiliarityScreen::NAME, FAMILIARITY),
        (GameOverScreen::NAME, GAME_OVER),
        (ToBeContinuedScreen::NAME, TO_BE_CONTINUED),
        (DemoEndScreen::NAME, TO_BE_CONTINUED),
        (LeadSelectScreen::NAME, LEAD_SELECT),
        (ModeSelectScreen::NAME, MODE_SELECT),
        (PreparationsScreen::NAME, PREPARATIONS),
        (ResultsScreen::NAME, RESULTS),
        (SavePromptScreen::NAME, SAVE_PROMPT),
        (SavePromptScreen::EXPORT_DEMO_NAME, SAVE_PROMPT),
        (SlotPickerScreen::NAME, SAVE_SLOTS),
        (ImportScreen::NAME, super::save_import::ACTIONS),
        ("title", TITLE), // check-text: not player text (the screen's name)
        (TownScreen::NAME, TOWN),
        (VoicesQuestionScreen::NAME, VOICES_QUESTION),
        (ElementQuestionScreen::NAME, ELEMENT_QUESTION),
        (LanguageListScreen::NAME, LANGUAGE_LIST),
        (WorldMapScreen::NAME, WORLD_MAP),
    ];
    let mut screens: Vec<ScreenActions<Action>> = own
        .into_iter()
        .map(|(name, actions)| ScreenActions::declared(name, actions.to_vec()))
        .collect();
    let navigation = || ui_actions::<Action>(NAVIGATION);
    let menu = || ui_actions::<Action>(widgets::Menu::<()>::ACTIONS);
    screens.extend([
        ScreenActions::declared(OptionsScreen::NAME, navigation()),
        ScreenActions::declared(KeyBindingsScreen::NAME, navigation()),
        ScreenActions::declared(ProfileScreen::NAME, {
            let mut actions = navigation();
            actions.extend_from_slice(super::files::ACTIONS);
            actions
        }),
        ScreenActions::declared(LayoutPickerScreen::NAME, menu()),
        ScreenActions::declared(DebugMenuScreen::NAME, menu()),
        ScreenActions::declared(GlyphSamplerScreen::NAME, ui_actions(&[UiAction::Cancel])),
        ScreenActions::declared(SceneCameraScreen::NAME, navigation()),
    ]);
    screens
}

/// `screen` declares just `actions`.
#[cfg(test)]
pub(crate) fn assert_declares(
    screen: &dyn crate::screen::Screen<crate::screen::Shuyi>,
    actions: &[Action],
) {
    assert_eq!(
        screen.actions().as_deref(),
        Some(actions),
        "{}",
        screen.name()
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each screen is listed once, with its table's actions, and the
    /// engine's with the ones they declare for themselves.
    #[test]
    fn every_screen_lists_each_screen_once_with_its_actions() {
        let screens = every_screen();
        let listed = |name: &str| {
            let mut found = screens.iter().filter(|s| s.screen == name);
            let screen = found.next().unwrap_or_else(|| panic!("no {name}"));
            assert!(found.next().is_none(), "{name} twice");
            screen.actions.clone().unwrap_or_default()
        };
        assert_eq!(screens.len(), 40);
        assert_eq!(listed(BattleScreen::NAME), BATTLE);
        assert_eq!(
            listed(ImportScreen::NAME),
            super::super::save_import::ACTIONS
        );
        assert_eq!(listed("title"), TITLE);
        assert_eq!(listed(FlowScreen::NAME), FLOW);
        let options = crate::screens::options::screen();
        assert_eq!(
            Some(listed(OptionsScreen::NAME)),
            crate::screen::Screen::actions(&options)
        );
    }
}
