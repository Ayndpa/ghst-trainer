//! The menu's look in one place: colours, sizes, fonts and the key-repeat timings.
//!
//! Today's values are GHST's dark theme with a purple accent (the same numbers `paint` and `input`
//! used through v0.2.3). A later design spec should change only [`Theme::CURRENT`] (or swap it);
//! the painter and the input repeat read from here and should not hard-code a second copy.

use std::time::Duration;

/// Straight RGBA.
pub type Colour = [u8; 4];

/// One look: everything the painter and the input repeat use that a design spec would change.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Theme {
    /// Sizes at a 1080-line picture, in pixels.
    pub left: f32,
    pub top: f32,
    pub width: f32,
    pub header: f32,
    pub subtitle: f32,
    pub row: f32,
    pub arrows: f32,
    pub gap: f32,
    pub line: f32,
    pub pad: f32,
    pub title_px: f32,
    pub body_px: f32,
    pub caption_px: f32,
    /// Lines of help at most.
    pub help_lines: usize,
    pub banner_top: Colour,
    pub banner_bottom: Colour,
    pub bar: Colour,
    pub caption: Colour,
    pub white: Colour,
    pub row_dark: Colour,
    pub row_selected: Colour,
    pub text_selected: Colour,
    pub dim_on_dark: Colour,
    pub dim_on_selected: Colour,
    pub toggle_on: Colour,
    pub help_box: Colour,
    /// The selected row's lighter left edge.
    pub accent: Colour,
    pub warn: Colour,
    /// Held this long, a key starts repeating, then at `key_rate`, and faster still once held
    /// `key_fast_after`.
    pub key_delay: Duration,
    pub key_rate: Duration,
    pub key_fast_after: Duration,
    pub key_fast_rate: Duration,
    /// A second open or close this soon after one is a bounce.
    pub toggle_gap: Duration,
}

impl Theme {
    /// The look shipping now: dark, purple accent, VIper's layout sizes.
    pub const CURRENT: Theme = Theme {
        left: 28.0,
        top: 28.0,
        width: 432.0,
        header: 108.0,
        subtitle: 34.0,
        row: 36.0,
        arrows: 28.0,
        gap: 4.0,
        line: 3.0,
        pad: 10.0,
        title_px: 56.0,
        body_px: 20.0,
        caption_px: 18.0,
        help_lines: 3,
        banner_top: [124, 58, 237, 255],
        banner_bottom: [40, 12, 92, 255],
        bar: [8, 6, 14, 235],
        caption: [192, 162, 255, 255],
        white: [255, 255, 255, 255],
        row_dark: [14, 12, 20, 205],
        row_selected: [109, 40, 217, 240],
        text_selected: [255, 255, 255, 255],
        dim_on_dark: [120, 112, 138, 255],
        dim_on_selected: [200, 184, 232, 255],
        toggle_on: [168, 120, 255, 255],
        help_box: [8, 6, 14, 205],
        accent: [196, 170, 255, 255],
        warn: [255, 192, 84, 255],
        key_delay: Duration::from_millis(320),
        key_rate: Duration::from_millis(75),
        key_fast_after: Duration::from_millis(1600),
        key_fast_rate: Duration::from_millis(35),
        toggle_gap: Duration::from_millis(200),
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shipping_look_is_the_v0_2_purple_dark_theme() {
        let t = Theme::CURRENT;
        assert_eq!(t.width, 432.0);
        assert_eq!(t.row, 36.0);
        assert_eq!(t.banner_top, [124, 58, 237, 255]);
        assert_eq!(t.accent, [196, 170, 255, 255]);
        assert_eq!(t.key_delay, Duration::from_millis(320));
    }
}
