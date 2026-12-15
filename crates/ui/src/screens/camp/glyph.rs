//! The glyph look of the Camp screen: paints a [`CampView`] as a centred
//! heading, the sections' menu box on the left and the list in a panel on
//! the right, under its title (or what is said instead of an empty list),
//! the help line at the bottom. Everything about the look lives here;
//! nothing here decides what the screen shows (ADR-0054).

use super::view::CampView;
use crate::color::UiColor;
use crate::console::PC_COLS;
use crate::frames;
use crate::glyph_buffer::{BoxStyle, Cell, GlyphBuffer, PanelLook, Rect};
use crate::screen::Ctx;
use crate::screens::print_centered;
use shuyi_ui::screens::print_centered_styled;

/// Row of the heading.
const HEADING_ROW: i32 = 2;
/// Where the sections' menu box starts.
pub(super) const SECTIONS: (i32, i32) = (4, 6);
/// The list's panel.
pub(super) const PANEL: Rect = Rect::new(28, 5, PC_COLS - 32, crate::console::rows_between(5, 3));

/// Paints `view` over the whole of `buf`.
pub fn paint(ctx: &Ctx, view: &CampView, buf: &mut GlyphBuffer) {
    let c = |u| ctx.palette.get(u);
    let black = c(UiColor::Black);
    buf.fill_rect(buf.bounds(), Cell::new(' ', c(UiColor::Text), black));
    print_centered(
        buf,
        HEADING_ROW,
        &view.heading,
        c(UiColor::TextHighlight),
        black,
    );
    frames::paint_menu(ctx, &view.sections, buf, SECTIONS, frames::PANEL);
    let border = if view.sections_focused {
        UiColor::TextDim
    } else {
        UiColor::PanelBorder
    };
    let look = PanelLook::new(BoxStyle::Single, c(UiColor::Text), black)
        .with_border(c(border))
        .with_title(c(UiColor::TextHighlight));
    let look = frames::framed(ctx, frames::PANEL, look);
    let title = Some(view.list_title.as_str()).filter(|t| !t.is_empty());
    buf.panel(PANEL, &look, title);
    let x = PANEL.x + 2;
    match &view.list {
        Some(list) => {
            // Its frame would touch the panel's: in the picture look it
            // has none (1460, *Windows (the picture look)*).
            frames::paint_menu_bare(ctx, list, buf, (x, PANEL.y + 1));
        }
        None => {
            buf.print(x, PANEL.y + 2, &view.empty, c(UiColor::TextDim), look.bg);
        }
    }
    let bottom = i32::from(buf.height()) - 1;
    print_centered_styled(
        buf,
        bottom,
        &view.help,
        ctx.palette.text_colors_on(c(UiColor::TextDim), black),
    );
}
