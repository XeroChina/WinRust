//! Horizontal and vertical system status group painting on the shared tray grid.

use super::*;

/// Paints the horizontal system status group (language, network, volume, PC battery, connected devices) on one grid.
/// Battery and device percentages are small labels under their icons, so every item takes one icon slot.
pub(crate) unsafe fn paint_system_h(dc: HDC, l: &Layout, hot: i32, top: i32, bot: i32, _f_txt: HFONT, f_bold: HFONT) {
    let g = metrics();
    let cell = |x: i32, len: i32| RECT { left: x, top, right: x + len, bottom: bot };
    let mid = (top + bot) / 2;
    let tb = RECT { left: l.sys.0, top, right: l.sys.1, bottom: bot };
    let lw = sc(lang_slot());
    if lw > 0 {
        glow(dc, LANG, hot == LANG, cell(tb.left, lw), pal().bg, pal().hover, sc(8));
    }
    let devs = crate::devbat::list();
    let (pct, ac) = BAT.get();
    let (nw, vw) = (sc(net_slot()), sc(vol_slot()));
    let has_grp = nw > 0 || vw > 0 || pct >= 0 || !devs.is_empty();
    let grp = RECT { left: tb.left + lw + if lw > 0 { sc(2) } else { 0 }, top, right: tb.right, bottom: bot };
    let (tg, pg) = (
        hv(SYS_GRP, matches!(hot, WIFI_I | VOL_I | BAT_I | DEV_I) || matches!(fly::open_kind(), Some(fly::Kind::Quick | fly::Kind::Volume | fly::Kind::Mixer | fly::Kind::Wifi))),
        press_t(WIFI_I).max(press_t(VOL_I)).max(press_t(BAT_I)),
    );
    if has_grp && (tg > 0.01 || pg > 0.0) {
        fill(dc, grp, mix(mix(pal().bg, tray::hover::color(), tg), pal().accent, 0.5 * pg), sc(8));
    }
    if lw > 0 {
        SelectObject(dc, f_bold);
        paint_language(dc, cell(tb.left, lw), pal().text);
    }
    let themed = opt(Opt::SystemIcons) != 0;
    let icon_side = glyph_px_for_dpi(display_scale(), g.icon);
    let slot_px = sc(g.slot);
    let pct_px = sc(g.pct).min(slot_px);
    let show_pct = opt(Opt::NoBatteryPct) == 0;
    // An icon with a percentage under it sits a little above the bar's middle; a lone icon stays centred.
    let icon_cell = |x: i32, below: bool| if below { RECT { left: x, top, right: x + slot_px, bottom: bot - sc(10) } } else { cell(x, slot_px) };
    let pct_cell = |x: i32| {
        let left = x + (slot_px - pct_px) / 2;
        RECT { left, top: mid, right: left + pct_px, bottom: bot }
    };
    let label = |x: i32, s: &str, col: u32| {
        SelectObject(dc, crate::paint::bar_fonts_battery());
        ink_text(dc, s, pct_cell(x), col, DT_CENTER);
    };
    let mut x = tb.left + lw;
    let link = net();
    let net_pct = if let Link::Wifi(q) = link { Some(q) } else { None };
    if nw > 0 {
        let ic = icon_cell(x, net_pct.is_some());
        let cy = (ic.top + ic.bottom) / 2;
        if !(themed && crate::status::themes::network(dc, x + nw / 2, cy, icon_side, pal().text)) {
            let (ng, nc) = net_glyph(link);
            ink_glyph(dc, ng, ic, nc.unwrap_or(pal().text));
        }
        if let Some(q) = net_pct {
            label(x, &format!("{q}%"), pal().text);
        }
        x += nw;
    }
    let (vol, muted) = VOL.get();
    let vol_pct = (vol >= 0).then_some(vol);
    if vw > 0 {
        let ic = icon_cell(x, vol_pct.is_some());
        let cy = (ic.top + ic.bottom) / 2;
        if !(themed && crate::status::themes::speaker(dc, x + vw / 2, cy, icon_side, pal().text)) {
            ink_glyph(dc, vol_glyph(vol, muted), ic, if muted { BAD } else { pal().text });
        }
        if let Some(v) = vol_pct {
            label(x, &format!("{v}%"), pal().text);
        }
        x += vw;
    }
    if pct >= 0 {
        let col = battery_color(pct, ac, SAVER.load(Relaxed), pal().text);
        let ic = icon_cell(x, show_pct);
        let cy = (ic.top + ic.bottom) / 2;
        if !(themed && crate::status::themes::battery(dc, x + slot_px / 2, cy, icon_side, col)) {
            ink_glyph(dc, bat_glyph(pct, ac), ic, col);
        }
        if show_pct {
            label(x, &format!("{pct}%"), pal().text);
        }
        x += slot_px;
    }
    for d in devs {
        ink_glyph(dc, d.glyph, icon_cell(x, true), pal().text);
        label(x, &format!("{}%", d.pct), if d.pct <= 15 { BAD } else { pal().text });
        x += slot_px;
    }
}

