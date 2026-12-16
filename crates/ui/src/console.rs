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
    /// The PC (and web) console: 160 × 45 cells of 8 × 16 pixels, a
    /// 1280 × 720 picture (ticket 0267, ADR-0145).
    /// Screens are placed from its size ([`PC_COLS`], [`PC_ROWS`]), never
    /// from cell numbers of their own.
    const PC: ConsoleSpec;

    /// The Playdate's 400 × 240 screen: 50 × 15 cells of 8 × 16 pixels
    /// (`docs/design/playdate.md`, *Size*).
    const PLAYDATE: ConsoleSpec;
}

impl ConsoleSizes for ConsoleSpec {
    const PC: ConsoleSpec = ConsoleSpec::text(160, 45);
    const PLAYDATE: ConsoleSpec = ConsoleSpec::text(50, 15);
}

/// The PC console's columns, for a screen's layout placed from the
/// console's size (ticket 0267).
#[allow(clippy::cast_lossless)] // `i32::from` isn't `const`.
pub const PC_COLS: i32 = ConsoleSpec::PC.cols as i32;

/// The PC console's rows, as [`PC_COLS`].
#[allow(clippy::cast_lossless)] // `i32::from` isn't `const`.
pub const PC_ROWS: i32 = ConsoleSpec::PC.rows as i32;

/// How many rows down a screen laid out as a block of `rows` rows goes to
/// sit in the middle of the PC console.
pub const fn centred_down(rows: i32) -> i32 {
    (PC_ROWS - rows) / 2
}

/// The rows a screen's boxes take from its top part (`top` rows above,
/// `bottom` below) to the console's bottom: what a list's box grows to.
pub const fn rows_between(top: i32, bottom: i32) -> i32 {
    PC_ROWS - top - bottom
}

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
    fn the_pc_console_is_a_1280_by_720_picture() {
        assert_eq!(ConsoleSpec::PC.px(), (1280, 720));
        assert_eq!(ConsoleSpec::PC.cell_px(), (8, 16));
        assert_eq!((PC_COLS, PC_ROWS), (160, 45));
        assert_eq!(layout(ConsoleSpec::PC, 1280.0, 720.0), l(1, 0.0, 0.0));
        // The whole scale at 1080p is 1x, in bars of 320 and 180: `Fit`
        // draws it x 1.5 instead (below).
        assert_eq!(layout(ConsoleSpec::PC, 1920.0, 1080.0), l(1, 320.0, 180.0));
    }

    /// 16:9 exactly, and a whole number of times smaller than 720p, 1440p
    /// and 4K (ticket 0267): art at an even zoom is whole screen pixels
    /// at x 1, x 1.5, x 2 and x 3.
    #[test]
    fn the_pc_console_is_16_by_9_and_divides_the_common_screens() {
        let (w, h) = ConsoleSpec::PC.px();
        assert_eq!(w * 9, h * 16);
        for (screen_h, halves) in [(720, 2), (1080, 3), (1440, 4), (2160, 6)] {
            assert_eq!(h * halves, screen_h * 2, "{screen_h}");
        }
    }

    /// `Fit` and the whole scale (`layout`, `Integer`) side by side at the
    /// window sizes players have (ticket 1320): `Fit` uses at least 90 %
    /// of one side everywhere, and keeps the whole scale where that is
    /// already 90 % of the fit. Placed by the game's own default. The
    /// 1280 × 720 picture (ticket 0267) fills every 16:9 window, at a whole
    /// scale on 720p, 1440p and 4K and x 1.5 on 1080p; the Steam Deck's
    /// 1280 × 800 has thin bars at the top and bottom (ticket 0935).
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
        let fraction = |num| Factor { num, den: 1280 };
        let default =
            <crate::settings::ShuyiSettings as crate::settings::GameSettings>::DEFAULT_SCALE;
        assert_eq!(default, ScaleMode::Fit);
        let rows = [
            row((1280, 720), 1, (1280, 720), Factor::whole(1)),
            row((1366, 768), 1, (1280, 720), Factor::whole(1)),
            row((1600, 900), 1, (1600, 900), fraction(1600)),
            // The Steam Deck in Game Mode (ticket 0935): x 1, thin bars
            // at the top and bottom.
            row((1280, 800), 1, (1280, 720), Factor::whole(1)),
            row((1920, 1080), 1, (1920, 1080), fraction(1920)),
            row((2560, 1440), 2, (2560, 1440), Factor::whole(2)),
            row((3840, 2160), 3, (3840, 2160), Factor::whole(3)),
            // Narrower than the picture: drawn under x 1.
            row((800, 600), 1, (800, 450), fraction(800)),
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
        // The whole scale at 1080p (1x) fills 67 % of each side: under
        // 90 %, so `Fit` draws x 1.5.
        let today = layout(ConsoleSpec::PC, 1920.0, 1080.0);
        assert_eq!(today, l(1, 320.0, 180.0));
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
