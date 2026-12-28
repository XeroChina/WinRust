//! Pure slot geometry for the bar's right-side system/status group.
//! The Windows 11-style bar uses fixed slots; connected-device text is measured at paint time.

/// Space before and after a status item, in logical px. 8 px per side gives a 16 px net gap.
pub(crate) const STATUS_GAP: i32 = 8;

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
    fn device_slots_sum_in_table_order() {
        assert_eq!(device_slots(0), 0);
        assert_eq!(device_slots(2), 108);
    }
}
