//! What the Guides list shows (ticket 0458, ADR-0054): every topic by
//! title, which is highlighted, and that one's text. Built by
//! [`GuidesScreen::list_view`](super::super::guides::GuidesScreen::list_view).

use crate::prelude::*;
use shuyi_ui::text::StyledText;

use crate::glyph_buffer::GlyphBuffer;

/// The whole Guides screen: the list over the map and the side panel, the
/// help and the debug hint. Built by
/// [`GuidesScreen::view`](super::super::guides::GuidesScreen::view).
#[derive(Debug, Clone, PartialEq)]
pub struct GuidesScreenView {
    /// The list.
    pub list: GuidesView,
    /// The help line: what the keys do, each key in a key span.
    pub help: StyledText,
    /// The debug tools' key, when they are on.
    pub debug_hint: Option<StyledText>,
}

/// The Guides list.
#[derive(Debug, Clone, PartialEq)]
pub struct GuidesView {
    /// Its title.
    pub title: String,
    /// Every topic's title, in list order.
    pub topics: Vec<String>,
    /// Which topic is highlighted.
    pub focus: usize,
    /// The first topic shown: the window keeps its place until the focus
    /// leaves it.
    pub first: usize,
    /// The highlighted topic's title, over its text.
    pub heading: String,
    /// The highlighted topic's text, its keys named, one entry per line;
    /// a lesson's checklist follows its text after an empty line.
    pub lines: Vec<String>,
    /// Its picture's frame now (ticket 0469): the part of its staged
    /// game's screen the box shows, painted by the game's own skins; `None`
    /// if it has none, or pictures aren't shown here.
    pub picture: Option<GlyphBuffer>,
}
