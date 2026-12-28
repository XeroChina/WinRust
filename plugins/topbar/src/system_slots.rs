//! Pure slot geometry for the bar's right-side system/status group.
//! The Windows 11-style bar uses fixed slots; connected-device text is measured at paint time.

/// Space before and after a status item, in logical px. 8 px per side gives a 16 px net gap.
pub(crate) const STATUS_GAP: i32 = 8;

/// Battery percentage font size (logical px), from the bar's `FontPct` (0 or 100 = 13 px base).
/// Deliberately smaller than `f_txt` so the digits sit like Windows' own tray text.
pub(crate) fn battery_pct_px(font_pct: i32) -> i32 {
    let base = if font_pct == 0 { 100 } else { font_pct };
    // 11 px at 100 %: smaller than the bar's 13 px text, close to Windows' tray percentage
    (11 * base / 100).max(7)
}

/// Battery percentage slot width (one device's 100% text fits with no extra hole).
pub(crate) const BATTERY_PCT_SLOT: i32 = 32;

/// Connected device slot (glyph + percentage), in logical px.
pub(crate) const DEVICE_SLOT: i32 = 54;

/// Device slot layout: glyph at x, percentage starts after the glyph + gap.
pub(crate) fn device_slots(device_count: usize) -> i32 {
    device_count as i32 * DEVICE_SLOT
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_gap_is_usable_without_a_hole() {
        assert!(STATUS_GAP >= 8 && STATUS_GAP <= 12);
    }

    #[test]
    fn battery_pct_scales_with_font_pct() {
        assert_eq!(battery_pct_px(0), 11); // default (FontPct unset)
        assert_eq!(battery_pct_px(100), 11);
        assert_eq!(battery_pct_px(120), 13);
        assert!(battery_pct_px(0) < 13, "smaller than the bar's 13 px text");
    }

    #[test]
    fn device_slots_sum_in_table_order() {
        assert_eq!(device_slots(0), 0);
        assert_eq!(device_slots(2), 108);
    }
}
