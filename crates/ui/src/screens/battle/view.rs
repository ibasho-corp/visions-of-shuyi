//! What the battle screen shows this frame (ADR-0054): its map's
//! [`MapScene`] (ADR-0038) and everything around and over it, as plain
//! data in the player's language. The screen builds a [`BattleView`]
//! ([`BattleScreen::view`](super::BattleScreen::view)) and a skin paints it
//! ([`super::glyph::paint`] today). Nothing here says where a thing goes or
//! how it looks.
//!
//! The forecast, the unit info screen, the fight box and the EXP and
//! level-up pages have views of their own, in this module's children
//! (ticket 0248), and so do the rewind screen and the Guides list, which
//! are screens of their own over the battle (ticket 1159).

mod fight_box;
mod forecast;
mod guides;
mod info;
mod progress;
mod rewind;
mod shop;
#[cfg(any(test, feature = "harness"))]
mod texts;

use crate::prelude::*;

use shuyi_assets::font::CellWidths;
use shuyi_ui::text::StyledText;

use trpg_core::{Faction, Grid, Pos, StatValue, TerrainId};

pub use crate::frames::icons::IconKind;

pub use self::fight_box::{BoxFighterView, FightBoxView};
pub use self::forecast::{
    ForecastHp, ForecastSideView, ForecastView, LeftView, SkillLineView, StrikeView, StruckView,
    TotalView,
};
pub use self::guides::{GuidesScreenView, GuidesView};
pub use self::info::{
    ElementLineView, GearView, InfoEffectView, InfoRankView, InfoSkillView, InfoSpellView,
    InfoStatView, InfoView, InfoWeaponView,
};
pub use self::progress::{ClassProgressView, ExpView, GainsView, ProgressView, StatGainView};
pub use self::rewind::{RewindScreenView, RewindView};
pub use self::shop::{SellConfirmView, ShopLineView, ShopScreenView};
use super::HealPopup;
use super::banner::BannerKind;
use super::layout::HELP_BAR;
use super::stage::view::StageView;
use crate::map_view::MapScene;
use crate::map_view::scene::{CritterView, ReactionView, TouchView};
use crate::map_view::sprite::drift::Drift;
use crate::tips::{LessonView, LessonsEndView, TipView};
use crate::widgets::AskView;
use crate::widgets::help::SEPARATOR;
use crate::widgets::menu::MenuView;

/// The whole battle screen, as it is this frame.
#[derive(Debug, Clone)]
pub struct BattleView {
    /// What is on the visible map (ADR-0038): the map skin paints it.
    pub scene: MapScene,
    /// The whole map's terrain (ticket 1356): where what stands on more
    /// than one tile (a tree) is placed, however the view is scrolled.
    /// `None`: the scene's own tiles.
    pub map: Option<Grid<TerrainId>>,
    /// The effects drifting over the map (tickets 1316, 1550), bottom
    /// first: those the battle names. The map skin paints them over the
    /// scene, or shade the player keeps off the units under them.
    pub drifts: Vec<Drift>,
    /// The small touches on the map now (ticket 1334): what units' steps
    /// left, a heal's crosses, a level up's rays, the hit star with combat
    /// animations off. The map skin paints them with the scene.
    pub touches: Vec<TouchView>,
    /// The pair reactions playing on the tiles of units that fell to
    /// them, with combat animations off (1548): the map skin paints them
    /// as it paints a unit's, with no unit there.
    pub reactions: Vec<(Pos, ReactionView)>,
    /// The critters on the map now (ticket 1547): the map skin paints
    /// them with the scene, the fliers over the units, the rest under.
    pub critters: Vec<CritterView>,
    /// The menu open, if any: a unit's action menu or a list it opened,
    /// the map menu, or the unit list.
    pub menu: Option<BattleMenuView>,
    /// The heal and burn numbers floating over units.
    pub popups: Vec<HealPopup>,
    /// The side panel: the terrain and unit under the cursor. `None` while
    /// the forecast fills it ([`forecast`](Self::forecast)).
    pub panel: Option<PanelView>,
    /// The combat stage (ticket 0413): a fight playing back with combat
    /// animations on. It covers the map and the side panel.
    pub stage: Option<StageView>,
    /// The box over the map: the objective page or a yes/no question.
    pub dialog: Option<DialogView>,
    /// The battle notes box shown at the start of the battle.
    pub notes: Option<NotesView>,
    /// Where the units the battle notes are about are drawn, while the
    /// notes are on screen (in their box or on the objective page): a box
    /// listing the notes keeps off their rows. Empty otherwise.
    pub noted: Vec<Pos>,
    /// The phase or outcome banner on screen.
    pub banner: Option<BannerView>,
    /// The one-time tip on screen (ticket 0406).
    pub tip: Option<TipView>,
    /// The checklist lesson on screen (ticket 0456), over the map.
    pub lesson: Option<LessonView>,
    /// The guide's box at the end of the lessons (ticket 0465), over the map.
    pub lessons_end: Option<LessonsEndView>,
    /// The line over the help: a combat's message, the preview of what is
    /// being aimed, or the toast.
    pub message: Option<MessageView>,
    /// The toggles' row (zoom, danger zone, auto-end, each with its key in
    /// a key span), while the help has its end-turn hint (0445).
    pub toggles: Option<TogglesView>,
    /// The help line: what the keys do now (each key in a key span).
    pub help: StyledText,
    /// The debug tools' key, when they are on.
    pub debug_hint: Option<StyledText>,
    /// The attack forecast, while an attack or a spell is aimed at an
    /// enemy: it fills the side panel.
    pub forecast: Option<ForecastView>,
    /// The unit info screen, while it is open.
    pub info: Option<InfoView>,
    /// The fight playing back in the plain box (combat animations off).
    pub fight_box: Option<FightBoxView>,
    /// The EXP bar or level-up page on screen.
    pub progress: Option<ProgressView>,
    /// The turn and the rewind charges, while the map menu is open: for a
    /// skin with no side panel to show them beside the map (the
    /// Playdate's, ticket 1039).
    pub map_info: Option<MapInfoView>,
    /// The trigger layer's guide (1538), while its button is held on a
    /// pad: over the map, above the help bar.
    pub layer_guide: Option<super::layer::LayerGuideView>,
}

