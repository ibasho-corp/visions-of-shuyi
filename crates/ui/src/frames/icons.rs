//! The icons before a weapon's or an item's name in the picture look
//! (ticket 1382; `docs/design/look-and-feel.md`, *Windows (the picture
//! look)*, question 5): ELV Games' item icons, one per weapon kind and
//! kind of item (`assets/ui/icons.ron`). A view names each listed thing's
//! [`IconKind`]; the skin leaves two cells before its name and draws the
//! icon there. In the glyph look or without the pictures there is no icon
//! and no gap.

use shuyi_assets::image::Picture;
pub use trpg_content::frames::icons::IconKind;
use trpg_core::item::{ItemId, ItemTable};

use super::{pictures, px};
use crate::glyph_buffer::{GlyphBuffer, Layer, Rect, Sprite};
use crate::screen::Ctx;

/// The cells an icon takes before a name: its 16 pixels.
pub const CELLS: i32 = 2;

/// The icon of `item` in `items`, if it is an item.
pub fn of_item(items: &ItemTable, item: &ItemId) -> Option<IconKind> {
    items.get(item).map(IconKind::of)
}

/// The picture of `kind` when the windows wear pictures and this build
/// has it.
pub fn icon(ctx: &Ctx, kind: Option<IconKind>) -> Option<Picture> {
    pictures(ctx)
        .then(|| ctx.game.content.frames.icons.get(kind?))
        .flatten()
}

/// Whether a list whose rows show `kinds` leaves room for icons: the
/// picture look with at least one of their pictures.
pub fn any(ctx: &Ctx, kinds: &[Option<IconKind>]) -> bool {
    kinds.iter().any(|&k| icon(ctx, k).is_some())
}

/// Draws `picture` on the [`CELLS`] cells from `(x, y)`.
pub fn draw(buf: &mut GlyphBuffer, picture: Picture, (x, y): (i32, i32)) {
    let Some(at) = px(buf, Rect::new(x, y, CELLS, 1)) else {
        return;
    };
    let side = i32::try_from(picture.rect.w.max(picture.rect.h)).unwrap_or(at.h);
    let dest = Rect::new(
        at.x + (at.w - side) / 2,
        at.y + (at.h - side) / 2,
        side,
        side,
    );
    buf.add_sprite(Sprite::new(
        picture.image,
        picture.rect.into(),
        dest,
        Layer::Under,
    ));
}

/// Draws the icon of `kind` on the [`CELLS`] cells from `(x, y)`, when
/// there is one ([`icon`]). Returns the cells it took: [`CELLS`], or 0.
pub fn draw_kind(ctx: &Ctx, buf: &mut GlyphBuffer, kind: Option<IconKind>, at: (i32, i32)) -> i32 {
    match icon(ctx, kind) {
        Some(picture) => {
            draw(buf, picture, at);
            CELLS
        }
        None => 0,
    }
}
