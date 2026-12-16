//! What the shop screen shows (ticket 0409, ADR-0054): the shop and the
//! party's gold, its tabs, the lines of the tab shown and which is
//! highlighted. Built by
//! [`ShopScreen::view`](super::super::shop::ShopScreen::view).

use crate::prelude::*;
use crate::widgets::AskView;
use shuyi_ui::text::StyledText;

/// The whole shop screen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShopScreenView {
    /// The shop's name (`Armory`).
    pub shop: String,
    /// The party's gold after what was chosen (`Gold 1 250`).
    pub gold: String,
    /// The unit shopping.
    pub unit: String,
    /// The tabs' names.
    pub tabs: Vec<String>,
    /// Which tab is shown.
    pub tab: usize,
    /// The tab's lines.
    pub lines: Vec<ShopLineView>,
    /// Which line is highlighted.
    pub focus: usize,
    /// The first line shown: the window keeps its place until the focus
    /// leaves it.
    pub first: usize,
    /// What a tab with no lines says.
    pub empty: String,
    /// The confirmation of a sale, while one is asked about.
    pub selling: Option<SellConfirmView>,
    /// The question before selling a special weapon, while it is asked.
    pub special: Option<AskView<bool>>,
    /// The help line: what the keys do, each key in a key span.
    pub help: StyledText,
    /// The debug tools' key, when they are on.
    pub debug_hint: Option<StyledText>,
}

// engine-friction: engine#3205, moves (game 1215 deletes it)
/// The confirmation of a sale: what, how many, for how much.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SellConfirmView {
    /// What is asked (`Sell Potion?`).
    pub question: String,
    /// How many are to be sold.
    pub count: usize,
    /// How many there are.
    pub max: usize,
    /// What they bring (`For 300 gold`).
    pub gold: String,
}

/// One line of a tab.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShopLineView {
    /// The item, with how many there are if more than one.
    pub name: String,
    /// Its price, sell price or repair cost.
    pub gold: String,
    /// What the item is (`Mt 5  Hit 90 …`), or the repair (`12/20 → 20/20`).
    pub detail: String,
    /// Whether it can be chosen; dimmed if not.
    pub enabled: bool,
    /// The item's icon (ticket 1382).
    pub icon: Option<crate::frames::icons::IconKind>,
}