/// The battle's turn and rewind charges.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MapInfoView {
    /// The turn, with the limit if there is one (`Turn 3/10`).
    pub turn: String,
    /// The rewind charges left (`2 of 3 charges left`), or that none are.
    pub charges: String,
}

/// A menu and where it opens.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BattleMenuView {
    /// Its items and focus.
    pub menu: MenuView,
    /// Where it opens.
    pub place: MenuPlace,
    /// What it shows in its top border, if anything.
    pub header: Option<MenuHeader>,
    /// The tiles it keeps clear of besides its own: the focused area
    /// skill's reach in the Skill list (ticket 0492), most often none.
    pub clear_of: Vec<Pos>,
    /// Whether it is the map menu (opened with Cancel on the map), which
    /// the picture look frames apart from a unit's menus (ticket 1380).
    pub map_menu: bool,
    /// The icon before each item's name, by index (ticket 1382): the Item
    /// and Equip lists' weapons and items; empty for the other menus.
    pub icons: Vec<Option<IconKind>>,
}

/// Where a menu opens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuPlace {
    /// Beside this tile: the unit's (where it will stand) or the cursor's.
    Beside(Pos),
    /// In the middle of the map.
    Centred,
}

/// What a menu shows in its top border: the weapon the focused art would
/// be used with and its durability, or the pack's size.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuHeader {
    /// The weapon's name, or the pack's size (`Pack 3/10`).
    pub name: String,
    /// The weapon's durability, if it has one.
    pub uses: Option<UsesView>,
    /// The weapon's icon (the side panel shows it, ticket 1382).
    pub icon: Option<IconKind>,
}

/// What is left of a weapon.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UsesView {
    /// As shown: `20/20`, or `broken`.
    pub text: String,
    /// Whether nothing is left (the weapon is broken).
    pub spent: bool,
}

/// The side panel's hover info: the terrain under the cursor, then the
/// unit on it, if any.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PanelView {
    /// Whether a unit is selected (the panel is marked while one is).
    pub selected: bool,
    /// The terrain under the cursor.
    pub terrain: Option<TerrainView>,
    /// The unit drawn under the cursor.
    pub unit: Option<PanelUnitView>,
    /// The party's gold (`Gold 1 250`, 0409).
    pub gold: String,
    /// What the spell, item or skill being aimed will do (1286).
    pub preview: Option<PanelPreviewView>,
}

/// The aimed spell, item or skill's preview in the side panel, at its
/// top: the same line as over the help bar, under the name of what is
/// aimed (1286). A heal aimed at a unit shows on its HP line instead
/// ([`PanelUnitView::hp_then`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PanelPreviewView {
    /// The spell, item or skill's name (`Fire`).
    pub title: String,
    /// What it will do (`Forest → Burning (1 round)`).
    pub text: String,
}

/// A tile's terrain in the side panel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TerrainView {
    /// Its name.
    pub name: String,
    /// Its defense and avoid bonuses (`Def +1  Avo +20`).
    pub bonuses: String,
    /// What it heals at the start of a turn, if it heals.
    pub heals: Option<String>,
}

