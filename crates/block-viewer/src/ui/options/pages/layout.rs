// Original copyright notices of the code this file ports or follows, from the
// Second Life viewer and Firestorm sources (indra/):
//   newview/llhudtext.cpp, newview/llhudtext.h
//     Copyright (C) 2010, Linden Research, Inc.
//     originally LGPL 2.1 only
// Firestorm's changes to these sources: Copyright (C) The Phoenix Firestorm
// Project, Inc. Translated to Rust and modified by the Block Viewer
// contributors from October 2026 on (dates in the Git history). LGPL 2.1 code
// is distributed here under GPL-3.0-or-later.
// See NOTICE.md.

//! Preferences › Layout: the bars and the windows (panel_preferences_UI.xml
//! and Block's islands), the hover tips of the world ("Hover Tips":
//! ShowHoverTips and what it enables) and what opens at startup.

use super::super::cx::{Cx, field, fields};

pub fn page(cx: &mut Cx, tab: usize) {
    use block_i18n::tr;
    match tab {
        0 => {
            cx.group(tr!("ui-options-bars"), |cx| {
                cx.toggle(
                    tr!("ui-options-streamer-mode"),
                    tr!("ui-options-streamer-mode-help"),
                    &field!(streamer_mode),
                );
                let streamer_off = !cx.s.streamer_mode;
                cx.subs(streamer_off, |cx| {
                    cx.toggle(
                        tr!("ui-options-streamer-immersive"),
                        tr!("ui-options-streamer-immersive-help"),
                        &field!(streamer.immersive),
                    );
                    cx.toggle(
                        tr!("ui-options-streamer-fullscreen"),
                        tr!("ui-options-streamer-fullscreen-help"),
                        &field!(streamer.fullscreen),
                    );
                    cx.toggle(
                        tr!("ui-options-streamer-hide-balance"),
                        tr!("ui-options-streamer-hide-balance-help"),
                        &field!(streamer.hide_balance),
                    );
                    cx.toggle(
                        tr!("ui-options-streamer-hide-hover-tips"),
                        tr!("ui-options-streamer-hide-hover-tips-help"),
                        &field!(streamer.hide_hover_tips),
                    );
                    cx.toggle(
                        tr!("ui-options-streamer-hide-name-tags"),
                        tr!("ui-options-streamer-hide-name-tags-help"),
                        &field!(streamer.hide_name_tags),
                    );
                    cx.toggle(
                        tr!("ui-options-streamer-hide-mouselook-esc"),
                        tr!("ui-options-streamer-hide-mouselook-esc-help"),
                        &field!(streamer.hide_mouselook_esc),
                    );
                    cx.toggle(
                        tr!("ui-options-streamer-hide-huds"),
                        tr!("ui-options-streamer-hide-huds-help"),
                        &field!(streamer.hide_huds),
                    );
                    cx.toggle(
                        tr!("ui-options-streamer-hide-chat-bar"),
                        tr!("ui-options-streamer-hide-chat-bar-help"),
                        &field!(streamer.hide_chat_bar),
                    );
                    cx.toggle(
                        tr!("ui-options-streamer-suppress-toasts"),
                        tr!("ui-options-streamer-suppress-toasts-help"),
                        &field!(streamer.suppress_toasts),
                    );
                });
                cx.toggle(tr!("bug-toolbar"), tr!("bug-toolbar-help"), &field!(show_bug_report));
                // the place island of the Block bars (also in its right-click menu)
                cx.toggle(
                    tr!("ui-options-place-bar-stretch"),
                    tr!("ui-options-place-bar-stretch-help"),
                    &field!(place_bar_stretch),
                );
                cx.toggle(
                    tr!("ui-options-place-bar-rights-text"),
                    tr!("ui-options-place-bar-rights-text-help"),
                    &field!(place_bar_rights_text),
                );
                // also in the favourites' own menus
                use crate::settings::FavoritesAccess;
                cx.choice(
                    tr!("ui-options-favorites-access"),
                    tr!("ui-options-favorites-access-help"),
                    &field!(favorites_access),
                    &[
                        (FavoritesAccess::Menu, tr!("favorites-access-menu"), false),
                        (FavoritesAccess::Row, tr!("favorites-access-row"), false),
                        (FavoritesAccess::Dock, tr!("favorites-access-dock"), false),
                    ],
                );
                // also in the system island's right click
                cx.toggle(
                    tr!("ui-options-traffic-indicator"),
                    tr!("ui-options-traffic-indicator-help"),
                    &field!(show_net_stats),
                );
                // panel_preferences_UI.xml "Show currency balance"; also the
                // balance's right click and the account island's
                cx.toggle(
                    tr!("ui-options-show-balance"),
                    tr!("ui-options-show-balance-help"),
                    &field!(show_balance),
                );
                // also a left click on the clock, and the island's right click
                use crate::settings::ClockZone;
                cx.choice(
                    tr!("ui-options-clock-zone"),
                    tr!("ui-options-clock-zone-help"),
                    &field!(system_island.clock_zone),
                    &[
                        (ClockZone::Slt, tr!("ui-options-clock-zone-slt"), false),
                        (ClockZone::Local, tr!("ui-options-clock-zone-local"), false),
                    ],
                );
                cx.toggle(
                    tr!("ui-options-clock-seconds"),
                    tr!("ui-options-clock-seconds-help"),
                    &field!(system_island.clock_seconds),
                );
                use crate::settings::ClockFormat;
                cx.choice(
                    tr!("ui-options-clock-format"),
                    tr!("ui-options-clock-format-help"),
                    &field!(system_island.clock_format),
                    &[
                        (ClockFormat::Auto, tr!("ui-options-clock-format-auto"), false),
                        (ClockFormat::H12, tr!("ui-options-clock-format-12"), false),
                        (ClockFormat::H24, tr!("ui-options-clock-format-24"), false),
                    ],
                );
            });
            cx.group(tr!("common-windows"), |cx| {
                // the interface's zoom has its own path, each frame
                cx.wide().row_with(
                    tr!("ui-options-interface-scale"),
                    tr!("ui-options-interface-scale-help"),
                    &field!(ui_scale),
                    |ui, s, st, r| {
                        r.ui_scale_changed |= st.interface_scale.show(ui, &mut s.ui_scale);
                        false
                    },
                );
                cx.toggle(
                    tr!("ui-options-snap-windows"),
                    tr!("ui-options-snap-windows-help"),
                    &field!(snap_windows),
                );
                cx.toggle(
                    tr!("ui-options-display-recovery"),
                    tr!("ui-options-display-recovery-help"),
                    &field!(window_display_recovery),
                );
                let p = cx.p;
                cx.row(
                    tr!("ui-options-windows-stop-at-edges"),
                    tr!("ui-options-windows-stop-at-edges-help"),
                    &fields!(windows_stop_left, windows_stop_right, windows_stop_bottom),
                    |ui, s| {
                        use crate::ui::widgets::checkbox;
                        checkbox(ui, &p, &mut s.windows_stop_left, tr!("ui-options-edge-left")).changed()
                            | checkbox(ui, &p, &mut s.windows_stop_right, tr!("ui-options-edge-right")).changed()
                            | checkbox(ui, &p, &mut s.windows_stop_bottom, tr!("ui-options-edge-bottom")).changed()
                    },
                );
                cx.combo(
                    tr!("ui-options-context-menu"),
                    tr!("ui-options-context-menu-help"),
                    &field!(use_pie_menu),
                    &[(false, tr!("ui-options-list-menu")), (true, tr!("ui-options-pie-menu"))],
                );
                cx.toggle(
                    tr!("ui-options-loading-backdrop"),
                    tr!("ui-options-loading-and-teleport-screens-show-your-last-view-blurred"),
                    &field!(loading_backdrop),
                );
                // panel_preferences_UI.xml "Use stand-alone windows for:"
                cx.toggle(
                    tr!("ui-options-landmarks-and-place-profiles"),
                    tr!("ui-options-separate-windows-for-landmarks-teleport-history-details-place-profiles"),
                    &field!(standalone_place_details),
                );
            });
        }
        1 => cx.group(tr!("ui-options-hover-tips"), |cx| {
            cx.toggle(
                tr!("ui-options-hover-tips-show"),
                tr!("ui-options-hover-tips-show-help"),
                &field!(hover_tips.enabled),
            );
            cx.greyed(!cx.s.hover_tips.enabled);
            use crate::settings::HoverTipForm;
            let forms = [tr!("hover-tips-bubble"), tr!("hover-tips-card"), tr!("hover-tips-readout")];
            let choices: Vec<(HoverTipForm, &str, bool)> = HoverTipForm::ALL.iter().zip(forms).map(|(f, l)| (*f, l, true)).collect();
            cx.choice(
                tr!("ui-options-hover-tips-form"),
                tr!("ui-options-hover-tips-form-help"),
                &field!(hover_tips.form),
                &choices,
            );
            cx.choice(
                tr!("ui-options-hover-tips-objects"),
                tr!("ui-options-hover-tips-objects-help"),
                &field!(hover_tips.all_objects),
                &[
                    (false, tr!("ui-options-hover-tips-interactive"), true),
                    (true, tr!("ui-options-hover-tips-all"), true),
                ],
            );
            cx.toggle(
                tr!("ui-options-hover-tips-land"),
                tr!("ui-options-hover-tips-land-help"),
                &field!(hover_tips.land),
            );
            cx.toggle(tr!("ui-options-hover-tips-group-titles"), "", &field!(hover_tips.group_titles));
            cx.slider(
                tr!("ui-options-hover-tips-delay"),
                "",
                &field!(hover_tips.delay),
                0.0..=crate::settings::MAX_HOVER_TIP_DELAY,
                " s",
            );
        }),
        _ => cx.group(tr!("ui-options-at-startup"), |cx| {
            cx.toggle(tr!("ui-options-conversations-at-startup"), "", &field!(show_chat));
            cx.toggle(tr!("ui-options-performance-at-startup"), "", &field!(show_perf));
            cx.toggle(tr!("ui-options-mini-map-at-startup"), "", &field!(show_minimap));
        }),
    }
}
