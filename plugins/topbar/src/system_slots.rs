//! Pure battery-percentage font sizing for the bar's right-side status group.
//! (The slot geometry itself is `tray_grid::Grid` now; this keeps only the font rule.)

/// Battery percentage font size (logical px), from the bar's `FontPct` (0 or 100 = 13 px base).
/// Deliberately smaller than `f_txt` so the digits sit like Windows' own tray text.
pub(crate) fn battery_pct_px(font_pct: i32) -> i32 {
    let base = if font_pct == 0 { 100 } else { font_pct };
    // 11 px at 100 %: smaller than the bar's 13 px text, close to Windows' tray percentage
    (11 * base / 100).max(7)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn battery_pct_scales_with_font_pct() {
        assert_eq!(battery_pct_px(0), 11); // default (FontPct unset)
        assert_eq!(battery_pct_px(100), 11);
        assert_eq!(battery_pct_px(120), 13);
        assert!(battery_pct_px(0) < 13, "smaller than the bar's 13 px text");
    }
}
