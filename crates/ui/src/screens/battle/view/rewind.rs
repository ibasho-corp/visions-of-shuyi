//! What the rewind screen shows (ticket 0307, ADR-0054): the past actions,
//! newest first, the charges left and the question before a rewind. Built
//! by [`RewindScreen::list_view`](super::super::rewind::RewindScreen::list_view).

use crate::prelude::*;
use shuyi_ui::text::StyledText;

use trpg_core::{Grid, TerrainId};

use crate::map_view::MapScene;
use crate::tips::LessonView;

/// The whole rewind screen: the map as it was just before the highlighted
/// action, the list over the side panel, the lesson about rewinding, the
/// help and the debug hint. Built by
/// [`RewindScreen::view`](super::super::rewind::RewindScreen::view).
#[derive(Debug, Clone)]
pub struct RewindScreenView {
    /// What is on the visible map (ADR-0038): the map skin paints it.
    pub scene: MapScene,
    /// The whole map's terrain (ticket 1356): where what stands on more
    /// than one tile (a tree) is placed, however the view is scrolled.
    /// `None`: the scene's own tiles.
    pub map: Option<Grid<TerrainId>>,
    /// The list.
    pub list: RewindView,
    /// The lesson about rewinding, while one is on screen.
    pub lesson: Option<LessonView>,
    /// The help line: what the keys do now, each key in a key span.
    pub help: StyledText,
    /// The debug tools' key, when they are on.
    pub debug_hint: Option<StyledText>,
}

/// The rewind screen's list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RewindView {
    /// Its title.
    pub title: String,
    /// The charges left (`2 of 3 charges left`), or that none are.
    pub charges: String,
    /// Whether no charge is left.
    pub spent: bool,
    /// The past actions, newest first, one line each.
    pub entries: Vec<String>,
    /// Which entry is highlighted.
    pub focus: usize,
    /// What is said when there is nothing to go back to; `None` when there
    /// is.
    pub nothing: Option<String>,
    /// The question before a rewind, while it is asked.
    pub prompt: Option<String>,
}
