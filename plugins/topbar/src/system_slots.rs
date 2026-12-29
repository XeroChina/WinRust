//! Pure battery-percentage font sizing for the bar's right-side status group.
//! (The slot geometry itself is `tray_grid::Grid` now; this keeps only the font rule.)

/// Battery percentage font size (logical px), from the bar's `FontPct` (0 or 100 = 13 px base).
/// A small sub-label under the icon, narrow enough that the percentage never widens the icon slot.
pub(crate) fn battery_pct_px(font_pct: i32) -> i32 {
    let base = if font_pct == 0 { 100 } else { font_pct };
    // 6 px at 100 %: a small sub-label under the icon, no wider than the icon itself
    (6 * base / 100).max(4)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn battery_pct_scales_with_font_pct() {
        assert_eq!(battery_pct_px(0), 6); // default (FontPct unset)
        assert_eq!(battery_pct_px(100), 6);
        assert_eq!(battery_pct_px(120), 7);
        assert!(battery_pct_px(0) < 13, "smaller than the bar's 13 px text");
    }
}