/// Paints the vertical side-bar system status group (language, network, volume, PC battery) on the same grid.
pub(crate) unsafe fn paint_system_v(dc: HDC, sys: (i32, i32), hot: i32, lft: i32, rgt: i32, f_small: HFONT, f_bold: HFONT) {
    let g = metrics();
    let cx = (lft + rgt) / 2;
    let cell = |y: i32, len: i32| RECT { left: lft, top: y, right: rgt, bottom: y + len };
    let lw = sc(lang_slot());
    if lw > 0 {
        glow(dc, LANG, hot == LANG, cell(sys.0, lw), pal().bg, pal().hover, sc(8));
    }
    let (pct, ac) = BAT.get();
    let (nw, vw) = (sc(net_slot()), sc(vol_slot()));
    let has_grp = nw > 0 || vw > 0 || pct >= 0;
    let grp_y = sys.0 + lw + if lw > 0 { sc(2) } else { 0 };
    let grp = cell(grp_y, (sys.1 - grp_y).max(0));
    let (tg, pg) = (
        hv(SYS_GRP, matches!(hot, WIFI_I | VOL_I | BAT_I | DEV_I) || matches!(fly::open_kind(), Some(fly::Kind::Quick | fly::Kind::Volume | fly::Kind::Mixer | fly::Kind::Wifi))),
        press_t(WIFI_I).max(press_t(VOL_I)).max(press_t(BAT_I)),
    );
    if has_grp && (tg > 0.01 || pg > 0.0) {
        fill(dc, grp, mix(mix(pal().bg, tray::hover::color(), tg), pal().accent, 0.5 * pg), sc(8));
    }
    if lw > 0 {
        SelectObject(dc, f_bold);
        paint_language(dc, cell(sys.0, lw), pal().text);
    }
    let themed = opt(Opt::SystemIcons) != 0;
    let icon_side = glyph_px_for_dpi(display_scale(), g.icon);
    let mut y = sys.0 + lw;
    if nw > 0 {
        if !(themed && crate::status::themes::network(dc, cx, y + nw / 2, icon_side, pal().text)) {
            let (ng, nc) = net_glyph(net());
            ink_glyph(dc, ng, cell(y, nw), nc.unwrap_or(pal().text));
        }
        y += nw;
    }
    if vw > 0 {
        if !(themed && crate::status::themes::speaker(dc, cx, y + vw / 2, icon_side, pal().text)) {
            let (vol, muted) = VOL.get();
            ink_glyph(dc, vol_glyph(vol, muted), cell(y, vw), if muted { BAD } else { pal().text });
        }
        y += vw;
    }
    if pct >= 0 {
        let slot_px = sc(g.slot);
        let col = battery_color(pct, ac, SAVER.load(Relaxed), pal().text);
        if !(themed && crate::status::themes::battery(dc, cx, y + slot_px / 2, icon_side, col)) {
            ink_glyph(dc, bat_glyph(pct, ac), cell(y, slot_px), col);
        }
        if opt(Opt::NoBatteryPct) == 0 {
            SelectObject(dc, f_small);
            ink_text(dc, &format!("{pct}%"), cell(y + slot_px, sc(VERT_BAT_PCT_H)), pal().text, DT_CENTER);
        }
    }
}
