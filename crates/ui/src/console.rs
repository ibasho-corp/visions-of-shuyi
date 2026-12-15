//! The console sizes this game picks (ADR-0070 §6). The console itself
//! and fitting it to a window are Shuyi Engine's
//! (`shuyi_ui::frame::console`, ticket 1108); the game fills the window
//! by a fraction ([`ScaleMode::Fit`], ticket 1320, ADR-0138), and the PC's
//! console is 16:9 (ticket 0267, ADR-0145).

pub use shuyi_ui::frame::console::{
    ConsoleSpec, Factor, Layout, Placement, ScaleMode, frame_of, layout, place,
};

/// This game's console sizes, as `ConsoleSpec::PC` and
/// `ConsoleSpec::PLAYDATE` (import the trait to name them).
pub trait ConsoleSizes {
    /// The PC (and web) console: 114 × 32 cells of 8 × 16 pixels, a
    /// 912 × 512 picture, 16:9 to within a pixel (ticket 0267, ADR-0145).
    /// Screens are placed from its size ([`PC_COLS`], [`PC_ROWS`]), never
    /// from cell numbers of their own.
    const PC: ConsoleSpec;

    /// The Playdate's 400 × 240 screen: 50 × 15 cells of 8 × 16 pixels
    /// (`docs/design/playdate.md`, *Size*).
    const PLAYDATE: ConsoleSpec;
}

impl ConsoleSizes for ConsoleSpec {
    const PC: ConsoleSpec = ConsoleSpec::text(114, 32);
    const PLAYDATE: ConsoleSpec = ConsoleSpec::text(50, 15);
}

/// The PC console's columns, for a screen's layout placed from the
/// console's size (ticket 0267).
#[allow(clippy::cast_lossless)] // `i32::from` isn't `const`.
pub const PC_COLS: i32 = ConsoleSpec::PC.cols as i32;

/// The PC console's rows, as [`PC_COLS`].
#[allow(clippy::cast_lossless)] // `i32::from` isn't `const`.
pub const PC_ROWS: i32 = ConsoleSpec::PC.rows as i32;

/// The whole PC console, in cells.
pub const PC_SCREEN: crate::glyph_buffer::Rect =
    crate::glyph_buffer::Rect::new(0, 0, PC_COLS, PC_ROWS);

#[cfg(test)]
mod tests {
    use super::*;

    fn l(scale: u32, offset_x: f32, offset_y: f32) -> Layout {
        Layout {
            scale,
            offset_x,
            offset_y,
        }
    }

    #[test]
    fn the_pc_console_fits_1080p_at_2x() {
        assert_eq!(ConsoleSpec::PC.px(), (912, 512));
        assert_eq!(ConsoleSpec::PC.cell_px(), (8, 16));
        assert_eq!((PC_COLS, PC_ROWS), (114, 32));
        assert_eq!(layout(ConsoleSpec::PC, 912.0, 512.0), l(1, 0.0, 0.0));
        // 1080p: 2x (1824x1024), bars of 48 px left/right and 28 top/bottom.
        assert_eq!(layout(ConsoleSpec::PC, 1920.0, 1080.0), l(2, 48.0, 28.0));
    }

    /// The picture is 16:9 to within a pixel of its height (ticket 0267):
    /// 912 × 512 against 16:9's 912 × 513.
    #[test]
    fn the_pc_console_is_16_by_9() {
        let (w, h) = ConsoleSpec::PC.px();
        assert_eq!(w * 9 / 16, h + 1);
    }

    /// `Fit` and the whole scale (`layout`, `Integer`) side by side at the
    /// window sizes players have (ticket 1320): `Fit` uses at least 90 %
    /// of one side everywhere, and keeps the sharp whole scale where that
    /// is already 90 % of the fit (1080p, 4K). Placed by the game's own
    /// default. The 16:9 picture (ticket 0267) fills a 16:9 window's width,
    /// a pixel or two of height left over, and the Steam Deck's 1280 × 800
    /// has thin bars at the top and bottom (ticket 0935).
    #[test]
    fn the_pc_console_fills_common_windows() {
        /// A window, today's whole scale in it, and `Fit`'s picture
        /// (w × h) and scale.
        struct Row {
            window: (u16, u16),
            whole: u32,
            size: (u32, u32),
            scale: Factor,
        }
        let frame = frame_of(ConsoleSpec::PC);
        let row = |window, whole, size, scale| Row {
            window,
            whole,
            size,
            scale,
        };
        let fraction = |num| Factor { num, den: 912 };
        let default =
            <crate::settings::ShuyiSettings as crate::settings::GameSettings>::DEFAULT_SCALE;
        assert_eq!(default, ScaleMode::Fit);
        let rows = [
            row((1280, 720), 1, (1280, 718), fraction(1280)),
            row((1366, 768), 1, (1366, 766), fraction(1366)),
            row((1600, 900), 1, (1600, 898), fraction(1600)),
            // The Steam Deck in Game Mode (ticket 0935): × 1.40.
            row((1280, 800), 1, (1280, 718), fraction(1280)),
            row((1920, 1080), 2, (1824, 1024), Factor::whole(2)),
            row((2560, 1440), 2, (2560, 1437), fraction(2560)),
            row((3840, 2160), 4, (3648, 2048), Factor::whole(4)),
            // Narrower than the picture: drawn under × 1.
            row((800, 600), 1, (800, 449), fraction(800)),
            row((912, 512), 1, (912, 512), Factor::whole(1)),
        ];
        for Row {
            window: (width, height),
            whole,
            size,
            scale,
        } in rows
        {
            let today = layout(ConsoleSpec::PC, f32::from(width), f32::from(height));
            let window = (u32::from(width), u32::from(height));
            assert_eq!(today.scale, whole, "{window:?}");
            let fit = place(default, frame, window);
            assert_eq!((fit.w, fit.h), size, "{window:?}");
            assert_eq!(fit.scale, scale, "{window:?}");
            let fills = |used: u32, of: u32| used * 10 >= of * 9;
            assert!(
                fills(fit.w, window.0) || fills(fit.h, window.1),
                "{window:?}: {fit:?}"
            );
            // Centred in the window, a leftover odd pixel on the right.
            let centred = |edge: i32, used: u32, of: u32| {
                (2 * i64::from(edge) + i64::from(used)).abs_diff(i64::from(of)) <= 1
            };
            assert!(centred(fit.x, fit.w, window.0), "{window:?}: {fit:?}");
            assert!(centred(fit.y, fit.h, window.1), "{window:?}: {fit:?}");
        }
        // The whole scale at 1280 × 720 (1×) fills 71 % of the height,
        // 71 % of the width: under 90 % of either.
        let today = layout(ConsoleSpec::PC, 1280.0, 720.0);
        assert_eq!(today, l(1, 184.0, 104.0));
    }

    #[test]
    fn the_playdate_console_fits_its_own_size() {
        let pd = ConsoleSpec::PLAYDATE;
        assert_eq!(pd.px(), (400, 240));
        assert_eq!(pd.cell_px(), (8, 16));
        assert_eq!(layout(pd, 400.0, 240.0), l(1, 0.0, 0.0));
        // The PC's 1080p window takes it at 4x: 1600 × 960, bars of 160 and 60.
        assert_eq!(layout(pd, 1920.0, 1080.0), l(4, 160.0, 60.0));
    }
}