/// A unit in the side panel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PanelUnitView {
    /// Its name.
    pub name: String,
    /// Its faction.
    pub faction: Faction,
    /// Its class and level (`Lord  Lv 1`).
    pub class_level: String,
    /// The name of the HP stat.
    pub hp_name: String,
    /// Its HP now.
    pub hp: StatValue,
    /// Its max HP.
    pub max: StatValue,
    /// Its HP after the heal or potion being aimed at it, shown on its HP
    /// line (`HP 6 → 17/17`) in place of the preview block (1286).
    pub hp_then: Option<StatValue>,
    /// The name of its faction.
    pub faction_name: String,
    /// Its innate element, if it has one, as the info screen names it
    /// (`Element`, `Fire`; 1441), on the faction's line.
    pub element: Option<ElementLineView>,
    /// Its stats as a fight uses them, gear included: Str, Mag, Dex, Spd,
    /// Def, Res, Mov (0484).
    pub stats: Vec<PanelCellView>,
    /// Its equipped weapon or attack spell and the uses left
    /// (`Iron Sword 20/20`); `None` with nothing in hand.
    pub weapon: Option<MenuHeader>,
    /// What it shows with nothing in hand (`--`).
    pub no_weapon: String,
    /// Its side of any fight: Atk, Hit, Crit, Avo, AS (`--` for the
    /// first three with nothing in hand).
    pub combat: Vec<PanelCellView>,
}

/// One name and number of the side panel (`Str 8`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PanelCellView {
    /// The name.
    pub name: String,
    /// The number as shown (`104`, `-1`, `--`).
    pub value: String,
    /// Whether a timed effect raised or lowered it.
    pub changed: bool,
}

/// A box over the map.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DialogView {
    /// The map menu's `Objective` page.
    Objective(ObjectiveView),
    /// A yes/no question: end the turn, restart or suspend the battle.
    Question(AskView<bool>),
}

/// The `Objective` page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObjectiveView {
    /// Its title.
    pub title: String,
    /// What wins and loses the battle, as its banner says (0481).
    pub lines: Vec<ObjectiveLine>,
    /// How many of the village's houses are saved and lost (0409), in a
    /// battle with a village.
    pub village: Option<String>,
    /// The turn, with the limit if there is one.
    pub turn: String,
    /// The battle notes under a heading, if the battle has any.
    pub notes: Option<NotesView>,
}

/// The battle notes, under a title.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotesView {
    /// The box's title, or the heading over the notes on the objective
    /// page.
    pub title: String,
    /// The notes, wrapped: one string per line.
    pub lines: Vec<String>,
}

/// A phase or outcome banner.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BannerView {
    /// What it announces.
    pub kind: BannerKind,
    /// The big line (`PLAYER PHASE`, `VICTORY`).
    pub title: String,
    /// The line beneath (the turn), empty for an outcome.
    pub subtitle: String,
    /// The objective banner's lines (0481), empty for the others.
    pub lines: Vec<ObjectiveLine>,
}

/// A line of the objective (0481), on its banner and its page: a
/// highlighted label, then its text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObjectiveLine {
    /// The label: `Win:`, `Lose:`, `or`, `Bonus:`.
    pub label: String,
    /// The rest of the line.
    pub text: String,
}

/// The line over the help.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MessageView {
    /// What it says.
    pub text: String,
    /// What it is.
    pub kind: MessageKind,
}

impl MessageView {
    /// A note for a moment, `text`.
    pub fn note(text: String) -> Self {
        let kind = MessageKind::Toast;
        Self { text, kind }
    }

    /// A warning or an error for a moment, `text`.
    pub fn warning(text: String) -> Self {
        let kind = MessageKind::Warning;
        Self { text, kind }
    }
}

/// What a message is, which says where it shows (Nick, 0445).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessageKind {
    /// What a combat says or what the thing aimed will do: at the left of
    /// the toggles' row, while it lasts.
    Said,
    /// A note for a moment (a toggle flipped, a thing picked up): on a
    /// strip over the map's bottom row.
    Toast,
    /// A warning or an error for a moment (the save failed): in a box at
    /// the map's bottom left, wrapped to the map's width.
    Warning,
}

/// The toggles' row over the help (0445): the danger-zone hint (after the
/// zoom hint, where the map can zoom) from where the help starts, and the
/// auto-end hint starting in the cell where the help's end-turn hint
/// starts. Columns count the frame's cells from where the help starts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TogglesView {
    /// The zoom and danger-zone hints, at cell 0.
    pub left: StyledText,
    /// The auto-end hint and its cell; `None` if it can't fit on the row.
    pub auto_end: Option<(StyledText, usize)>,
}

impl TogglesView {
    /// The row for `left` and `auto_end` as `widths` measure them,
    /// auto-end in cell `end_turn`; one separator after `left` instead if
    /// that would overlap `left` or run off the row, and left out if it
    /// doesn't fit there either.
    pub fn new(
        left: StyledText,
        auto_end: StyledText,
        end_turn: usize,
        widths: &CellWidths,
    ) -> Self {
        let after = left.width(widths) + StyledText::from(SEPARATOR).width(widths);
        let fits = |column: usize| column + auto_end.width(widths) <= Self::ROOM;
        let column = if end_turn >= after && fits(end_turn) {
            Some(end_turn)
        } else {
            fits(after).then_some(after)
        };
        Self {
            left,
            auto_end: column.map(|c| (auto_end, c)),
        }
    }

    /// The cells the row has for its text: the bar's width, less a blank
    /// cell at each end.
    pub const ROOM: usize = HELP_BAR.w.unsigned_abs() as usize - 2;
}
